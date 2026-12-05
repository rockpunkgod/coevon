use super::{fault, Result};
use process_wrap::std::{CommandWrap, KillOnDrop};
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{ChildStdin, ChildStdout, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use url::Url;

fn capture<T: Send + 'static>(
    mut command: Command,
    seconds: u64,
    interact: impl FnOnce(ChildStdin, ChildStdout) -> Result<T> + Send + 'static,
) -> Result<(T, String, i32)> {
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
    let mut child = wrapped.spawn().map_err(|e| fault("ENGINE_ERROR", e))?;
    let stdin = child.stdin().take().unwrap();
    let stdout = child.stdout().take().unwrap();
    let stderr = child.stderr().take().unwrap();
    let io = thread::spawn(move || interact(stdin, stdout));
    let err = thread::spawn(move || bounded_stream(stderr, 8 * 1024 * 1024));
    let until = Instant::now() + Duration::from_secs(seconds);
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| fault("ENGINE_ERROR", e))? {
            break status;
        }
        if Instant::now() >= until {
            let _ = child.start_kill();
            let _ = child.wait();
            return Err(fault("TIMEOUT", "Compiler session reached its deadline"));
        }
        thread::sleep(Duration::from_millis(20));
    };
    let out = io
        .join()
        .map_err(|_| fault("ENGINE_ERROR", "Compiler I/O failed"))??;
    let log = err
        .join()
        .map_err(|_| fault("ENGINE_ERROR", "Compiler log failed"))??;
    Ok((
        out,
        String::from_utf8_lossy(&log).into_owned(),
        status.code().unwrap_or(1),
    ))
}
fn bounded_stream(pipe: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    pipe.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| fault("ENGINE_ERROR", e))?;
    if bytes.len() as u64 > limit {
        return Err(fault("ENGINE_ERROR", "Compiler output limit exceeded"));
    }
    Ok(bytes)
}
pub(super) fn plain(cmd: Command, timeout: u64) -> Result<(String, String, i32)> {
    let (out, err, status) = capture(cmd, timeout, |stdin, stdout| {
        drop(stdin);
        bounded_stream(stdout, 8 * 1024 * 1024)
    })?;
    Ok((String::from_utf8_lossy(&out).into_owned(), err, status))
}
struct Transport {
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    messages: usize,
}
impl Transport {
    fn send(&mut self, method: &str, params: Value, id: Option<u32>) -> Result<()> {
        let mut v = json!({"jsonrpc":"2.0","method":method,"params":params});
        if let Some(n) = id {
            v["id"] = n.into();
        }
        let bytes = serde_json::to_vec(&v).map_err(|e| fault("ENGINE_ERROR", e))?;
        write!(self.input, "Content-Length: {}\r\n\r\n", bytes.len())
            .and_then(|_| self.input.write_all(&bytes))
            .and_then(|_| self.input.flush())
            .map_err(|e| fault("ENGINE_ERROR", e))
    }
    fn wait(&mut self, id: u32) -> Result<Value> {
        loop {
            self.messages += 1;
            if self.messages > 1024 {
                return Err(fault("ENGINE_ERROR", "LSP message limit"));
            }
            let mut len = None;
            let mut total = 0;
            loop {
                let mut line = String::new();
                let n = (&mut self.output)
                    .take(8193)
                    .read_line(&mut line)
                    .map_err(|e| fault("ENGINE_ERROR", e))?;
                total += n;
                if n == 0 || total > 8192 {
                    return Err(fault("ENGINE_ERROR", "Invalid LSP headers"));
                }
                if line == "\r\n" {
                    break;
                }
                if let Some((name, v)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("Content-Length") {
                        len = v.trim().parse::<usize>().ok();
                    }
                }
            }
            let n = len
                .filter(|n| *n > 0 && *n <= 32 * 1024 * 1024)
                .ok_or_else(|| fault("ENGINE_ERROR", "Invalid LSP length"))?;
            let mut data = vec![0; n];
            self.output
                .read_exact(&mut data)
                .map_err(|e| fault("ENGINE_ERROR", e))?;
            let answer: Value =
                serde_json::from_slice(&data).map_err(|e| fault("ENGINE_ERROR", e))?;
            if answer["id"].as_u64() == Some(id as u64) {
                if let Some(e) = answer.get("error") {
                    return Err(fault("ENGINE_ERROR", e));
                }
                return answer
                    .get("result")
                    .cloned()
                    .ok_or_else(|| fault("ENGINE_ERROR", "Missing LSP result"));
            }
        }
    }
}
pub(super) fn lsp(
    cmd: Command,
    repo: &Path,
    tu: &Path,
    pos: Option<(u32, u32)>,
) -> Result<(Value, Value)> {
    let root = Url::from_directory_path(repo)
        .map_err(|_| fault("INVALID_ARGUMENT", "Invalid project URI"))?;
    let uri = Url::from_file_path(tu)
        .map_err(|_| fault("INVALID_ARGUMENT", "Invalid TU URI"))?
        .to_string();
    let raw = super::read_bounded(tu, 32 * 1024 * 1024)?;
    let body =
        String::from_utf8(raw).map_err(|_| fault("UNSUPPORTED", "LSP requires UTF-8 source"))?;
    let lang = if tu.extension().is_some_and(|s| s == "c") {
        "c"
    } else {
        "cpp"
    };
    let ((syms, defs), _, code) = capture(cmd, 40, move |input, output| {
        let mut rpc = Transport {
            input,
            output: BufReader::new(output),
            messages: 0,
        };
        rpc.send(
            "initialize",
            json!({"processId":std::process::id(),"rootUri":root.as_str(),"capabilities":{}}),
            Some(1),
        )?;
        rpc.wait(1)?;
        rpc.send("initialized", json!({}), None)?;
        rpc.send("textDocument/didOpen",json!({"textDocument":{"uri":uri,"languageId":lang,"version":1,"text":body.trim_start_matches('\u{feff}')}}),None)?;
        rpc.send(
            "textDocument/documentSymbol",
            json!({"textDocument":{"uri":uri}}),
            Some(2),
        )?;
        let symbols = rpc.wait(2)?;
        let mut defs = Value::Null;
        if let Some((line, col)) = pos {
            rpc.send(
                "textDocument/definition",
                json!({"textDocument":{"uri":uri},"position":{"line":line-1,"character":col-1}}),
                Some(3),
            )?;
            defs = rpc.wait(3)?;
        }
        rpc.send("shutdown", Value::Null, Some(4))?;
        rpc.wait(4)?;
        rpc.send("exit", Value::Null, None)?;
        Ok((symbols, defs))
    })?;
    if code != 0 {
        return Err(fault("ENGINE_ERROR", "clangd LSP exited unsuccessfully"));
    }
    Ok((syms, defs))
}
