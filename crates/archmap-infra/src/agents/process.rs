use super::AgentEvent;
use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread;
use std::time::{Duration, Instant};

const MAX_LINE: u64 = 1024 * 1024;
const MAX_TRAFFIC: u64 = 32 * MAX_LINE;
/// After a program ended, how long its output must be quiet to be complete, and the longest wait for that. A helper that
/// it started can keep the output open.
const QUIET: Duration = Duration::from_millis(300);
const DRAIN: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq)]
enum Until {
    /// The program and everything it started have ended, so nothing can still be changing files.
    AllEnded,
    /// The program itself has ended. Whatever it left running is stopped.
    ProgramEnded,
}

/// The program itself, below the wrappers that stand for its whole group. The innermost child returns itself.
fn program(child: &mut dyn ChildWrapper) -> &mut dyn ChildWrapper {
    child.inner_mut().inner_mut().inner_mut()
}

enum Packet {
    Line(String),
    Eof,
    Error(String),
}

enum Output<'a> {
    Elapsed(Duration),
    Line(&'a str),
}

fn lines_only(
    mut on_line: impl FnMut(&str) -> Result<(), String>,
) -> impl FnMut(Output<'_>) -> Result<(), String> {
    move |output| match output {
        Output::Line(line) => on_line(line),
        Output::Elapsed(_) => Ok(()),
    }
}

fn lines(pipe: impl Read, tx: mpsc::SyncSender<Packet>) {
    let mut reader = BufReader::new(pipe);
    let mut total = 0;
    loop {
        let mut line = String::new();
        match (&mut reader).take(MAX_LINE + 1).read_line(&mut line) {
            Ok(0) => {
                let _ = tx.send(Packet::Eof);
                return;
            }
            Ok(n) if (n as u64) <= MAX_LINE && total + n as u64 <= MAX_TRAFFIC => {
                total += n as u64;
                if tx.send(Packet::Line(line)).is_err() {
                    return;
                }
            }
            _ => {
                let _ = tx.send(Packet::Error("Invalid or oversized agent stream".into()));
                return;
            }
        }
    }
}

pub(super) fn stream(
    command: Command,
    input: Vec<u8>,
    cancel: &AtomicBool,
    timeout: Duration,
    on_line: impl FnMut(&str) -> Result<(), String>,
) -> Result<ExitStatus, String> {
    stream_impl(
        command,
        input,
        cancel,
        timeout,
        false,
        Until::AllEnded,
        lines_only(on_line),
    )
}

/// Poll the host's durable stop token even while the child is silent.
pub fn turn_pipe(
    command: Command,
    input: Vec<u8>,
    cancel: &AtomicBool,
    timeout: Duration,
    mut stopped: impl FnMut() -> Result<bool, String>,
    mut on_line: impl FnMut(&str) -> Result<(), String>,
) -> Result<ExitStatus, String> {
    // Honor a durable stop (or failure to read it) before creating a process
    // or writing its input. Keep polling it in the supervisor after launch.
    if cancel.load(Ordering::Acquire) || stopped()? {
        return Err("Cancelled before launch".into());
    }
    stream_impl(
        command,
        input,
        cancel,
        timeout,
        false,
        Until::AllEnded,
        |event| match event {
            Output::Line(line) => on_line(line),
            Output::Elapsed(_) if stopped()? => Err("Agent cancelled".into()),
            Output::Elapsed(_) => Ok(()),
        },
    )
}

/// For questions that only read something, such as a version or a list of models. The answer is complete when the
/// program ends, even if it left a helper running. Turns and reviews must use `stream`.
pub(super) fn query(
    command: Command,
    input: Vec<u8>,
    cancel: &AtomicBool,
    timeout: Duration,
    on_line: impl FnMut(&str) -> Result<(), String>,
) -> Result<ExitStatus, String> {
    stream_impl(
        command,
        input,
        cancel,
        timeout,
        false,
        Until::ProgramEnded,
        lines_only(on_line),
    )
}

/// Meter only the agent process. Catalog and containment probes use the ordinary streams.
/// With an init handshake, the input stays withheld until the first line has been validated.
pub(super) fn agent_stream<S: FnMut(AgentEvent)>(
    command: Command,
    input: Vec<u8>,
    cancel: &AtomicBool,
    timeout: Duration,
    wait_for_init: bool,
    sink: &mut S,
    mut on_line: impl FnMut(&str, &mut S) -> Result<(), String>,
) -> Result<ExitStatus, String> {
    stream_impl(
        command,
        input,
        cancel,
        timeout,
        wait_for_init,
        Until::AllEnded,
        |output| match output {
            Output::Elapsed(elapsed) => {
                sink(AgentEvent::Elapsed(elapsed));
                Ok(())
            }
            Output::Line(line) => on_line(line, sink),
        },
    )
}

