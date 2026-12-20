//! A Linux checkout can have tens of thousands of translation units. Start with
//! the source tree and Kbuild membership, then index a chosen subsystem in detail.
//!
//! The same folder overview serves any tree too large to read in detail, or
//! with no code the reader reads: grouped by top-level folder, without Kbuild.
use super::{settle, Input, Words, MAX_CODE, MAX_STAGES, MAX_STEPS};
use crate::{git, map_code, Workspace};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

type Tree = BTreeMap<String, Vec<String>>;

/// Which overview a tree gets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A Linux kernel tree or a folder of one: subsystems grouped at the top, Kbuild's rules as links.
    Kernel { top: bool },
    /// Any other tree: its top-level folders in groups, listed by the code reader's rules.
    Folders,
}

// Bound the expensive function graph. A small, code-bearing folder such as
// net/ipv4 goes through the normal reader, even inside a large checkout.
const DETAIL_FILES: usize = 512;

fn kernel(root: &Path) -> bool {
    root.join("Kbuild").is_file()
        && root.join("Makefile").is_file()
        && root.join("init/main.c").is_file()
        && root.join("include/linux/kernel.h").is_file()
        && root.join("kernel").is_dir()
        && root.join("drivers").is_dir()
}

fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("CANCELLED".into());
    }
    Ok(())
}

// Each path occurs exactly once, including files directly in the root.
// Materialize empty intermediate folders so the offline browser can descend.
fn insert(tree: &mut Tree, file: &str) {
    let (mut dir, name) = file.rsplit_once('/').unwrap_or((".", file));
    tree.entry(dir.to_owned())
        .or_default()
        .push(name.to_owned());
    while let Some((parent, _)) = dir.rsplit_once('/') {
        if tree.contains_key(parent) {
            break;
        }
        tree.insert(parent.to_owned(), Vec::new());
        dir = parent;
    }
}

