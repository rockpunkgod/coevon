//! Legacy-compatible source identity for JUnit and evidence. Products cannot refresh their own snapshot.
use super::{
    activity::{Assignment, Journal},
    Workspace,
};
use crate::i18n::say;
use archmap_core::MapDocument;
use serde::{Serialize, Serializer};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fmt::Write,
    fs,
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};
fn err(e: impl ToString) -> String {
    e.to_string()
}
struct SortedValue<'a>(&'a Value);

impl Serialize for SortedValue<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Object(map) => {
                let entries = map.iter();
                let wrap = |(key, value)| (key, SortedValue(value));
                if entries
                    .clone()
                    .is_sorted_by(|(left, _), (right, _)| left <= right)
                {
                    serializer.collect_map(entries.map(wrap))
                } else {
                    let mut sorted: Vec<_> = entries.collect();
                    sorted.sort_unstable_by_key(|(key, _)| *key);
                    serializer.collect_map(sorted.into_iter().map(wrap))
                }
            }
            Value::Array(values) => serializer.collect_seq(values.iter().map(SortedValue)),
            value => value.serialize(serializer),
        }
    }
}

pub fn packed(value: &Value) -> Vec<u8> {
    let json = serde_json::to_string(&SortedValue(value)).unwrap();
    // serde_json already escapes the ASCII controls below space, but leaves DEL unescaped.
    if json.is_ascii() && !json.as_bytes().contains(&0x7f) {
        return json.into_bytes();
    }

    let mut escaped = String::with_capacity(json.len());
    let mut start = 0;
    for (index, c) in json.char_indices() {
        if (' '..='~').contains(&c) {
            continue;
        }
        escaped.push_str(&json[start..index]);
        for b in c.encode_utf16(&mut [0; 2]) {
            write!(escaped, "\\u{b:04x}").unwrap();
        }
        start = index + c.len_utf8();
    }
    escaped.push_str(&json[start..]);
    escaped.into_bytes()
}
pub fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}
const PRODUCTS: &str =
    "log pyc o obj elf exe dll pdb zip png jpg jpeg ico pdf a so lib db sqlite su d cyclo";
