use super::{brief::Evidence, config::Member};
use super::{
    checkout_error, git_error, io_error,
    store::{now, Project, Run},
};
use crate::integration::check_branch;
use archmap_infra::{
    git::{self, Identity},
    scope, worktree,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const PREVIEW: usize = 24 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub main: PathBuf,
    pub folder: PathBuf,
    pub target: String,
    pub base: String,
    pub tip: String,
    pub task_ref: String,
    // Last observed fingerprint. Persist it with its event to deduplicate after recovery.
    fingerprint: String,
    #[serde(default)]
    pub original_changed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Round {
    pub checkout: PathBuf,
    pub materials: PathBuf,
    pub start: String,
    log: String,
    // Needed only while measuring a live turn. Recovery uses journaled OIDs.
    #[serde(skip)]
    initial_ids: BTreeMap<String, [u64; 2]>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rejected {
    pub preview: String,
    pub paths: Vec<String>,
    pub patch: PathBuf,
    pub bytes: u64,
    pub sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Candidate {
    pub start: String,
    pub tip: String,
    pub evidence: Evidence,
    pub rejected: Option<Rejected>,
}
impl Workspace {
    pub(super) fn create(repo: &Path, folder: &Path) -> Result<Self, String> {
        let id = Identity::capture(repo).map_err(git_error)?;
        let folder = dunce::canonicalize(folder).map_err(io_error)?;
        if archmap_infra::activity::inside(&folder, &id.repo) {
            return Err("TEAM_STORE_ERROR: storage inside checkout".into());
        }
        let target = git::text(repo, &["symbolic-ref", "--short", "HEAD"]).map_err(git_error)?;
        worktree::clean(repo).map_err(|detail| format!("TEAM_CHECKOUT_DIRTY: {detail}"))?;
        let name = folder
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("TEAM_STATE_INVALID: invalid run folder")?;
        let task_ref = format!("refs/heads/archmap/team/{name}");
        git::run(repo, &["update-ref", &task_ref, &id.head, ""]).map_err(git_error)?;
        Ok(Self {
            main: id.repo,
            folder,
            target,
            base: id.head.clone(),
            tip: id.head,
            task_ref,
            fingerprint: id.fingerprint,
            original_changed: false,
        })
    }
    pub(super) fn target_at_base(&self) -> Result<(), String> {
        check_branch(&self.main, &self.target, &self.base).map_err(checkout_error)
    }
    pub(super) fn ref_tip(&self) -> Result<String, String> {
        git::text(&self.main, &["rev-parse", "--verify", &self.task_ref])
            .map_err(|detail| format!("TEAM_CANDIDATE_MOVED: {}: {detail}", self.task_ref))
    }
    pub(super) fn begin(
        &self,
        number: u32,
        writable: bool,
        reserved: impl FnOnce() -> Result<(), String>,
    ) -> Result<Round, String> {
        if self.ref_tip()? != self.tip {
            return Err("TEAM_CANDIDATE_MOVED".into());
        }
        let path = self.folder.join(format!("round-{number}"));
        fs::create_dir(&path).map_err(io_error)?;
        // The exclusive round directory is ours. Journal it before adding Git's registration.
        reserved()?;
        let checkout = path.join("work");
        worktree::detached(&self.main, &checkout, &self.tip).map_err(git_error)?;
        let materials = path.join("materials");
        fs::create_dir(&materials).map_err(io_error)?;
        let log = reflog(&checkout)?;
        let mut initial_ids = BTreeMap::new();
        if writable {
            let names = git::run(&checkout, &["ls-files", "-z"]).map_err(git_error)?;
            for name in std::str::from_utf8(&names)
                .map_err(io_error)?
                .split_terminator('\0')
            {
                if let Some(id) = worktree::file_identity(&checkout.join(name)).map_err(io_error)? {
                    initial_ids.insert(name.into(), id);
                }
            }
        }
        Ok(Round {
            initial_ids,
            checkout,
            materials,
            start: self.tip.clone(),
            log,
        })
    }
    fn verify_round_head(&self, r: &Round) -> Result<(), String> {
        if r.start != self.tip || self.ref_tip()? != r.start {
            return Err("TEAM_CANDIDATE_MOVED".into());
        }
        if git::text(&r.checkout, &["rev-parse", "HEAD"]).map_err(git_error)? != r.start
            || git::text(&r.checkout, &["rev-parse", "--abbrev-ref", "HEAD"]).map_err(git_error)?
                != "HEAD"
            || reflog(&r.checkout)? != r.log
        {
            return Err("TEAM_ROUND_CHANGED: checkout HEAD or branch".into());
        }
        Ok(())
    }
    pub(super) fn measure(&self, r: &Round, m: &Member) -> Result<Candidate, String> {
        let repo = &r.checkout;
        if fs::read_dir(&r.materials)
            .map_err(io_error)?
            .next()
            .is_some()
        {
            return Err("TEAM_ROUND_CHANGED: read-only materials directory".into());
        }
        let temp = tempfile::tempdir_in(&self.folder).map_err(io_error)?;
        let staged = git::text(repo, &["write-tree"]).map_err(git_error)?;
        let index = PrivateIndex {
            repo,
            folder: temp.path(),
        };
        check_index_inputs(repo)?;
        index.run(&["read-tree", &staged])?;
        index.run(&["add", "--all", "--", "."])?;
        let work = index.run(&["write-tree"])?;
        let base = entries(repo, &r.start)?;
        let stage = entries(repo, &staged)?;
        let working = entries(repo, &work)?;
        // Preserve a staged-only edit when working bytes equal the baseline.
        // Otherwise the last working bytes win over an intermediate stage.
        let mut end = working.clone();
        for path in base.keys().chain(stage.keys()) {
            if working.get(path) == base.get(path) && stage.get(path) != base.get(path) {
                replace(&mut end, path, stage.get(path));
            }
        }
        let full = index.tree(&end)?;
        let paths: BTreeSet<_> = base
            .keys()
            .chain(end.keys())
            .filter(|p| base.get(*p) != end.get(*p))
            .cloned()
            .collect();
        let mut denied = BTreeSet::new();
        for p in &paths {
            if !m.permits(p)
                || !ordinary(base.get(p))
                || !ordinary(end.get(p))
                || !safe_path(repo, p)
            {
                denied.insert(p.clone());
            }
        }
        // Keep a rename indivisible, even when the staged version is the only
        // snapshot in which Git can still recognize the move.
        let mut moves = Vec::new();
        let mut departed = BTreeMap::<_, Vec<&String>>::new();
        let mut arrived = Vec::new();
        for path in &paths {
            let after = worktree::file_identity(&repo.join(path)).map_err(io_error)?;
            let before = r.initial_ids.get(path).copied();
            if before != after {
                if let Some(id) = before {
                    departed.entry(id).or_default().push(path);
                }
                if let Some(id) = after {
                    arrived.push((id, path));
                }
            }
        }
        for (id, to) in arrived {
            if let Some(from) = departed.get(&id) {
                moves.extend(from.iter().map(|p| ((*p).clone(), to.clone())));
            }
        }
        // Replacing a file with a directory (or the reverse) also has
        // inseparable endpoints: Git cannot represent both at the same path.
        for path in &paths {
            for (end, _) in path.match_indices('/') {
                let parent = &path[..end];
                if paths.contains(parent) {
                    moves.push((parent.into(), path.clone()));
                }
            }
        }
        for (a, b) in [(&r.start, &staged), (&staged, &work), (&r.start, &full)] {
            moves.extend(renames(repo, a, b)?);
        }
        loop {
            let n = denied.len();
            for (a, b) in &moves {
                if denied.contains(a) || denied.contains(b) || !m.permits(a) || !m.permits(b) {
                    denied.insert(a.clone());
                    denied.insert(b.clone());
                }
            }
            if n == denied.len() {
                break;
            }
        }
        let mut selected = base.clone();
        let mut files = Vec::new();
        for p in paths.difference(&denied) {
            replace(&mut selected, p, end.get(p));
            files.push(p.clone());
        }
        let accepted = index.tree(&selected)?;
        let mut evidence = Evidence {
            files,
            ..Default::default()
        };
        let rejected_paths: Vec<_> = paths.intersection(&denied).cloned().collect();
        let rejected = if rejected_paths.is_empty() {
            None
        } else {
            let path = r
                .checkout
                .parent()
                .ok_or("TEAM_STATE_INVALID: missing round folder")?
                .join("rejected.patch");
            diff_to(repo, &accepted, &full, &path)?;
            evidence.rejected_preview = preview(&path)?;
            Some(Rejected {
                preview: evidence.rejected_preview.clone(),
                paths: rejected_paths,
                bytes: fs::metadata(&path).map_err(io_error)?.len(),
                sha256: git::digest_file(&path).map_err(git_error)?,
                patch: path,
            })
        };
        let tip = if evidence.files.is_empty() {
            r.start.clone()
        } else {
            let path = temp.path().join("accepted.patch");
            diff_to(repo, &r.start, &accepted, &path)?;
            evidence.diff = preview(&path)?;
            git::text(
                repo,
                &[
                    "-c",
                    "user.name=Coevon",
                    "-c",
                    "user.email=team@coevon.invalid",
                    "commit-tree",
                    &accepted,
                    "-p",
                    &r.start,
                    "-m",
                    &format!("Team round: {}", m.id),
                ],
            )
            .map_err(git_error)?
        };
        Ok(Candidate {
            start: r.start.clone(),
            tip,
            evidence,
            rejected,
        })
    }
    pub(super) fn review_evidence(
        &self,
        mut evidence: Evidence,
        include_diff: bool,
    ) -> Result<Evidence, String> {
        let names = git::run(
            &self.main,
            &[
                "diff",
                "--no-renames",
                "--name-only",
                "-z",
                &self.base,
                &self.tip,
                "--",
            ],
        )
        .map_err(git_error)?;
        evidence.files = std::str::from_utf8(&names)
            .map_err(io_error)?
            .split_terminator('\0')
            .map(str::to_owned)
            .collect();
        if include_diff {
            let temp = tempfile::tempdir_in(&self.folder).map_err(io_error)?;
            let path = temp.path().join("review.patch");
            diff_to(&self.main, &self.base, &self.tip, &path)?;
            evidence.diff = preview(&path)?;
        }
        Ok(evidence)
    }
    /// Only call after the exact commit and next state have been journaled.
    pub(super) fn advance(&self, c: &Candidate) -> Result<(), String> {
        let current = self.ref_tip()?;
        if current == c.tip {
            return Ok(());
        }
        if current != c.start {
            return Err("TEAM_CANDIDATE_MOVED".into());
        }
        git::run(
            &self.main,
            &["update-ref", &self.task_ref, &c.tip, &c.start],
        )
        .map_err(git_error)?;
        Ok(())
    }
}
impl Project {
    pub(super) fn verify_round(&self, run: &mut Run, round: &Round) -> Result<(), String> {
        self.observe_checkout(run, "verify")?;
        run.workspace.verify_round_head(round)
    }
    /// The target ref is authoritative; working bytes may be edited by anyone.
    pub(super) fn observe_checkout(&self, run: &mut Run, checkpoint: &str) -> Result<(), String> {
        let w = &mut run.workspace;
        let sampled = Identity::capture(&w.main);
        w.target_at_base()?;
        let body = serde_json::json!({"round":run.machine.round,"checkpoint":checkpoint,"observedAtMs":now()});
        match sampled {
            Ok(identity) if identity.fingerprint != w.fingerprint => {
                w.fingerprint = identity.fingerprint;
                w.original_changed = true;
                self.save(run, "git", "originalCheckoutChanged", body)
            }
            Ok(_) => Ok(()),
            // An editor may replace or lock a path during hashing. Keep the last
            // successful sample and compare against it at the next checkpoint.
            Err(detail) => {
                let mut body = body;
                body["reason"] = serde_json::Value::String(git_error(detail));
                self.event(&run.id, "git", "originalFingerprintUnavailable", &body)
            }
        }
    }
}
fn reflog(repo: &Path) -> Result<String, String> {
    Ok(format!(
        "{:x}",
        Sha256::digest(
            git::run(repo, &["reflog", "show", "--format=%H %gs", "HEAD"]).map_err(git_error)?
        )
    ))
}
fn safe_path(repo: &Path, path: &str) -> bool {
    let mut p = repo.join(path);
    while !p.exists() {
        if fs::symlink_metadata(&p).is_ok() || !p.pop() {
            return false;
        }
    }
    if p == repo.join(path) {
        return scope::explicit_file(repo, path).is_ok_and(|v| v == path);
    }
    let Ok(root) = dunce::canonicalize(repo) else {
        return false;
    };
    dunce::canonicalize(&p).is_ok_and(|real| real == p && real.starts_with(root))
}
/// Git may enumerate Windows junctions as directories. Check the parent
/// chain before a private index can hash bytes through one of those paths.
fn check_index_inputs(repo: &Path) -> Result<(), String> {
    let listing = git::run(
        repo,
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ],
    )
    .map_err(git_error)?;
    let mut checked = BTreeSet::new();
    for path in std::str::from_utf8(&listing)
        .map_err(io_error)?
        .split_terminator('\0')
    {
        for ancestor in Path::new(path)
            .ancestors()
            .filter(|p| !p.as_os_str().is_empty())
        {
            if ancestor != Path::new(path) && !checked.insert(ancestor) {
                continue;
            }
            let metadata = match fs::symlink_metadata(repo.join(ancestor)) {
                Ok(m) => m,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    ) =>
                {
                    continue
                }
                Err(e) => return Err(io_error(e)),
            };
            #[cfg(windows)]
            let linked_directory = {
                use std::os::windows::fs::MetadataExt;
                metadata.file_attributes() & 0x410 == 0x410 // directory and reparse point
            };
            #[cfg(not(windows))]
            let linked_directory = false;
            if linked_directory || metadata.is_symlink() && ancestor != Path::new(path) {
                return Err(format!(
                    "TEAM_ROUND_CHANGED: linked directory {}",
                    ancestor.display()
                ));
            }
        }
    }
    Ok(())
}
fn ordinary(entry: Option<&String>) -> bool {
    entry.is_none_or(|s| s.starts_with("100644 ") || s.starts_with("100755 "))
}
type Entries = BTreeMap<String, String>;
fn entries(repo: &Path, tree: &str) -> Result<Entries, String> {
    let listing = git::run(repo, &["ls-tree", "-rz", tree]).map_err(git_error)?;
    std::str::from_utf8(&listing)
        .map_err(io_error)?
        .split_terminator('\0')
        .map(|line| {
            let (entry, path) = line
                .split_once('\t')
                .ok_or("TEAM_GIT_ERROR: invalid tree")?;
            Ok((path.into(), entry.into()))
        })
        .collect()
}
fn replace(map: &mut Entries, path: &str, value: Option<&String>) {
    if let Some(v) = value {
        map.insert(path.into(), v.clone());
    } else {
        map.remove(path);
    }
}
fn renames(repo: &Path, a: &str, b: &str) -> Result<Vec<(String, String)>, String> {
    let listing = git::run(
        repo,
        &[
            "diff",
            "--name-status",
            "-z",
            "--find-renames",
            "-l0",
            a,
            b,
            "--",
        ],
    )
    .map_err(git_error)?;
    let mut parts = std::str::from_utf8(&listing)
        .map_err(io_error)?
        .split_terminator('\0');
    let mut result = vec![];
    while let Some(status) = parts.next() {
        let path = parts.next().ok_or("TEAM_GIT_ERROR: missing diff path")?;
        if status.starts_with('R') {
            result.push((
                path.into(),
                parts
                    .next()
                    .ok_or("TEAM_GIT_ERROR: missing rename target")?
                    .into(),
            ))
        }
    }
    Ok(result)
}
struct PrivateIndex<'a> {
    repo: &'a Path,
    folder: &'a Path,
}
impl PrivateIndex<'_> {
    fn command(&self) -> Command {
        let mut c = git::command();
        c.arg("-C")
            .arg(self.repo)
            .env("GIT_INDEX_FILE", self.folder.join("index"));
        c
    }
    fn run(&self, args: &[&str]) -> Result<String, String> {
        output(self.command().args(args))
    }
    fn tree(&self, entries: &Entries) -> Result<String, String> {
        self.run(&["read-tree", "--empty"])?;
        let path = self.folder.join("entries");
        let mut f = std::io::BufWriter::new(fs::File::create(&path).map_err(io_error)?);
        for (p, e) in entries {
            write!(f, "{e}\t{p}\0").map_err(io_error)?;
        }
        f.flush().map_err(io_error)?;
        drop(f);
        output(
            self.command()
                .args(["update-index", "-z", "--index-info"])
                .stdin(fs::File::open(path).map_err(io_error)?),
        )?;
        let tree = self.run(&["write-tree"])?;
        if &self::entries(self.repo, &tree)? != entries {
            return Err("TEAM_ROUND_CHANGED: conflicting directory/file scope".into());
        }
        Ok(tree)
    }
}
fn output(c: &mut Command) -> Result<String, String> {
    let out = c.output().map_err(io_error)?;
    if !out.status.success() {
        return Err(git_error(String::from_utf8_lossy(&out.stderr)));
    }
    String::from_utf8(out.stdout)
        .map(|s| s.trim_end().into())
        .map_err(io_error)
}
fn diff_to(repo: &Path, a: &str, b: &str, path: &Path) -> Result<(), String> {
    let f = fs::File::create(path).map_err(io_error)?;
    output(
        git::command()
            .arg("-C")
            .arg(repo)
            .args([
                "diff",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--binary",
                "--full-index",
                "--src-prefix=a/",
                "--dst-prefix=b/",
                a,
                b,
                "--",
            ])
            .stdout(Stdio::from(f)),
    )?;
    Ok(())
}
fn preview(path: &Path) -> Result<String, String> {
    let f = fs::File::open(path).map_err(io_error)?;
    let mut buf = Vec::new();
    f.take(PREVIEW as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(io_error)?;
    let truncated = buf.len() > PREVIEW;
    buf.truncate(PREVIEW);
    let mut s = String::from_utf8_lossy(&buf).into_owned();
    if truncated {
        s.push_str("\n[truncated]");
    }
    Ok(s)
}
