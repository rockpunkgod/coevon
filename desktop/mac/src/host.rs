//! The background service (`coevon-host`): one JSON message a line, over its input and output. Closing its input ends it,
//! after it has stopped any agents. It keeps the project's state; this window shows what it says.

use crate::json::Take;
use crate::tr;
use crate::ui::run::{aside, go, wait, within};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

const PROTOCOL: i64 = 1;

type Answer = futures_channel::oneshot::Sender<Result<Value, String>>;

pub enum Event {
    /// One scope of the state changed.
    State(String),
    Message {
        tone: String,
        text: String,
    },
    Copy(String),
    Navigate {
        page: String,
        trial: bool,
    },
    /// The service ended although nobody asked it to.
    Lost(String),
}

struct Running {
    child: Arc<Mutex<Child>>,
    send: async_channel::Sender<String>,
}
#[derive(Default)]
pub struct Host {
    process: RefCell<Option<Running>>,
    state: RefCell<HashMap<String, Value>>,
    waiting: RefCell<HashMap<i64, Answer>>,
    next: Cell<i64>,
    connected: Cell<bool>,
    closing: Cell<bool>,
    listener: RefCell<Option<Rc<dyn Fn(Event)>>>,
}

/// Where programs are when this one was opened from the Finder, which does not know what the person's shell knows.
const PLACES: [&str; 4] = [
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "/opt/local/bin",
    "/usr/bin",
];

pub fn find(name: &str) -> Option<PathBuf> {
    let known = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let own = home
        .iter()
        .flat_map(|h| [h.join(".local/bin"), h.join(".cargo/bin")]);
    std::env::split_paths(&known)
        .chain(own)
        .chain(PLACES.map(PathBuf::from))
        .map(|p| p.join(name))
        .find(|p| p.is_absolute() && p.is_file())
}
/// A program installed with this one: beside it in the bundle, or on the path.
pub fn program(name: &str, variable: &str) -> Option<PathBuf> {
    if let Some(chosen) = std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
    {
        return Some(chosen);
    }
    let own = std::env::current_exe().ok()?.canonicalize().ok()?;
    let here = own.parent()?;
    [
        here.join(name),
        here.join("../Helpers").join(name),
        here.join("../libexec/coevon").join(name),
    ]
    .into_iter()
    .find(|p| p.is_file())
    .or_else(|| find(name))
}
/// The person's own search path with the usual places after it, so agents installed there are found.
pub fn search_path() -> std::ffi::OsString {
    let known = std::env::var_os("PATH").unwrap_or_default();
    let mut all: Vec<PathBuf> = std::env::split_paths(&known).collect();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let own = home
        .iter()
        .flat_map(|h| [h.join(".local/bin"), h.join(".cargo/bin")]);
    for p in own.chain(PLACES.map(PathBuf::from)) {
        if !all.contains(&p) && p.is_dir() {
            all.push(p);
        }
    }
    std::env::join_paths(all).unwrap_or(known)
}

impl Host {
    pub fn listen(&self, act: impl Fn(Event) + 'static) {
        *self.listener.borrow_mut() = Some(Rc::new(act));
    }
    fn tell(&self, event: Event) {
        let act = self.listener.borrow().clone();
        if let Some(act) = act {
            act(event);
        }
    }
    pub fn connected(&self) -> bool {
        self.connected.get()
    }