fn stream_impl(
    mut command: Command,
    input: Vec<u8>,
    cancel: &AtomicBool,
    timeout: Duration,
    wait_for_init: bool,
    until: Until,
    mut observe: impl FnMut(Output<'_>) -> Result<(), String>,
) -> Result<ExitStatus, String> {
    if cancel.load(Ordering::Acquire) {
        return Err("Cancelled before launch".into());
    }
    if input.len() > MAX_LINE as usize {
        return Err("Prompt exceeds 1 MiB limit".into());
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut wrapped = CommandWrap::from(command);
    #[cfg(windows)]
    wrapped
        .wrap(process_wrap::std::CreationFlags(0x08000000))
        .wrap(process_wrap::std::JobObject);
    #[cfg(unix)]
    wrapped.wrap(process_wrap::std::ProcessGroup::leader());
    wrapped.wrap(KillOnDrop);
    let mut child = wrapped
        .spawn()
        .map_err(|e| format!("Unable to launch process: {e}"))?;
    let started = Instant::now();
    let mut stdin = child.stdin().take().ok_or("Missing input pipe")?;
    let stdout = child.stdout().take().ok_or("Missing output pipe")?;
    let stderr = child.stderr().take().ok_or("Missing error pipe")?;
    let (tx, rx) = mpsc::sync_channel(8);
    thread::spawn(move || lines(stdout, tx));
    // Sensitive stderr can contain tokens, command lines or whole prompts. Drain
    // without retaining it; the process exit code and typed errors remain available.
    thread::spawn(move || {
        let _ = io::copy(&mut BufReader::new(stderr), &mut io::sink());
    });
    let (release, gate) = mpsc::channel();
    let mut release = wait_for_init.then_some(release);
    let writer = thread::spawn(move || -> io::Result<()> {
        if wait_for_init {
            stdin.write_all(b"\n")?;
            stdin.flush()?;
            if gate.recv().is_err() {
                return Ok(());
            }
        }
        stdin.write_all(&input)
    });
    let mut eof = false;
    // Set once the program itself has ended: its status, when that was seen, and when its last line arrived.
    let mut ended: Option<(ExitStatus, Instant, Instant)> = None;
    let outcome = loop {
        if let Err(e) = observe(Output::Elapsed(started.elapsed())) {
            break Err(e);
        }
        if cancel.load(Ordering::Acquire) {
            break Err("Agent cancelled".into());
        }
        if started.elapsed() >= timeout {
            break Err("Agent timed out".into());
        }
        if until == Until::ProgramEnded {
            match ended {
                Some((status, seen, last)) => {
                    if eof || last.elapsed() >= QUIET || seen.elapsed() >= DRAIN {
                        break Ok(status);
                    }
                }
                None => match program(child.as_mut()).try_wait() {
                    Ok(Some(status)) => ended = Some((status, Instant::now(), Instant::now())),
                    Ok(None) if eof => thread::sleep(Duration::from_millis(20)),
                    Ok(None) => {}
                    Err(e) => break Err(format!("Cannot inspect process: {e}")),
                },
            }
            if eof {
                continue;
            }
        }
        if !eof {
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(Packet::Line(line)) => {
                    if let Some((_, _, last)) = &mut ended {
                        *last = Instant::now();
                    }
                    if let Err(err) = observe(Output::Line(&line)) {
                        break Err(err);
                    }
                    if let Some(gate) = release.take() {
                        if cancel.load(Ordering::Acquire) || gate.send(()).is_err() {
                            break Err("Agent input gate closed".into());
                        }
                    }
                }
                Ok(Packet::Eof) => eof = true,
                Ok(Packet::Error(err)) => break Err(err),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    break Err("Agent output reader stopped".into())
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        } else {
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => thread::sleep(Duration::from_millis(20)),
                Err(e) => break Err(format!("Cannot inspect process: {e}")),
            }
        }
    };
    if outcome.is_err() || until == Until::ProgramEnded {
        let _ = child.start_kill();
        let _ = child.wait();
    }
    observe(Output::Elapsed(started.elapsed()))?;
    drop(release);
    drop(rx);
    if let Ok(status) = &outcome {
        if status.success() {
            writer
                .join()
                .map_err(|_| "Agent input thread failed")?
                .map_err(|_| "Agent closed input early")?;
        }
    }
    outcome
}