fn inventory(ws: &Workspace, kind: Kind, cancel: &AtomicBool) -> Result<Tree, String> {
    let mut tree = Tree::from([(".".to_owned(), Vec::new())]);
    if ws.repo.join(".git").exists() {
        // Git knows both spellings of names that collide on case-insensitive
        // filesystems. A listing never needs to download a missing blob.
        let bytes = git::run(
            &ws.source,
            &[
                "--literal-pathspecs",
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                ".",
            ],
        )?;
        for raw in bytes.split(|&b| b == 0).filter(|p| !p.is_empty()) {
            cancelled(cancel)?;
            insert(
                &mut tree,
                std::str::from_utf8(raw).map_err(|e| e.to_string())?,
            );
        }
    } else {
        let mut dirs = vec![ws.source.clone()];
        while let Some(dir) = dirs.pop() {
            cancelled(cancel)?;
            for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                if entry.file_name() == ".git" {
                    continue;
                }
                let ty = entry.file_type().map_err(|e| e.to_string())?;
                // Any other tree is listed as the code reader lists a folder outside Git: without caches, installed
                // packages and build output.
                if kind == Kind::Folders
                    && crate::evidence::left_out(&entry.file_name().to_string_lossy(), ty.is_dir())
                {
                    continue;
                }
                let path = entry.path();
                if ty.is_dir() {
                    dirs.push(path);
                } else if ty.is_file() || ty.is_symlink() {
                    let rel = path.strip_prefix(&ws.source).map_err(|e| e.to_string())?;
                    insert(&mut tree, &rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    for names in tree.values_mut() {
        names.sort_unstable();
        names.dedup();
    }
    Ok(tree)
}

// These are navigation groups, never execution order. Include only folders
// actually present, and retain new or vendor-specific directories as well.
const AREAS: &[(&str, &[&str])] = &[
    ("core", &["init", "kernel", "ipc", "usr"]),
    ("memory", &["mm", "lib", "rust"]),
    ("storage", &["fs", "block", "io_uring"]),
    ("network", &["net"]),
    ("devices", &["drivers", "sound"]),
    ("arch", &["arch", "virt"]),
    ("security", &["security", "crypto", "certs"]),
    ("interfaces", &["include", "samples"]),
    ("tools", &["scripts", "tools"]),
    ("docs", &["Documentation", "LICENSES"]),
];

fn groups(tree: &Tree, top: bool, words: &Words) -> Vec<(String, Vec<String>)> {
    let mut dirs: BTreeSet<_> = tree
        .keys()
        .filter(|k| !k.contains('/') && *k != ".")
        .cloned()
        .collect();
    let mut groups = Vec::new();
    if top {
        for &(area, members) in AREAS {
            let group: Vec<_> = members.iter().filter_map(|&dir| dirs.take(dir)).collect();
            if !group.is_empty() {
                groups.push((words.say(&format!("overview-{area}"), &[]), group));
            }
        }
    }
    if !dirs.is_empty() {
        let dirs: Vec<_> = dirs.into_iter().collect();
        let width = MAX_STEPS.max(dirs.len().div_ceil(MAX_STAGES - 1 - groups.len()));
        for chunk in dirs.chunks(width) {
            let label = match chunk {
                [only] => only.clone(),
                _ => format!("{} … {}", chunk[0], chunk[chunk.len() - 1]),
            };
            groups.push((label, chunk.to_vec()));
        }
    }
    if !tree["."].is_empty() {
        groups.push((words.say("overview-root", &[]), vec![".".into()]));
    }
    groups
}

fn kbuild(source: &Path) -> String {
    let name = if source.join("Kbuild").is_file() {
        "Kbuild"
    } else {
        "Makefile"
    };
    dunce::canonicalize(source.join(name))
        .ok()
        .filter(|p| p.starts_with(source))
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default()
}

// Only use literal, immediate directory targets. Conditions are displayed
// verbatim; membership in Kbuild does not mean a target was compiled.
fn rules(source: &Path) -> BTreeMap<String, String> {
    let mut rules = BTreeMap::new();
    let text = kbuild(source);
    for line in text.lines() {
        let Some((lhs, rhs)) = line.split('#').next().unwrap_or_default().split_once('=') else {
            continue;
        };
        let rule = lhs.trim().trim_end_matches(['+', ':']).trim();
        if !rule.starts_with("obj-") {
            continue;
        }
        for dir in rhs.split_whitespace().filter_map(|s| s.strip_suffix('/')) {
            if !dir.contains(['/', '$']) {
                rules
                    .entry(dir.to_owned())
                    .or_insert_with(|| rule.to_owned());
            }
        }
    }
    rules
}

/// Host programs and offset generators have a real main(), but run at build
/// time. Keep them in the file browser and out of the subsystem call graph.
pub(super) fn subsystem(source: &Path, input: &mut Input) {
    let Some(root) = source.ancestors().find(|dir| kernel(dir)) else {
        return;
    };
    let mut tools = BTreeSet::new();
    for f in &input.definitions {
        if f.kind != "function"
            || !f.file.ends_with(".c")
            || !matches!(f.name.as_str(), "main" | "schedule" | "start_kernel")
        {
            continue;
        }
        let file = source.join(&f.file);
        let Ok(rel) = file.strip_prefix(root) else {
            continue;
        };
        // The boot entry and the exported scheduler entry are well-defined
        // boundaries. Use them only when this exact definition was indexed.
        if (rel == Path::new("init/main.c") && f.name == "start_kernel")
            || (rel == Path::new("kernel/sched/core.c")
                && f.name == "schedule"
                && input.exports.contains_key(&f.key))
        {
            input.preferred_start = Some(f.key.clone());
        }
        if f.name != "main" {
            continue;
        }
        let Ok(file) = dunce::canonicalize(file) else {
            continue;
        };
        if !file.starts_with(source) {
            continue;
        }
        let stem = file.file_stem().unwrap_or_default().to_string_lossy();
        let host = kbuild(file.parent().unwrap()).lines().any(|line| {
            let Some((lhs, rhs)) = line.split('#').next().unwrap_or_default().split_once('=')
            else {
                return false;
            };
            matches!(
                lhs.trim().trim_end_matches(['+', ':']).trim(),
                "hostprogs" | "hostprogs-y" | "hostprogs-always-y"
            ) && rhs.split_whitespace().any(|name| name == stem)
        });
        if host
            || fs::read_to_string(&file).is_ok_and(|s| {
                s.contains("#include <linux/kbuild.h>")
                    && s.lines().any(|l| l.trim() == "#define COMPILE_OFFSETS")
            })
        {
            tools.insert(f.file.clone());
        }
    }
    input.definitions.retain(|f| !tools.contains(&f.file));
}

/// Files that say what a folder of any project is and how it is built.
const LANDMARKS: [&str; 16] = [
    "README.md",
    "README",
    "README.rst",
    "README.txt",
    "Makefile",
    "CMakeLists.txt",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "setup.py",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "meson.build",
    "BUILD.bazel",
];

fn anchors(dir: &str, tree: &Tree, kind: Kind, valid: &mut dyn FnMut(&str) -> bool) -> Vec<String> {
    let files = &tree[dir];
    let prefix = if dir == "." {
        String::new()
    } else {
        format!("{dir}/")
    };
    let mut code = Vec::new();
    let kernel = matches!(kind, Kind::Kernel { .. });
    if kernel && dir == "init" && valid("init/main.c:start_kernel") {
        code.push("init/main.c:start_kernel".to_owned());
    }
    let landmarks: &[&str] = if kernel {
        &["Kbuild", "Makefile", "Kconfig", "README", "index.rst"]
    } else {
        &LANDMARKS
    };
    for key in landmarks {
        if files.binary_search_by(|x| x.as_str().cmp(key)).is_ok() {
            let path = format!("{prefix}{key}");
            if valid(&path) {
                code.push(path);
            }
        }
    }
    let first_code = |s: &&String| {
        if kernel {
            s.ends_with(".c") || s.ends_with(".rs")
        } else {
            crate::facts::is_source_file(s)
        }
    };
    if let Some(file) = files.iter().find(first_code) {
        let path = format!("{prefix}{file}");
        if !code.contains(&path) && valid(&path) {
            code.push(path);
        }
    }
    // Some groups, including LICENSES, have files only in subdirectories.
    if code.is_empty() {
        let direct = files.iter().map(|file| format!("{prefix}{file}"));
        let nested = tree
            .range(prefix.clone()..)
            .take_while(|(path, _)| !prefix.is_empty() && path.starts_with(&prefix))
            .flat_map(|(path, names)| names.iter().map(move |file| format!("{path}/{file}")));
        if let Some(path) = direct.chain(nested).find(|file| valid(file)) {
            code.push(path);
        }
    }
    code
}

pub(super) fn overview(
    ws: &Workspace,
    project: &str,
    lang: &str,
    cancel: &AtomicBool,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<Option<Value>, String> {
    cancelled(cancel)?;
    let Some(kernel_root) = ws.source.ancestors().find(|dir| kernel(dir)) else {
        return Ok(None);
    };
    let top = ws.source == kernel_root;
    let kind = Kind::Kernel { top };
    let tree = inventory(ws, kind, cancel)?;
    let files: usize = tree.values().map(Vec::len).sum();
    if files == 0
        || (!top
            && files <= DETAIL_FILES
            && tree.values().flatten().any(|f| {
                f.ends_with(".c") || f.ends_with(".h") || f.ends_with(".rs") || f.ends_with(".py")
            }))
    {
        return Ok(None);
    }
    draw(ws, project, lang, cancel, progress, kind, tree)
}

/// The folder overview of any tree, however large or small (see `first_map::folder_overview`). A folder with no files
/// has none.
pub(super) fn folders(
    ws: &Workspace,
    project: &str,
    lang: &str,
    cancel: &AtomicBool,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<Value, String> {
    cancelled(cancel)?;
    let kind = match ws.source.ancestors().find(|dir| kernel(dir)) {
        Some(root) => Kind::Kernel {
            top: ws.source == root,
        },
        None => Kind::Folders,
    };
    let tree = inventory(ws, kind, cancel)?;
    draw(ws, project, lang, cancel, progress, kind, tree)?
        .ok_or_else(|| Words::new(lang).say("overview-empty-folder", &[]))
}

fn draw(
    ws: &Workspace,
    project: &str,
    lang: &str,
    cancel: &AtomicBool,
    progress: &(dyn Fn(&'static str) + Sync),
    kind: Kind,
    tree: Tree,
) -> Result<Option<Value>, String> {
    let files: usize = tree.values().map(Vec::len).sum();
    if files == 0 {
        return Ok(None);
    }
    let mut counts = BTreeMap::<&str, usize>::new();
    for (dir, names) in &tree {
        *counts.entry(dir.split('/').next().unwrap()).or_default() += names.len();
    }
    let words = Words::new(lang);
    let mut valid = settle::validator(&ws.source)?;
    let (top, membership) = match kind {
        Kind::Kernel { top } => (top, rules(&ws.source)),
        Kind::Folders => (false, BTreeMap::new()),
    };
    let mut stages = Vec::new();
    let mut targets = Vec::new();
    let mut anchored = 0;
    let mut root_step = None;
    progress("drafting");
    for (pos, (title, dirs)) in groups(&tree, top, &words).into_iter().enumerate() {
        let sid = char::from(b'A' + pos as u8).to_string();
        let mut nodes = Vec::new();
        for (i, chunk) in dirs.chunks(dirs.len().div_ceil(MAX_STEPS)).enumerate() {
            cancelled(cancel)?;
            let id = format!("{sid}{}", i + 1);
            let mut code = Vec::new();
            let count: usize = chunk.iter().map(|d| counts[d.as_str()]).sum();
            for dir in chunk {
                if code.len() < MAX_CODE {
                    code.extend(anchors(dir, &tree, kind, &mut valid));
                }
            }
            code.truncate(MAX_CODE);
            anchored += code.len();
            let name = if chunk[0] == "." {
                if code.iter().any(|c| c == "Kbuild" || c == "Makefile") {
                    root_step = Some(id.clone());
                }
                title.clone()
            } else if chunk.len() == 1 {
                if let Some(rule) = membership.get(&chunk[0]) {
                    targets.push((id.clone(), rule));
                }
                chunk[0].clone()
            } else {
                format!("{} … {}", chunk[0], chunk[chunk.len() - 1])
            };
            let folders = if chunk[0] == "." { &[][..] } else { chunk };
            let mut what = words.say("overview-count", &[("files", (count as i64).into())]);
            if let Some(rule) = membership.get(&name) {
                what.push_str(&format!("  {rule} · {name}/"));
            }
            nodes.push(json!({"id":id,"title":name,"what":what,"folders":folders,"files":count,"code":code}));
        }
        stages.push(
            json!({"id":sid,"name":title,"parallel":true,"main":false,"lane":"tree","nodes":nodes}),
        );
    }
    if stages.is_empty() {
        return Ok(None);
    }
    let links: Vec<_> = match root_step {
        Some(root) => targets
            .into_iter()
            .map(|(to, rule)| json!({"from":root,"to":to,"label":rule}))
            .collect(),
        None => Vec::new(),
    };
    let mut root = map_code::root_of(ws);
    if root.is_empty() {
        root.push('.');
    }
    let unreviewed: Vec<_> = stages.iter().map(|s| &s["id"]).collect();
    let summary = match kind {
        Kind::Kernel { .. } => "overview-summary",
        Kind::Folders => "overview-summary-folders",
    };
    let map = json!({
        "schema":2, "project":project,"repo":ws.repo,"root":root,
        "version":words.say("first-map-version", &[]),
        "summary":words.say(summary,&[("files",(files as i64).into()),("dirs",((tree.len()-1) as i64).into())]),
        "lanes":[{"id":"tree","label":words.say("overview-lane",&[])}],
        "stages":stages,"start":"A1","modules":[],"links":links,"history":[],
        "draft":{"by":"code","unreviewed":unreviewed,"coverage":{"kind":"source_tree","files":files,"covered":files,"anchored":anchored,"left":[],"left_dirs":0,"aside":[]}},
        "overview":{"kind":"source_tree","files":files,"directories":tree.len()-1},
    });
    progress("checking");
    let mut map = settle::settle(map, &ws.repo, &ws.source, &words)?;
    cancelled(cancel)?;
    map["overview"]["tree"] = serde_json::to_value(tree).map_err(|e| e.to_string())?;
    Ok(Some(map))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_overview_partitions_every_file_and_keeps_nested_only_directories() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        for (file, text) in [
            (
                "Kbuild",
                "obj-y += init/ kernel/\nobj-$(CONFIG_NET) += net/ # ghost/\n",
            ),
            ("Makefile", "VERSION = 7\n"),
            ("init/main.c", "void start_kernel(void) {}"),
            ("kernel/fork.c", "void fork_task(void) {}"),
            ("include/linux/kernel.h", "void start_kernel(void);"),
            ("drivers/vendor/device.c", "void probe(void) {}"),
            ("net/ipv4/ip.c", "void receive(void) {}"),
            ("LICENSES/preferred/GPL-2.0", "license"),
            ("new-subsystem/dir/next/test.c", "void work(void) {}"),
        ] {
            let path = repo.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let mut ws = Workspace {
            repo: repo.clone(),
            source: repo.clone(),
        };
        let cancel = AtomicBool::new(false);
        let draw = |ws: &Workspace| overview(ws, "kernel", "en", &cancel, &|_| ()).unwrap();
        let map = draw(&ws).unwrap();
        assert_eq!(map["overview"]["files"], 9);
        assert_eq!(map["overview"]["tree"]["new-subsystem/dir"], json!([]));
        let doc: archmap_core::MapDocument = serde_json::from_value(map.clone()).unwrap();
        assert_eq!(
            doc.nodes()
                .map(|n| n.extra["files"].as_u64().unwrap())
                .sum::<u64>(),
            9
        );
        assert!(doc
            .nodes()
            .any(|n| n.title == "LICENSES" && n.code == ["LICENSES/preferred/GPL-2.0"]));
        assert_eq!(doc.edges().len(), 3);
        assert!(doc.edges().iter().any(|e| e.label == "obj-$(CONFIG_NET)"));
        assert!(crate::check::problems(&doc, &repo, &repo)
            .unwrap()
            .is_empty());
        ws.source = repo.join("net/ipv4");
        assert!(draw(&ws).is_none());
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(
            overview(&ws, "kernel", "en", &cancel, &|_| ()).unwrap_err(),
            "CANCELLED"
        );
    }

    /// A kernel tree with every kind of folder the kernel overview treats differently.
    fn kernel_fixture(repo: &Path) {
        let mut files = vec![
            (
                "Kbuild".to_owned(),
                "obj-y += init/ kernel/ mm/\nobj-$(CONFIG_NET) += net/ # ghost/\nobj-m += drivers/\n"
                    .to_owned(),
            ),
            ("Makefile".into(), "VERSION = 7\n".into()),
            ("README".into(), "Linux\n".into()),
            ("init/main.c".into(), "void start_kernel(void) {}\n".into()),
            ("init/Kconfig".into(), "config INIT\n".into()),
            ("kernel/fork.c".into(), "void fork_task(void) {}\n".into()),
            ("kernel/Makefile".into(), "obj-y += fork.o\n".into()),
            (
                "include/linux/kernel.h".into(),
                "void start_kernel(void);\n".into(),
            ),
            ("drivers/Makefile".into(), "obj-y += vendor/\n".into()),
            ("drivers/vendor/device.c".into(), "void probe(void) {}\n".into()),
            ("net/ipv4/ip.c".into(), "void receive(void) {}\n".into()),
            ("mm/README".into(), "memory\n".into()),
            ("rust/kernel/lib.rs".into(), "pub fn f() {}\n".into()),
            ("LICENSES/preferred/GPL-2.0".into(), "license\n".into()),
            ("Documentation/index.rst".into(), "docs\n".into()),
            ("Documentation/admin/guide.rst".into(), "guide\n".into()),
            (
                "new-subsystem/dir/next/test.c".into(),
                "void work(void) {}\n".into(),
            ),
        ];
        for i in 0..23 {
            files.push((format!("extra{i:02}/notes.txt"), format!("{i}\n")));
        }
        for (file, text) in files {
            let path = repo.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    fn shown(map: Option<Value>) -> String {
        match map {
            None => "none".into(),
            Some(mut map) => {
                map["repo"] = "<repo>".into();
                serde_json::to_string_pretty(&map).unwrap()
            }
        }
    }

    /// The kernel overview is what it was before the overview served any tree: `kernel_golden.txt` was written by the
    /// kernel-only code from this same fixture.
    #[test]
    fn the_kernel_overview_is_unchanged_byte_for_byte() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        kernel_fixture(&repo);
        let cancel = AtomicBool::new(false);
        let mut out = String::new();
        let mut any_tree = String::new();
        for (sub, lang) in [
            (".", "en"),
            (".", "zh-CN"),
            ("Documentation", "fr"),
            ("drivers", "en"),
        ] {
            let ws = Workspace {
                repo: repo.clone(),
                source: dunce::canonicalize(repo.join(sub)).unwrap(),
            };
            let map = overview(&ws, "kernel", lang, &cancel, &|_| ()).unwrap();
            out.push_str(&format!("== {sub} {lang}\n{}\n", shown(map.clone())));
            // Asked for any tree, a kernel tree gets the same kernel overview.
            if map.is_some() {
                let any = folders(&ws, "kernel", lang, &cancel, &|_| ()).unwrap();
                any_tree.push_str(&format!("== {sub} {lang}\n{}\n", shown(Some(any))));
            }
        }
        let golden = include_str!("kernel_golden.txt").replace("\r\n", "\n");
        assert!(out == golden, "the kernel overview changed:\n{out}");
        let without_detail: String = golden
            .split("== ")
            .filter(|part| !part.is_empty() && !part.starts_with("drivers"))
            .map(|part| format!("== {part}"))
            .collect();
        assert!(any_tree == without_detail, "{any_tree}");
    }

    fn doc_node<'a>(map: &'a Value, title: &str) -> &'a Value {
        map["stages"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["nodes"].as_array().unwrap())
            .find(|n| n["title"] == title)
            .unwrap_or_else(|| panic!("no step {title}: {map:#}"))
    }

    #[test]
    fn any_tree_gets_a_folder_overview_listed_by_the_readers_rules() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        for (file, text) in [
            ("README.md", "# Shop\n"),
            ("Cargo.toml", "[package]\n"),
            ("src/main.rs", "fn main() {}\n"),
            ("src/orders/mod.rs", "pub fn create() {}\n"),
            ("web/package.json", "{}\n"),
            ("web/app.ts", "export function run() {}\n"),
            ("docs/guide/intro.md", "intro\n"),
            ("node_modules/left/index.js", "module.exports = 1;\n"),
            ("build/out.txt", "built\n"),
            ("tools/gen.py", "def gen():\n    pass\n"),
            ("tools/build/made.py", "def made():\n    pass\n"),
        ] {
            let path = repo.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let ws = Workspace {
            repo: repo.clone(),
            source: repo.clone(),
        };
        let cancel = AtomicBool::new(false);
        let map = folders(&ws, "shop", "en", &cancel, &|_| ()).unwrap();
        // Installed packages and build output are left out, as the reader leaves them out of a folder outside Git.
        assert_eq!(map["overview"]["files"], 8, "{map:#}");
        let tree = &map["overview"]["tree"];
        assert!(tree.get("node_modules").is_none() && tree.get("node_modules/left").is_none());
        assert!(tree.get("build").is_none() && tree.get("tools/build").is_none());
        assert_eq!(tree["tools"], json!(["gen.py"]));
        let tools = doc_node(&map, "tools");
        assert_eq!(tools["code"], json!(["tools/gen.py"]));
        assert_eq!(
            doc_node(&map, "docs")["code"],
            json!(["docs/guide/intro.md"])
        );
        assert_eq!(map["links"], json!([]));
        assert!(!map["summary"].as_str().unwrap().contains("Kbuild"));
        let doc: archmap_core::MapDocument = serde_json::from_value(map.clone()).unwrap();
        let src = doc.nodes().find(|n| n.title == "src").unwrap();
        assert_eq!(src.code, ["src/main.rs"]);
        let web = doc.nodes().find(|n| n.title == "web").unwrap();
        assert_eq!(web.code, ["web/package.json", "web/app.ts"]);
        let top = doc
            .nodes()
            .find(|n| n.extra["folders"] == json!([]))
            .unwrap();
        assert_eq!(top.code, ["README.md", "Cargo.toml"]);
        assert!(crate::check::problems(&doc, &repo, &repo)
            .unwrap()
            .is_empty());
        let empty = tempfile::tempdir().unwrap();
        let ws = Workspace {
            repo: dunce::canonicalize(empty.path()).unwrap(),
            source: dunce::canonicalize(empty.path()).unwrap(),
        };
        assert_eq!(
            folders(&ws, "empty", "en", &cancel, &|_| ()).unwrap_err(),
            Words::new("en").say("overview-empty-folder", &[])
        );
    }
}
