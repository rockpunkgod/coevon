//! Opening a map page in the person's browser. On macOS and Linux there is no desktop window, so the page is the map;
//! the programs that open it differ by system and session, and none of them can be counted on, so each is tried in turn
//! and a page nobody could open is reported, not treated as a failure.
#[cfg(any(not(windows), test))]
use std::{ffi::OsString, path::PathBuf};

/// What decides how a page is opened here.
#[cfg(any(not(windows), test))]
#[derive(Debug, Default)]
pub(crate) struct Env {
    /// What to open: a file:// URL, possibly with the selected step as its fragment.
    pub target: String,
    /// The file the URL names.
    pub page: Option<PathBuf>,
    /// `$BROWSER`: the person's choice, before any system default.
    pub browser: Option<OsString>,
    pub macos: bool,
    /// Linux under WSL: the browser is a Windows program.
    pub wsl: bool,
    /// A graphical session (`DISPLAY` or `WAYLAND_DISPLAY`).
    pub display: bool,
    /// The page as a Windows path (`wslpath -w`), under WSL.
    pub windows_page: Option<OsString>,
}

/// The commands to try, in order: `$BROWSER` (its first `:`-separated entry; `%s` stands for the page, which otherwise
/// goes last), then the system's opener: `open` on macOS; `wslview`, then `explorer.exe` under WSL; `xdg-open`, then
/// `gio open` elsewhere. Without a graphical session (an SSH login, a container) nothing is tried: a browser can't show.
#[cfg(any(not(windows), test))]
pub(crate) fn openers(env: &Env) -> Vec<Vec<OsString>> {
    if !env.macos && !env.wsl && !env.display {
        return vec![];
    }
    let target = OsString::from(&env.target);
    let mut all = Vec::new();
    if let Some(chosen) = env
        .browser
        .as_ref()
        .and_then(|b| b.to_str())
        .and_then(|b| b.split(':').map(str::trim).find(|entry| !entry.is_empty()))
    {
        let words = shlex::split(chosen)
            .unwrap_or_else(|| chosen.split_whitespace().map(str::to_owned).collect());
        if !words.is_empty() {
            let placed = words.iter().any(|w| w.contains("%s"));
            let mut command: Vec<OsString> = words
                .iter()
                .map(|w| w.replace("%s", &env.target).into())
                .collect();
            if !placed {
                command.push(target.clone());
            }
            all.push(command);
        }
    }
    let with = |program: &str, args: &[&OsString]| {
        let mut command = vec![OsString::from(program)];
        command.extend(args.iter().map(|a| (*a).clone()));
        command
    };
    if env.macos {
        all.push(with("open", &[&target]));
    } else if env.wsl {
        // wslview converts a Linux path itself; it does not know file:// URLs of Linux files.
        let page = env.page.as_ref().map_or(target.clone(), OsString::from);
        all.push(with("wslview", &[&page]));
        if let Some(windows) = &env.windows_page {
            all.push(with("explorer.exe", &[windows]));
        }
    } else {
        all.push(with("xdg-open", &[&target]));
        all.push(with("gio", &[&OsString::from("open"), &target]));
    }
    all
}

