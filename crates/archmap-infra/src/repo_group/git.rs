//! A group's repositories through the person's own Git: finding them in a folder, cloning, fetching, how far behind
//! they are, and pulling. Coevon keeps no accounts or tokens; Git uses whatever the person set up. Git never asks
//! anything on a console here. Pulling only ever fast-forwards a clean checkout: it never merges, rebases or stashes,
//! and when it cannot pull it says why and what to do.
use crate::git::{command, text};
use crate::i18n::say;
use std::path::{Path, PathBuf};

/// Whether a folder is the top of a Git checkout (a `.git` folder, or a `.git` file for a worktree).
pub fn is_repo(dir: &Path) -> bool {
    dir.join(".git").exists()
}

/// The Git checkouts in a folder: the folder itself if it is one, else those directly in it and one level further, in
/// name order. Hidden folders and folders inside a checkout are not looked into.
pub fn find_repos(folder: &Path) -> Vec<PathBuf> {
    if is_repo(folder) {
        return vec![folder.to_owned()];
    }
    let mut out = Vec::new();
    let children = |dir: &Path| -> Vec<PathBuf> {
        let mut list: Vec<PathBuf> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .map(|e| e.path())
            .collect();
        list.sort();
        list
    };
    for child in children(folder) {
        if is_repo(&child) {
            out.push(child);
        } else {
            out.extend(children(&child).into_iter().filter(|g| is_repo(g)));
        }
    }
    out
}

/// What a clone address may look like: a URL, `user@host:path`, or a local path; never something Git would read as an
/// option.
pub fn plausible_url(url: &str) -> bool {
    let url = url.trim();
    !url.is_empty()
        && !url.starts_with('-')
        && !url.chars().any(char::is_control)
        && (url.contains("://") || url.contains('@') || Path::new(url).is_absolute())
}

/// The folder name a clone of this address gets: its last part without `.git`.
pub fn folder_for(url: &str) -> String {
    let last = url
        .trim()
        .trim_end_matches('/')
        .rsplit(['/', ':', '\\'])
        .next()
        .unwrap_or("");
    let name = last.strip_suffix(".git").unwrap_or(last);
    if name.is_empty() {
        "repository".into()
    } else {
        name.to_owned()
    }
}

fn quiet(cmd: &mut std::process::Command) -> &mut std::process::Command {
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
}

/// Clones into `into` (which must not exist yet), a branch of it if one is named.
pub fn clone(url: &str, into: &Path, branch: Option<&str>) -> Result<(), String> {
    if !plausible_url(url) {
        return Err(say("rgroup-doesn-t-look-like", &[]));
    }
    if into.exists() {
        return Err(say(
            "repo-group-git-already-exists-choose-another",
            &[("into", &into.display())],
        ));
    }
    let mut cmd = command();
    quiet(&mut cmd).args(["clone", "--quiet"]);
    if let Some(branch) = branch.map(str::trim).filter(|b| !b.is_empty()) {
        if branch.starts_with('-') {
            return Err(say("repo-group-git-branch-name-isn-t", &[]));
        }
        cmd.args(["--branch", branch]);
    }
    let out = cmd
        .arg("--")
        .arg(url.trim())
        .arg(into)
        .output()
        .map_err(|e| say("repo-group-git-git-can-t-be", &[("e", &e)]))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(say(
            "repo-group-git-cloning-didn-t-succeed",
            &[(
                "from_utf8_lossy",
                &(String::from_utf8_lossy(&out.stderr).trim()),
            )],
        ))
    }
}

/// Asks the remote what is new, without changing the checkout.
pub fn fetch(repo: &Path) -> Result<(), String> {
    let out = quiet(&mut command())
        .arg("-C")
        .arg(repo)
        .args(["fetch", "--quiet"])
        .output()
        .map_err(|e| say("repo-group-git-git-can-t-be", &[("e", &e)]))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(say(
            "repo-group-git-checking-for-updates-didn",
            &[(
                "from_utf8_lossy",
                &(String::from_utf8_lossy(&out.stderr).trim()),
            )],
        ))
    }
}

/// Where a checkout stands against its upstream, as of the last fetch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// No upstream branch to compare with.
    Alone,
    /// Commits the upstream has that this checkout does not, and the other way round.
    Tracking { behind: u32, ahead: u32 },
}

pub fn standing(repo: &Path) -> Result<Standing, String> {
    if text(
        repo,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ],
    )
    .is_err()
    {
        return Ok(Standing::Alone);
    }
    let counts = text(
        repo,
        &["rev-list", "--left-right", "--count", "@{upstream}...HEAD"],
    )?;
    let mut parts = counts.split_whitespace().map(str::parse::<u32>);
    match (parts.next(), parts.next()) {
        (Some(Ok(behind)), Some(Ok(ahead))) => Ok(Standing::Tracking { behind, ahead }),
        _ => Err(say(
            "repo-group-git-git-s-answer-can",
            &[("counts", &counts)],
        )),
    }
}

