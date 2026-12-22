//! The background service (`coevon-host`): one JSON message a line, over its input and output. Closing its input ends it,
//! after it has stopped any agents. It keeps the project's state; this window shows what it says.

use crate::json::Take;
use crate::tr;
use gtk::gio::prelude::*;
use gtk::{gio, glib};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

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

#[derive(Default)]
pub struct Host {
    process: RefCell<Option<(gio::Subprocess, async_channel::Sender<String>)>>,
    state: RefCell<HashMap<String, Value>>,
    waiting: RefCell<HashMap<i64, Answer>>,
    next: Cell<i64>,
    connected: Cell<bool>,
    closing: Cell<bool>,
    listener: RefCell<Option<Rc<dyn Fn(Event)>>>,
}

/// A program installed with this one: beside it, where a package keeps private programs, or on the path.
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
        here.join("../libexec/coevon").join(name),
        here.join("../bin").join(name),
    ]
    .into_iter()
    .find(|p| p.is_file())
    .or_else(|| glib::find_program_in_path(name))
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
        let pipes = gio::SubprocessFlags::STDIN_PIPE
            | gio::SubprocessFlags::STDOUT_PIPE
            | gio::SubprocessFlags::STDERR_PIPE;
        let child = gio::Subprocess::newv(&[program.as_os_str()], pipes)
            .map_err(|_| tr!("host-background-service-can-t"))?;
        self.state.borrow_mut().clear();
        // Requests are written by one task, so they keep the order the person made them in.
        let (send, lines) = async_channel::unbounded::<String>();
        let input = child.stdin_pipe().expect("piped");
        glib::spawn_future_local(async move {
            while let Ok(line) = lines.recv().await {
                if input
                    .write_all_future(line.into_bytes(), glib::Priority::DEFAULT)
                    .await
                    .is_err()
                {
                    break;
                }
            }
            let _ = input.close_future(glib::Priority::DEFAULT).await;
        });
        *self.process.borrow_mut() = Some((child.clone(), send));
        // Diagnostics go to stderr. Reading them keeps the pipe from filling up and blocking the service.
        let errors = child.stderr_pipe().expect("piped");
        let errors = glib::spawn_future_local(async move {
            let mut kept = Vec::new();
            while let Ok(more) = errors
                .read_bytes_future(16 * 1024, glib::Priority::DEFAULT)
                .await
            {
                if more.is_empty() {
                    break;
                }
                kept.extend_from_slice(&more);
                if kept.len() > 64 * 1024 {
                    kept.drain(..32 * 1024);
                }
            }
            String::from_utf8_lossy(&kept).trim().to_owned()
        });
        let (ready, is_ready) = futures_channel::oneshot::channel::<Result<(), String>>();
        let output = gio::DataInputStream::new(&child.stdout_pipe().expect("piped"));
        let host = self.clone();
        let source = child.clone();
        glib::spawn_future_local(async move {
            let mut ready = Some(ready);
            while let Ok(Some(line)) = output.read_line_future(glib::Priority::DEFAULT).await {
                let Ok(message) = serde_json::from_slice::<Value>(&line) else {
                    continue;
                };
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
            let detail = errors.await.unwrap_or_default();
            if let Some(r) = ready.take() {
                let _ = r.send(Err(if detail.is_empty() {
                    tr!("host-background-service-quit-as")
                } else {
                    detail.clone()
                }));
            }
            host.ended(&source, &detail);
        });
        let ready = match glib::future_with_timeout(Duration::from_secs(15), is_ready).await {
            Ok(Ok(r)) => r,
            _ => Err(tr!("host-background-service-isn-t")),
        };
        if let Err(problem) = ready {
            child.force_exit();
            return Err(problem);
        }
        self.connected.set(true);
        Ok(())
    }

    fn is_current(&self, child: &gio::Subprocess) -> bool {
        self.process
            .borrow()
            .as_ref()
            .is_some_and(|p| &p.0 == child)
    }

    fn ended(&self, child: &gio::Subprocess, detail: &str) {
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
            .is_some_and(|p| p.1.try_send(line).is_ok());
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
        if let Some((_, send)) = self.process.borrow().as_ref() {
            send.close();
        }
    }
    /// Waits for the service to have stopped everything it started.
    pub async fn closed(&self) {
        let child = self.process.borrow().as_ref().map(|p| p.0.clone());
        if let Some(child) = child {
            let _ = glib::future_with_timeout(Duration::from_secs(20), child.wait_future()).await;
        }
    }
}