#[cfg(not(windows))]
impl Env {
    fn current(target: &str) -> Env {
        use std::{env::var_os, path::Path};
        let set = |name: &str| var_os(name).is_some_and(|v| !v.is_empty());
        let page = url::Url::parse(target)
            .ok()
            .filter(|url| url.scheme() == "file")
            .and_then(|url| url.to_file_path().ok());
        let wsl = cfg!(target_os = "linux")
            && (set("WSL_DISTRO_NAME")
                || ["WSLInterop", "WSLInterop-late"]
                    .iter()
                    .any(|name| Path::new("/proc/sys/fs/binfmt_misc").join(name).exists()));
        let windows_page = page.as_deref().filter(|_| wsl).and_then(|page| {
            let out = std::process::Command::new("wslpath")
                .arg("-w")
                .arg(page)
                .stdin(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .output()
                .ok()?;
            let path = String::from_utf8(out.stdout).ok()?;
            let path = path.trim_end_matches(['\r', '\n']);
            (out.status.success() && !path.is_empty()).then(|| path.into())
        });
        Env {
            target: target.to_owned(),
            page,
            browser: var_os("BROWSER"),
            macos: cfg!(target_os = "macos"),
            wsl,
            display: set("DISPLAY") || set("WAYLAND_DISPLAY"),
            windows_page,
        }
    }
}

/// Opens `target`, a file:// URL, in a browser, and says whether one started. Each opener runs without a terminal (its
/// messages would only clutter ours); one that fails within two seconds is followed by the next, and one still running
/// then, or done without error, has started the browser. `explorer.exe` reports failure even when it opened the page, so
/// starting it is enough.
#[cfg_attr(windows, allow(dead_code))] // Used by `coevon open` on macOS and Linux, and by the one-shot map everywhere.
pub fn open_in_browser(target: &str) -> Result<bool, String> {
    if !target.starts_with("file://") {
        return Err(format!("INVALID_ARGUMENT: not a local page: {target}"));
    }
    #[cfg(windows)]
    {
        // The Windows path `coevon open --web` has always used: the shell's handler for the URL.
        Ok(std::process::Command::new("rundll32")
            .arg("url.dll,FileProtocolHandler")
            .arg(target)
            .spawn()
            .is_ok())
    }
    #[cfg(not(windows))]
    {
        use std::{
            process::{Command, Stdio},
            time::{Duration, Instant},
        };
        for command in openers(&Env::current(target)) {
            let Ok(mut child) = Command::new(&command[0])
                .args(&command[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                continue;
            };
            if command[0] == "explorer.exe" {
                return Ok(true);
            }
            let deadline = Instant::now() + Duration::from_secs(2);
            let started = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break status.success(),
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(40))
                    }
                    Ok(None) => break true,
                    Err(_) => break false,
                }
            };
            if started {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "file:///home/ana/Coevon/maps/robot-1a2b3c4d/arch-map.html#B3";

    fn env() -> Env {
        Env {
            target: PAGE.into(),
            page: Some("/home/ana/Coevon/maps/robot-1a2b3c4d/arch-map.html".into()),
            ..Env::default()
        }
    }

    fn words(commands: Vec<Vec<OsString>>) -> Vec<Vec<String>> {
        commands
            .into_iter()
            .map(|c| c.into_iter().map(|w| w.into_string().unwrap()).collect())
            .collect()
    }

    #[test]
    fn macos_opens_with_open_after_the_persons_browser() {
        let mac = Env {
            macos: true,
            ..env()
        };
        assert_eq!(words(openers(&mac)), [["open", PAGE]]);
        let chosen = Env {
            browser: Some("firefox --new-window:chromium".into()),
            ..mac
        };
        assert_eq!(
            words(openers(&chosen)),
            [vec!["firefox", "--new-window", PAGE], vec!["open", PAGE]]
        );
    }

    #[test]
    fn a_placeholder_in_browser_takes_the_page_and_an_empty_entry_is_skipped() {
        let linux = Env {
            display: true,
            browser: Some(":'/opt/My Browser/run' --url=%s".into()),
            ..env()
        };
        let all = words(openers(&linux));
        assert_eq!(
            all[0],
            [String::from("/opt/My Browser/run"), format!("--url={PAGE}")]
        );
        assert_eq!(all.len(), 3);
        let blank = Env {
            display: true,
            browser: Some(" : ".into()),
            ..env()
        };
        assert_eq!(words(openers(&blank)).len(), 2);
    }

    #[test]
    fn linux_desktops_use_xdg_open_then_gio_and_a_session_without_display_tries_nothing() {
        let desktop = Env {
            display: true,
            ..env()
        };
        assert_eq!(
            words(openers(&desktop)),
            [vec!["xdg-open", PAGE], vec!["gio", "open", PAGE]]
        );
        let headless = Env {
            browser: Some("w3m".into()),
            ..env()
        };
        assert!(openers(&headless).is_empty());
    }

    #[test]
    fn wsl_hands_the_page_to_windows() {
        let wsl = Env {
            wsl: true,
            windows_page: Some(
                r"\\wsl.localhost\Ubuntu\home\ana\Coevon\maps\robot-1a2b3c4d\arch-map.html".into(),
            ),
            ..env()
        };
        assert_eq!(
            words(openers(&wsl)),
            [
                vec![
                    "wslview",
                    "/home/ana/Coevon/maps/robot-1a2b3c4d/arch-map.html"
                ],
                vec![
                    "explorer.exe",
                    r"\\wsl.localhost\Ubuntu\home\ana\Coevon\maps\robot-1a2b3c4d\arch-map.html"
                ]
            ]
        );
        let without_wslpath = Env { wsl: true, ..env() };
        assert_eq!(openers(&without_wslpath).len(), 1);
    }

    #[test]
    fn only_local_pages_are_opened() {
        assert!(open_in_browser("https://example.com/").is_err());
        assert!(open_in_browser("/home/ana/page.html").is_err());
    }
}