/// What a pull did: nothing to do, or the commit the checkout was at before, so what came in can be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pulled {
    UpToDate,
    Moved { from: String, to: String },
}

/// Fast-forwards a clean checkout to its upstream (as of the last fetch). Refuses, saying why and what to do, when the
/// checkout has uncommitted changes, has no upstream, or has commits of its own.
pub fn pull(repo: &Path) -> Result<Pulled, String> {
    let dirty =
        !crate::git::run(repo, &["status", "--porcelain=v1", "--untracked-files=no"])?.is_empty();
    if dirty {
        return Err(say("repo-group-git-you-have-uncommitted-changes", &[]));
    }
    match standing(repo)? {
        Standing::Alone => Err(say("repo-group-git-branch-has-no-remote", &[])),
        Standing::Tracking { behind: 0, .. } => Ok(Pulled::UpToDate),
        Standing::Tracking { ahead, .. } if ahead > 0 => {
            Err(say("repo-group-git-both-sides-have-new", &[]))
        }
        Standing::Tracking { .. } => {
            let from = text(repo, &["rev-parse", "HEAD"])?;
            crate::git::run(repo, &["merge", "--ff-only", "--quiet", "@{upstream}"])?;
            let to = text(repo, &["rev-parse", "HEAD"])?;
            Ok(Pulled::Moved { from, to })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &Path, args: &[&str]) {
        let ok = command()
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "git {args:?}");
    }

    #[test]
    fn a_folder_of_repositories_is_found_and_names_come_from_addresses() {
        let temp = tempfile::tempdir().unwrap();
        for dir in [
            "b-service",
            "a-firmware",
            "tools/inner",
            ".hidden/x",
            "plain",
        ] {
            std::fs::create_dir_all(temp.path().join(dir)).unwrap();
        }
        for repo in ["b-service", "a-firmware", "tools/inner", ".hidden/x"] {
            git(&temp.path().join(repo), &["init", "-q"]);
        }
        let found: Vec<String> = find_repos(temp.path())
            .iter()
            .map(|p| {
                p.strip_prefix(temp.path())
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        assert_eq!(found, ["a-firmware", "b-service", "tools/inner"]);
        assert_eq!(folder_for("https://example.invalid/team/fw.git"), "fw");
        assert_eq!(
            folder_for("git@example.invalid:team/host-tool.git/"),
            "host-tool"
        );
        assert!(!plausible_url("--upload-pack=x"));
        assert!(!plausible_url("fw"));
        assert!(plausible_url("git@example.invalid:team/fw.git"));
    }

    #[test]
    fn pulling_only_fast_forwards_a_clean_checkout_and_says_why_not() {
        let temp = tempfile::tempdir().unwrap();
        let origin = temp.path().join("origin");
        std::fs::create_dir_all(&origin).unwrap();
        git(&origin, &["init", "-q", "-b", "main"]);
        std::fs::write(origin.join("a.py"), "x = 1\n").unwrap();
        git(&origin, &["add", "-A"]);
        git(&origin, &["commit", "-qm", "one"]);
        let mine = temp.path().join("mine");
        clone(origin.to_str().unwrap(), &mine, None).unwrap();
        assert!(clone(origin.to_str().unwrap(), &mine, None)
            .unwrap_err()
            .contains("已经有了"));
        assert_eq!(
            standing(&mine).unwrap(),
            Standing::Tracking {
                behind: 0,
                ahead: 0
            }
        );
        assert_eq!(pull(&mine).unwrap(), Pulled::UpToDate);

        // Upstream moves on: fetch sees it, pull fast-forwards and says from where.
        std::fs::write(origin.join("a.py"), "x = 2\n").unwrap();
        git(&origin, &["commit", "-qam", "two"]);
        fetch(&mine).unwrap();
        assert_eq!(
            standing(&mine).unwrap(),
            Standing::Tracking {
                behind: 1,
                ahead: 0
            }
        );
        let Pulled::Moved { from, to } = pull(&mine).unwrap() else {
            panic!("moved")
        };
        assert_ne!(from, to);
        assert_eq!(
            std::fs::read_to_string(mine.join("a.py")).unwrap().trim(),
            "x = 2"
        );

        // Uncommitted work: nothing is touched.
        std::fs::write(origin.join("a.py"), "x = 3\n").unwrap();
        git(&origin, &["commit", "-qam", "three"]);
        fetch(&mine).unwrap();
        std::fs::write(mine.join("a.py"), "x = 'mine'\n").unwrap();
        assert!(pull(&mine).unwrap_err().contains("先提交"));
        assert_eq!(
            std::fs::read_to_string(mine.join("a.py")).unwrap(),
            "x = 'mine'\n"
        );

        // Commits on both sides: no merge.
        git(&mine, &["commit", "-qam", "mine"]);
        assert!(pull(&mine).unwrap_err().contains("两边都有新提交"));
    }
}
