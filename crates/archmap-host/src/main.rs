//! ArchMap's task host. The native window starts one per process and talks to it in JSON lines:
//! requests and replies by id, plus state scopes whenever they change. When the window goes
//! away, stdin closes and the host stops its work and exits.
mod activity_work;
mod agents;
mod assembly;
mod calls;
mod chat;
mod checks;
mod code_facts;
mod creating;
mod decisions;
mod dispatch;
mod drill;
mod extensions;
mod guidance;
mod host_actions;
mod map_updates;
mod map_watch;
mod next;
mod project;
mod repo_group;
mod repo_status;
mod roles;
mod session;
mod source_links;
mod task_info;
mod task_view;
mod team;
mod timeline;
mod tone;
mod usage;
mod view;
mod wake;

use archmap_infra::i18n::say;
use serde_json::{Value, json};
pub(crate) use session::Session;
use std::{
    collections::HashMap,
    io::{self, BufRead, Write},
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};
use wake::{Input, Wake};

/// Bumped when a message changes shape. The window refuses a host it does not understand.
const PROTOCOL: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChangedScopes {
    All,
    Chat,
}

fn reply(session: &mut Session, line: &str) -> (Value, ChangedScopes) {
    let request: calls::Request = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(e) => {
            // Keep the id if there is one, so the window does not wait forever.
            let id = serde_json::from_str::<Value>(line)
                .map(|raw| raw["id"].clone())
                .unwrap_or_default();
            return (
                json!({"id": id, "error": say("main-unrecognized-request", &[("e", &e)])}),
                ChangedScopes::All,
            );
        }
    };
    let scopes = match &request.call {
        calls::Call::ChatDraft { .. }
        | calls::Call::ChatPage { .. }
        | calls::Call::ChatContext { .. } => ChangedScopes::Chat,
        _ => ChangedScopes::All,
    };
    let message = match session.call(request.call) {
        Ok(result) => json!({"id": request.id, "result": result}),
        Err(e) => {
            json!({"id": request.id, "error": task_info::display(&view::name_tasks(session, &e))})
        }
    };
    (message, scopes)
}

/// Sends what changed. State always precedes the events and replies that refer to it.
fn publish(
    session: &mut Session,
    changed: ChangedScopes,
    sent: &mut HashMap<&'static str, Value>,
    out: &mut Vec<Value>,
) {
    let scopes = match changed {
        ChangedScopes::Chat => vec![("chat", chat::view(session))],
        ChangedScopes::All => view::scopes(session),
    };
    for (scope, data) in scopes {
        if sent.get(scope) != Some(&data) {
            out.push(json!({"event": "state", "scope": scope, "data": data}));
            sent.insert(scope, data);
        }
    }
    for (text, tone) in [
        (std::mem::take(&mut session.notice), tone::Tone::Accent),
        (std::mem::take(&mut session.error), tone::Tone::Danger),
    ] {
        if !text.is_empty() {
            out.push(json!({
                "event": "message",
                "tone": tone,
                "text": task_info::display(&view::name_tasks(session, &text)),
            }));
        }
    }
    out.append(&mut session.events);
}

fn serve(session: &mut Session, rx: &Receiver<Input>) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    let mut sent = HashMap::new();
    let mut write = |messages: Vec<Value>| -> io::Result<()> {
        for message in messages {
            serde_json::to_writer(&mut stdout, &message)?;
            stdout.write_all(b"\n")?;
        }
        stdout.flush()
    };
    write(vec![json!({"event": "ready", "protocol": PROTOCOL})])?;
    let mut answer = None;
    let mut changed = ChangedScopes::All;
    let mut last_poll = Instant::now();
    loop {
        // Workers enqueue their own Wake. Keep the timer deadline even during a stream of draft edits.
        if changed == ChangedScopes::All || session.next_tick(last_poll) == Some(Duration::ZERO) {
            session.poll();
            last_poll = Instant::now();
            changed = ChangedScopes::All;
        }
        let mut messages = Vec::new();
        publish(session, changed, &mut sent, &mut messages);
        messages.extend(answer.take());
        write(messages)?;
        changed = ChangedScopes::All;
        let input = match session.next_tick(last_poll) {
            Some(wait) => match rx.recv_timeout(wait) {
                Ok(input) => input,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => Input::Closed,
            },
            None => rx.recv().unwrap_or(Input::Closed),
        };
        match input {
            Input::Line(line) if line.trim().is_empty() => {}
            Input::Line(line) => {
                let (message, scopes) = reply(session, &line);
                answer = Some(message);
                changed = scopes;
            }
            Input::Wake => {}
            Input::Closed => return Ok(()),
        }
    }
}

fn main() {
    let (tx, rx, wake) = Wake::channel();
    std::thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if tx.send(Input::Line(line)).is_err() {
                return;
            }
        }
        let _ = tx.send(Input::Closed);
    });
    let mut session = Session::new(wake);
    let result = serve(&mut session, &rx);
    // Every exit ends here, including a window that crashed. Running executors get time to stop
    // their processes and record it, so nothing keeps writing to a worktree.
    session.shutdown();
    if let Err(e) = result
        && e.kind() != io::ErrorKind::BrokenPipe
    {
        eprintln!("archmap-host: {e}");
        std::process::exit(1);
    }
}