const SOURCES:&str="py pyw js mjs cjs jsx ts tsx mts cts vue svelte c cc cpp cxx c++ h hh hpp hxx ipp tpp inl ixx cppm ino pde m mm cu java kt kts scala cs swift dart groovy s asm a51 src inc go rs rb php lua ex exs sh bash ps1 psm1 zig v sv vhd r jl nim gd xaml csproj props targets toml cmake gradle ioc dts dtsi";
fn ignore(s: &str) -> bool {
    matches!(
        s,
        ".git"
            | "__pycache__"
            | ".venv"
            | "node_modules"
            | ".vs"
            | ".codebase-memory"
            | ".pytest_cache"
            | ".mypy_cache"
    )
}
fn safe_file(root: &Path, file: &str) -> Result<PathBuf, String> {
    let path = Path::new(file);
    if file.is_empty()
        || file.contains('\\')
        || file.contains(':')
        || path.components().any(|c| {
            matches!(
                c,
                Component::RootDir | Component::Prefix(_) | Component::ParentDir
            )
        })
    {
        return Err(format!("Invalid relative path: '{file}'"));
    }
    let candidate = dunce::canonicalize(root.join(path)).map_err(err)?;
    if !candidate.starts_with(root) {
        return Err(format!("Path escapes workspace: {file}"));
    }
    Ok(candidate)
}
/// Whether a folder outside Git leaves this entry out when its files are listed: caches, installed packages, and build
/// output folders.
pub(crate) fn left_out(name: &str, dir: bool) -> bool {
    ignore(name) || (dir && matches!(name, "bin" | "obj" | "build"))
}
fn list_fs(root: &Path, dir: &Path, files: &mut BTreeSet<String>) -> Result<(), String> {
    for e in fs::read_dir(dir).map_err(err)? {
        let e = e.map_err(err)?;
        let p = e.path();
        let name = e.file_name();
        let s = name.to_string_lossy();
        if ignore(&s) {
            continue;
        }
        if e.file_type().map_err(err)?.is_dir() {
            if !left_out(&s, true) && dunce::canonicalize(&p).map_err(err)? == p {
                list_fs(root, &p, files)?;
            }
        } else {
            files.insert(
                p.strip_prefix(root)
                    .map_err(err)?
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    Ok(())
}
/// How many files the code reader would list in a folder, and how many of those it reads as code (see `FileCount`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileCount {
    pub files: usize,
    pub code: usize,
    /// Counting stopped because a limit was passed: the counts are only that far.
    pub over: bool,
}

/// Whether a listed file is one the reader looks at (see `source_identity`): not in a cache or a package folder, not a
/// build product, not the map's own generated pages.
fn listed(file: &str) -> bool {
    let suffix = Path::new(file)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    !(file.split('/').any(ignore)
        || matches!(file, "docs/arch-map.md" | "docs/arch-map.html")
        || PRODUCTS.split_whitespace().any(|s| s == suffix))
}

/// Counts the files the code reader would read in `scope` the way it lists them (Git's tracked and unignored files in a
/// checkout; otherwise a walk that leaves out caches, installed packages and build output), without reading any of
/// them. Counting stops once there are more than `most_files` files or more than `most_code` the reader reads as code,
/// so a huge tree (a home folder, a monorepo) costs a moment.
pub fn count_files(
    repo: &Path,
    scope: &Path,
    most_files: usize,
    most_code: usize,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<FileCount, String> {
    use std::{io::BufRead, process::Stdio, sync::atomic::Ordering};
    let mut count = FileCount::default();
    // Takes one file; false once a limit is passed.
    let mut add = |file: &str| {
        if listed(file) {
            count.files += 1;
            if crate::facts::is_source_file(file) {
                count.code += 1;
            }
        }
        count.over = count.files > most_files || count.code > most_code;
        !count.over
    };
    let stopped = || cancel.load(Ordering::Acquire);
    if repo.join(".git").exists() {
        let rel = scope
            .strip_prefix(repo)
            .map_err(err)?
            .to_string_lossy()
            .replace('\\', "/");
        let mut child = crate::git::command()
            .arg("-C")
            .arg(repo)
            .args([
                "--literal-pathspecs",
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                if rel.is_empty() { "." } else { &rel },
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("git: {e}"))?;
        let mut out = std::io::BufReader::new(child.stdout.take().ok_or("git: no output")?);
        let mut entry = Vec::new();
        let mut seen = 0usize;
        let ended = loop {
            entry.clear();
            match out.read_until(0, &mut entry) {
                Ok(0) => break Ok(()),
                Ok(_) => {}
                Err(e) => break Err(err(e)),
            }
            if entry.last() == Some(&0) {
                entry.pop();
            }
            seen += 1;
            if seen.is_multiple_of(4096) && stopped() {
                break Err("CANCELLED".to_owned());
            }
            if !entry.is_empty() && !add(&String::from_utf8_lossy(&entry)) {
                break Ok(());
            }
        };
        drop(out);
        if count.over || ended.is_err() {
            // Git has more to say, but nothing more is needed.
            let _ = child.kill();
        }
        let status = child.wait().map_err(err)?;
        ended?;
        if !count.over && !status.success() {
            return Err("Git checkout cannot be inspected".into());
        }
        return Ok(count);
    }
    let mut dirs = vec![scope.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        if stopped() {
            return Err("CANCELLED".into());
        }
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if dir == scope => return Err(err(e)),
            // A folder that can't be listed is left to the reader to say so.
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            // `is_dir` is false for links and junctions: like the reader, the walk does not follow them.
            if left_out(&name, kind.is_dir()) {
                continue;
            }
            if kind.is_dir() {
                dirs.push(entry.path());
            } else if let Ok(rel) = entry.path().strip_prefix(repo) {
                if !add(&rel.to_string_lossy().replace('\\', "/")) {
                    return Ok(count);
                }
            }
        }
    }
    Ok(count)
}
pub fn identity(repo: &Path, scope: &Path) -> Result<Value, String> {
    let mut state = source_identity(repo, scope, None)?;
    state.manifest.retain(|file, _| {
        let path = Path::new(file);
        let suffix = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        SOURCES.split_whitespace().any(|s| s == suffix)
            || matches!(
                path.file_name().and_then(|v| v.to_str()),
                Some("CMakeLists.txt" | "Makefile" | "Cargo.lock" | "package.json" | "go.mod")
            )
    });
    let sources = Value::Array(vec![Value::Object(state.manifest), Value::Null]);
    Ok(
        json!({"commit":state.commit,"snapshot":digest(&packed(&sources)),
        "workspace_snapshot":state.workspace_snapshot,"gaps":state.gaps}),
    )
}
pub(crate) struct SourceIdentity {
    pub commit: Option<String>,
    pub workspace_snapshot: String,
    pub gaps: Vec<String>,
    pub manifest: Map<String, Value>,
}
// Win32 may normalize a standalone directory differently from the same
// component in a longer Git path. Fall back to the full path in that case.
fn sparse_prefix(file: &str) -> Option<&str> {
    let (dir, _) = file.split_once('/')?;
    if cfg!(windows)
        && (dir.ends_with([' ', '.'])
            || file.contains(['\\', ':'])
            || file.split('/').any(|part| part == ".."))
    {
        return None;
    }
    Some(dir)
}

pub(crate) fn source_identity(
    repo: &Path,
    scope: &Path,
    build: Option<&str>,
) -> Result<SourceIdentity, String> {
    let git = |args: &[&str]| {
        crate::git::command()
            .arg("-C")
            .arg(repo)
            .args(args)
            .output()
    };
    let rel = scope
        .strip_prefix(repo)
        .map_err(err)?
        .to_string_lossy()
        .replace('\\', "/");
    let commit = match git(&["rev-parse", "--verify", "HEAD"]) {
        Ok(head) if head.status.success() => Some(
            String::from_utf8(head.stdout)
                .map_err(err)?
                .trim()
                .to_owned(),
        ),
        Ok(_) => None, // A standalone folder or an unborn HEAD.
        // An offline install can read a source archive without Git. Never
        // replace a checkout's tracked/ignored file policy with a disk walk.
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && !repo.ancestors().any(|p| p.join(".git").exists()) =>
        {
            None
        }
        Err(e) => return Err(format!("git: {e}")),
    };
    let mut files = BTreeSet::new();
    let mut sparse_dirs = BTreeSet::new();
    if repo.join(".git").exists() || commit.is_some() {
        let raw = git(&[
            "--literal-pathspecs",
            "ls-files",
            "-t",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            if rel.is_empty() { "." } else { &rel },
        ])
        .map_err(err)?;
        if !raw.status.success() {
            return Err("Git checkout cannot be inspected".into());
        }
        for entry in raw.stdout.split(|b| *b == 0).filter(|f| !f.is_empty()) {
            let [tag, b' ', path @ ..] = entry else {
                return Err("Unexpected Git file listing".into());
            };
            let file = std::str::from_utf8(path).map_err(err)?;
            if *tag == b'S' {
                if let Some(dir) = sparse_prefix(file) {
                    sparse_dirs.insert(dir.to_owned());
                }
            }
            files.insert(file.to_owned());
        }
    } else {
        list_fs(repo, scope, &mut files)?;
    }
    for dir in scope.ancestors().take_while(|dir| dir.starts_with(repo)) {
        for conf in [".gitignore", ".cbmignore"] {
            let p = dir.join(conf);
            if p.is_file() {
                files.insert(
                    p.strip_prefix(repo)
                        .map_err(err)?
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    /// What one listed file turned out to be.
    enum Seen {
        NotSource,
        Gap,
        Hashed(Value),
        Unplaced,
    }
    // A skip-worktree entry can still exist on disk. Only skip the per-file
    // probes under a missing directory, keeping each null in the fingerprint.
    let absent = |dir: &str| {
        fs::symlink_metadata(repo.join(dir))
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    };
    let canonical_root = || dunce::canonicalize(repo).is_ok_and(|real| real == repo);
    sparse_dirs.retain(|dir| absent(dir));
    if !sparse_dirs.is_empty() && !canonical_root() {
        sparse_dirs.clear();
    }
    let files: Vec<String> = files.into_iter().collect();
    // Thousands of files are checked and hashed a few at a time on several threads; the result is the same.
    let seen = crate::parallel::map(&files, |f| {
        let p = Path::new(f);
        let suffix = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if f.split('/').any(ignore)
            || matches!(f.as_str(), "docs/arch-map.md" | "docs/arch-map.html")
            || PRODUCTS.split_whitespace().any(|s| s == suffix)
        {
            return Seen::NotSource;
        }
        if !sparse_dirs.is_empty() && sparse_prefix(f).is_some_and(|dir| sparse_dirs.contains(dir))
        {
            return Seen::Hashed(Value::Null);
        }
        let full = repo.join(f);
        let metadata = fs::metadata(&full).ok();
        let ancestor = if metadata.is_some() {
            full.as_path()
        } else {
            // A deleted path still needs to be checked through its closest existing ancestor.
            match full.ancestors().skip(1).find(|p| p.exists()) {
                Some(ancestor) => ancestor,
                None => return Seen::Unplaced,
            }
        };
        if !dunce::canonicalize(ancestor).is_ok_and(|real| real == ancestor)
            || metadata.as_ref().is_some_and(fs::Metadata::is_dir)
        {
            return Seen::Gap;
        }
        if metadata.is_some_and(|metadata| metadata.is_file()) {
            match super::git::digest_file(&full) {
                Ok(v) => Seen::Hashed(Value::from(v)),
                Err(_) => Seen::Gap,
            }
        } else {
            Seen::Hashed(Value::Null)
        }
    });
    if !sparse_dirs.is_empty() && (!canonical_root() || sparse_dirs.iter().any(|dir| !absent(dir)))
    {
        return Err("SOURCE_CHANGED: sparse checkout changed during inspection".into());
    }
    let (mut manifest, mut gaps) = (Map::new(), vec![]);
    for (f, seen) in files.into_iter().zip(seen) {
        match seen {
            Seen::NotSource => (),
            Seen::Gap => gaps.push(f),
            Seen::Hashed(hash) => {
                manifest.insert(f, hash);
            }
            Seen::Unplaced => return Err(say("evidence-workspace-file-can-t", &[])),
        }
    }
    Ok(SourceIdentity {
        commit,
        workspace_snapshot: digest(&packed(&json!([manifest, gaps, build]))),
        gaps,
        manifest,
    })
}
fn required<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| say("evidence-needs-non-empty-text", &[("key", &key)]))
}
fn xml(content: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(content.strip_prefix(&[239, 187, 191]).unwrap_or(content))
        .map_err(err)?;
    let xml = roxmltree::Document::parse(text)
        .map_err(|e| say("evidence-junit-xml-isn-t", &[("e", &e)]))?;
    if !matches!(
        xml.root_element().tag_name().name(),
        "testsuite" | "testsuites"
    ) {
        return Err(say("evidence-needs-junit-testsuite-testsuites", &[]));
    }
    let mut results = Map::new();
    for node in xml
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "testcase")
    {
        let name = node
            .attribute("name")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or(say("evidence-testcase-name-needs-non", &[]))?;
        let key = node
            .attribute("classname")
            .filter(|s| !s.is_empty())
            .map_or_else(|| name.into(), |c| format!("{c}::{name}"));
        let mut state = "green";
        for tag in node
            .children()
            .filter(|n| n.is_element())
            .map(|n| n.tag_name().name())
        {
            if matches!(tag, "failure" | "error") {
                state = "red";
                break;
            }
            if tag == "skipped" {
                state = "none";
            }
        }
        let prior = results.get(&key).and_then(Value::as_str);
        if prior != Some("red") && (state != "green" || prior != Some("none")) {
            results.insert(key, state.into());
        }
    }
    Ok(results.into())
}
impl Journal {
    pub(crate) fn evidence_payload(&self, kind: &str, args: &Value) -> Result<Value, String> {
        let doc: MapDocument =
            serde_json::from_slice(&fs::read(&self.map).map_err(err)?).map_err(err)?;
        let ws = Workspace::bind(&self.map, &doc, Some(&self.repo))?;
        let file = required(args, "file")?;
        let src = safe_file(&self.repo, file)?;
        if !src.is_file() {
            return Err(say("evidence-evidence-file-doesn-t", &[]));
        }
        let identity_before = identity(&ws.repo, &ws.source)?;
        let mtime = || {
            fs::metadata(&src)
                .and_then(|m| m.modified())
                .map_err(err)?
                .duration_since(UNIX_EPOCH)
                .map_err(err)
                .and_then(|d| u64::try_from(d.as_nanos()).map_err(err))
        };
        let ns = mtime()?;
        let bytes = fs::read(src.as_path()).map_err(err)?;
        let mut data = identity_before.clone();
        data["file"] = args["file"].clone();
        data["file_hash"] = digest(&bytes).into();
        data["mtime_ns"] = ns.into();
        match kind {
            "test_result" => data["results"] = xml(&bytes)?,
            "module_evidence" => {
                let m = required(args, "module")?;
                if !doc.modules.iter().any(|s| s.id == m) {
                    return Err(say("evidence-interface-module-doesn-t", &[]));
                }
                data["module"] = m.into();
                data["format"] = required(args, "format")?.into();
                data["text"] =
                    String::from_utf8_lossy(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
                        .into_owned()
                        .into();
            }
            _ => return Err(say("evidence-not-valid-kind-evidence", &[])),
        }
        if ns != mtime()? || identity_before != identity(&ws.repo, &ws.source)? {
            return Err(say("evidence-source-changed-while-reading", &[]));
        }
        Ok(data)
    }
    /// Attach only while the user-confirmed map and its module identity are still current.
    pub fn attach_module(
        &self,
        actor: &Assignment,
        module: &str,
        file: &str,
        format: &str,
        expected_revision: &str,
    ) -> Result<Value, String> {
        let _lock = super::map_edit::guard(&self.map)?;
        let bytes = fs::read(&self.map).map_err(err)?;
        if super::map_edit::revision(&self.map, &bytes)? != expected_revision {
            return Err(say("evidence-map-changed-check-module", &[]));
        }
        self.evidence(
            actor,
            "module_evidence",
            &json!({"module":module,"file":file,"format":format}),
            false,
        )
    }
    pub fn evidence(
        &self,
        actor: &Assignment,
        kind: &str,
        args: &Value,
        self_report: bool,
    ) -> Result<Value, String> {
        self.record_evidence(actor, kind, self.evidence_payload(kind, args)?, self_report)
    }
    pub(crate) fn record_evidence(
        &self,
        actor: &Assignment,
        kind: &str,
        data: Value,
        self_report: bool,
    ) -> Result<Value, String> {
        self.record(actor,kind,data,self_report,|tx,new|{
            if kind!="test_result"{return Ok(())}
            let query=format!("SELECT body FROM events WHERE json_extract(body,'$.kind')='test_result' AND {} ORDER BY seq DESC",crate::activity::WORKSPACE_MATCH);
            let mut sql=tx.prepare(&query).map_err(err)?;
            let mut rows=sql.query([self.repo.to_str().ok_or(say("proposal-workspace-path-must-be", &[]))?]).map_err(err)?;while let Some(row)=rows.next().map_err(err)?{let raw:String=row.get(0).map_err(err)?;let old:Value=serde_json::from_str(&raw).map_err(err)?;
                if ["file","file_hash","mtime_ns"].iter().all(|k|old["data"][*k]==new[*k]){
                    for k in ["commit","snapshot","workspace_snapshot","gaps"]{new[k]=old["data"][k].clone();}break;
                }
            }Ok(())
        })
    }
    pub fn answer(&self, question: &str, answer: &str, expected: &str) -> Result<String, String> {
        let row = self
            .events(0)?
            .into_iter()
            .find(|r| {
                r["kind"] == "question"
                    && r["id"] == question
                    && r["workspace"]
                        .as_str()
                        .is_some_and(|p| Path::new(p) == self.repo)
            })
            .ok_or(say("evidence-question-isn-t-in", &[]))?;
        let d = &row["data"];
        let args = json!({"ids":d["steps"],"question":d["question"],"options":d["options"],"agent":row["agent"],"answer":answer,"question_id":question});
        super::map_edit::write_checked(
            &self.map,
            Some(&self.repo),
            expected,
            super::map_edit::Edit::Decision,
            &args,
            |doc| {
                let entry = doc["history"]
                    .as_array()
                    .and_then(|a| a.iter().find(|e| e["question_id"] == question))
                    .ok_or(say("evidence-decision-record-can-t", &[]))?;
                self.record(
                    &Assignment::external("ArchMap"),
                    "answer_receipt",
                    json!({"digest":digest(&packed(entry))}),
                    false,
                    |_, _| Ok(()),
                )?;
                Ok(())
            },
        )
    }
}
pub fn view(journal: &Journal, ws: &Workspace, doc: &MapDocument) -> Result<Value, String> {
    let rows = journal.events(0)?;
    let v = if rows.iter().any(|r| r["kind"] == "test_result") {
        Some(identity(&ws.repo, &ws.source)?)
    } else {
        None
    };
    let snapshot = v.as_ref().map(|v| super::overlay::CodeIdentity {
        commit: v["commit"].as_str(),
        snapshot: v["snapshot"].as_str().unwrap_or(""),
        has_gaps: v["gaps"].as_array().is_none_or(|a| !a.is_empty()),
    });
    Ok(super::overlay::project(doc, &rows, snapshot.as_ref()))
}

#[cfg(test)]
mod packed_tests {
    use super::{digest, json, packed};

    #[test]
    fn escapes_del_in_otherwise_ascii_data() {
        assert_eq!(
            packed(&json!(["safe", "\u{7f}", "\0"])),
            br#"["safe","\u007f","\u0000"]"#
        );
    }

    #[test]
    fn preserves_the_persisted_encoding_and_digest() {
        let value = json!({
            "\u{7f}": "DEL",
            "z": {
                "\u{10000}": true,
                "\u{e000}": null,
                "b": [{"z": false, "a": [-0.0, 1.25, u64::MAX]}]
            },
            "a": "x/\"\\\u{7f}\u{0080}中🙂\0\u{0008}\t\n\u{000c}\r\u{001b}",
            "\t": "tab key"
        });
        let expected = concat!(
            r#"{"\t":"tab key","a":"x/\"\\\u007f\u0080\u4e2d\ud83d\ude42\u0000\b\t\n\f\r\u001b","#,
            r#""z":{"b":[{"a":[-0.0,1.25,18446744073709551615],"z":false}],"\ue000":null,"#,
            r#""\ud800\udc00":true},"\u007f":"DEL"}"#
        );
        let encoded = packed(&value);
        assert_eq!(encoded, expected.as_bytes());
        assert_eq!(
            digest(&encoded),
            "sha256:786df472e6f3fb3f44f6812a116b67bf06b998bcc1fda22dfc7f3f4df730ffcf"
        );
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn sparse_shortcut_requires_unambiguous_windows_paths() {
        assert_eq!(sparse_prefix("drivers/usb/core.c"), Some("drivers"));
        for path in [
            "ghost /file.c",
            "ghost./file.c",
            r"ghost/..\live/file.c",
            "ghost/../live/file.c",
            "C:/file.c",
        ] {
            assert_eq!(sparse_prefix(path), None);
        }
    }

    #[test]
    fn a_source_directory_is_a_literal_git_path() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        crate::git::run(&repo, &["init", "-q"]).unwrap();
        let scope = repo.join("ipv[4]");
        for dir in [&scope, &repo.join("ipv4")] {
            fs::create_dir(dir).unwrap();
            fs::write(dir.join("ip.c"), "int ip;").unwrap();
        }
        let snapshot = source_identity(&repo, &scope, None).unwrap();
        assert_eq!(
            snapshot.manifest.keys().collect::<Vec<_>>(),
            ["ipv[4]/ip.c"]
        );
    }

    #[test]
    fn sparse_directories_keep_missing_entries_and_detect_materialized_files() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        let git = |args: &[&str]| crate::git::run(&repo, args).unwrap();
        git(&["init", "-q"]);
        let path = "drivers/sub/dev.c";
        let file = repo.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "old").unwrap();
        git(&["add", "--", path]);
        fs::remove_file(&file).unwrap();
        fs::remove_dir(file.parent().unwrap()).unwrap();
        fs::remove_dir(repo.join("drivers")).unwrap();
        fs::write(repo.join("local.c"), "untracked").unwrap();
        let snapshot = || source_identity(&repo, &repo, Some("cfg")).unwrap();
        let ordinary = snapshot();
        git(&["update-index", "--skip-worktree", "--", path]);
        let missing = snapshot();
        assert_eq!(missing.manifest.get(path), Some(&Value::Null));
        assert_eq!(missing.manifest, ordinary.manifest);
        assert_eq!(missing.gaps, ordinary.gaps);
        assert_eq!(missing.workspace_snapshot, ordinary.workspace_snapshot);

        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "new").unwrap();
        let restored = snapshot();
        assert_eq!(restored.manifest[path], digest(b"new"));
        assert_ne!(restored.workspace_snapshot, missing.workspace_snapshot);
        fs::write(&file, "edit").unwrap();
        assert_ne!(snapshot().workspace_snapshot, restored.workspace_snapshot);
        fs::remove_file(&file).unwrap();
        assert_eq!(snapshot().workspace_snapshot, missing.workspace_snapshot);
    }

    #[test]
    fn parallel_snapshots_match_a_serial_manifest_including_deletions_and_gaps() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        let git = |args: &[&str]| crate::git::run(&repo, args).unwrap();
        git(&["init", "-q"]);
        let mut manifest = Map::new();
        for i in 0..80 {
            let file = format!("代码{i}.cpp");
            fs::write(repo.join(&file), format!("int f{i}();\n")).unwrap();
            let bytes = fs::read(repo.join(&file)).unwrap();
            manifest.insert(file, digest(&bytes).into());
        }
        for file in ["missing.h", "z.h", "a.h"] {
            fs::write(repo.join(file), "").unwrap();
            git(&["add", "--", file]);
            fs::remove_file(repo.join(file)).unwrap();
        }
        manifest.insert("missing.h".into(), Value::Null);
        let gaps = ["a.h", "z.h"];
        for file in gaps {
            fs::create_dir(repo.join(file)).unwrap();
        }
        fs::write(repo.join("output.obj"), "excluded").unwrap();
        let expected = digest(&packed(&json!([manifest, gaps, "build"])));
        for _ in 0..3 {
            let snapshot = source_identity(&repo, &repo, Some("build")).unwrap();
            assert_eq!(snapshot.manifest, manifest);
            assert_eq!(snapshot.gaps, gaps);
            assert_eq!(snapshot.workspace_snapshot, expected);
        }
    }
}

#[cfg(test)]
mod count_tests {
    use super::{count_files, FileCount};
    use std::{fs, path::Path, sync::atomic::AtomicBool};

    fn write(root: &Path, files: &[&str]) {
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x\n").unwrap();
        }
    }

    const FILES: [&str; 9] = [
        "src/main.c",
        "src/util.h",
        "README.md",
        "docs/guide.md",
        "node_modules/pkg/index.js",
        "build/out.c",
        "lib/build/gen.py",
        "app.exe",
        "tools/run.py",
    ];

    #[test]
    fn a_plain_folder_is_counted_as_the_reader_lists_it() {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        write(&root, &FILES);
        let no = AtomicBool::new(false);
        let all = count_files(&root, &root, 100, 100, &no).unwrap();
        // Packages, build output and products are not listed; three of the rest are code.
        assert_eq!(
            all,
            FileCount {
                files: 5,
                code: 3,
                over: false
            }
        );
        let sub = count_files(&root, &root.join("src"), 100, 100, &no).unwrap();
        assert_eq!(
            sub,
            FileCount {
                files: 2,
                code: 2,
                over: false
            }
        );
        // Counting stops just past a limit.
        let few = count_files(&root, &root, 100, 1, &no).unwrap();
        assert!(few.over && few.code == 2, "{few:?}");
        let few = count_files(&root, &root, 2, 100, &no).unwrap();
        assert!(few.over && few.files == 3, "{few:?}");
        assert_eq!(
            count_files(&root, &root, 100, 100, &AtomicBool::new(true)).unwrap_err(),
            "CANCELLED"
        );
    }

    #[test]
    fn a_checkout_is_counted_from_gits_listing() {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        crate::git::run(&root, &["init", "-q"]).unwrap();
        write(&root, &FILES);
        write(&root, &["ignored/skip.c", "src/more.c"]);
        fs::write(root.join(".gitignore"), "ignored/\n").unwrap();
        let no = AtomicBool::new(false);
        let all = count_files(&root, &root, 100, 100, &no).unwrap();
        // Git lists build folders the walk would leave out, and the ignore file itself; not what it ignores.
        assert_eq!(
            all,
            FileCount {
                files: 9,
                code: 6,
                over: false
            }
        );
        let few = count_files(&root, &root, 100, 2, &no).unwrap();
        assert!(few.over && few.code == 3, "{few:?}");
        let sub = count_files(&root, &root.join("src"), 100, 100, &no).unwrap();
        assert_eq!(
            sub,
            FileCount {
                files: 3,
                code: 3,
                over: false
            }
        );
    }
}