    pub async fn start(self: &Rc<Self>) -> Result<(), String> {
        if self.connected() {
            return Ok(());
        }
        let program = program("coevon-host", "ARCHMAP_HOST")
            .ok_or_else(|| tr!("host-installation-incomplete-archmap-host"))?;
        let mut child = Command::new(program)
            .env("PATH", search_path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| tr!("host-background-service-can-t"))?;
        self.state.borrow_mut().clear();
        let (mut input, output, errors) = (
            child.stdin.take().expect("piped"),
            child.stdout.take().expect("piped"),
            child.stderr.take().expect("piped"),
        );
        // Requests are written by one thread, so they keep the order the person made them in.
        let (send, lines) = async_channel::unbounded::<String>();
        std::thread::spawn(move || {
            while let Ok(line) = lines.recv_blocking() {
                if input
                    .write_all(line.as_bytes())
                    .and_then(|()| input.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        let child = Arc::new(Mutex::new(child));
        *self.process.borrow_mut() = Some(Running {
            child: child.clone(),
            send,
        });
        // Diagnostics go to stderr. Reading them keeps the pipe from filling up and blocking the service.
        let errors = std::thread::spawn(move || {
            let (mut errors, mut kept, mut some) = (errors, Vec::new(), [0; 16 * 1024]);
            while let Ok(n @ 1..) = errors.read(&mut some) {
                kept.extend_from_slice(&some[..n]);
                if kept.len() > 64 * 1024 {
                    kept.drain(..32 * 1024);
                }
            }
            String::from_utf8_lossy(&kept).trim().to_owned()
        });
        let (heard, messages) = async_channel::unbounded::<Value>();
        std::thread::spawn(move || {
            for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
                if let Ok(message) = serde_json::from_slice(&line) {
                    if heard.send_blocking(message).is_err() {
                        break;
                    }
                }
            }
        });
        let (ready, is_ready) = futures_channel::oneshot::channel::<Result<(), String>>();
        let (host, source) = (self.clone(), child.clone());
        go(async move {
            let mut ready = Some(ready);
            while let Ok(message) = messages.recv().await {
                if message["event"] == "ready" {
                    let same = message["protocol"].as_i64() == Some(PROTOCOL);
                    if let Some(r) = ready.take() {
                        let _ = r.send(if same {
                            Ok(())
                        } else {
                            Err(tr!("host-window-background-service-are"))
                        });
                    }
                } else if host.is_current(&source) {
                    host.receive(message);
                }
            }
            let detail = aside(move || errors.join().unwrap_or_default())
                .await
                .unwrap_or_default();
            if let Some(r) = ready.take() {
                let _ = r.send(Err(if detail.is_empty() {
                    tr!("host-background-service-quit-as")
                } else {
                    detail.clone()
                }));
            }
            host.ended(&source, &detail);
        });
        let ready = match within(15_000, is_ready).await {
            Some(Ok(r)) => r,
            _ => Err(tr!("host-background-service-isn-t")),
        };
        if let Err(problem) = ready {
            if let Ok(mut c) = child.lock() {
                let _ = c.kill();
                let _ = c.wait();
            }
            return Err(problem);
        }
        self.connected.set(true);
        Ok(())
    }

    fn is_current(&self, child: &Arc<Mutex<Child>>) -> bool {
        self.process
            .borrow()
            .as_ref()
            .is_some_and(|p| Arc::ptr_eq(&p.child, child))
    }

    fn ended(&self, child: &Arc<Mutex<Child>>, detail: &str) {
        if !self.is_current(child) {
            return;
        }
        *self.process.borrow_mut() = None;
        let was = self.connected.replace(false);
        // Nobody should wait for an answer that can no longer come.
        let waiting = std::mem::take(&mut *self.waiting.borrow_mut());
        for answer in waiting.into_values() {
            let _ = answer.send(Err(tr!("host-background-service-disconnected-s")));
        }
        if let Ok(mut c) = child.lock() {
            let _ = c.try_wait();
        }
        if was && !self.closing.get() {
            self.tell(Event::Lost(if detail.is_empty() {
                tr!("host-background-service-quit-2")
            } else {
                tr!("host-background-service-quit", detail = detail)
            }));
        }
    }

    fn receive(&self, mut message: Value) {
        let mut take = |k: &str| message.get_mut(k).map(Value::take).unwrap_or_default();
        match take("event").as_str() {
            Some("state") => {
                let scope = String::take(take("scope"));
                self.state.borrow_mut().insert(scope.clone(), take("data"));
                self.tell(Event::State(scope));
            }
            Some("message") => self.tell(Event::Message {
                tone: String::take(take("tone")),
                text: String::take(take("text")),
            }),
            Some("copy") => self.tell(Event::Copy(String::take(take("text")))),
            Some("navigate") => self.tell(Event::Navigate {
                page: String::take(take("page")),
                trial: bool::take(take("trial")),
            }),
            Some(_) => {}
            None => {
                let Some(answer) = take("id")
                    .as_i64()
                    .and_then(|id| self.waiting.borrow_mut().remove(&id))
                else {
                    return;
                };
                let error = take("error");
                let _ = answer.send(if error.is_null() {
                    Ok(take("result"))
                } else {
                    Err(crate::words::error(&String::take(error)))
                });
            }
        }
    }

    pub fn raw(&self, scope: &str) -> Value {
        self.state.borrow().get(scope).cloned().unwrap_or_default()
    }
    /// The state of a scope; None while the service has nothing to say there.
    pub fn get<T: Take>(&self, scope: &str) -> Option<T> {
        self.state
            .borrow()
            .get(scope)
            .filter(|v| v.is_object())
            .cloned()
            .map(T::take)
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        let gone = || tr!("host-background-service-isn-t-2");
        if !self.connected() {
            return Err(gone());
        }
        let id = self.next.get() + 1;
        self.next.set(id);
        let (send, answer) = futures_channel::oneshot::channel();
        self.waiting.borrow_mut().insert(id, send);
        let params = if params.is_null() { json!({}) } else { params };
        let line = format!(
            "{}\n",
            json!({ "id": id, "method": method, "params": params })
        );
        let sent = self
            .process
            .borrow()
            .as_ref()
            .is_some_and(|p| p.send.try_send(line).is_ok());
        if !sent {
            self.waiting.borrow_mut().remove(&id);
            return Err(gone());
        }
        answer
            .await
            .unwrap_or_else(|_| Err(tr!("host-background-service-disconnected-s")))
    }

    /// Ends the service: it stops its agents once its input is closed.
    pub fn close(&self) {
        self.closing.set(true);
        self.connected.set(false);
        if let Some(p) = self.process.borrow().as_ref() {
            p.send.close();
        }
    }
    /// Waits for the service to have stopped everything it started.
    pub async fn closed(&self) {
        let Some(child) = self.process.borrow().as_ref().map(|p| p.child.clone()) else {
            return;
        };
        for _ in 0..400 {
            if child
                .lock()
                .is_ok_and(|mut c| !matches!(c.try_wait(), Ok(None)))
            {
                return;
            }
            wait(50).await;
        }
    }
}
