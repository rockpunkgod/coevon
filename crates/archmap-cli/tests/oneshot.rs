//! `coevon map`: from a folder to its page in one command, with a state folder of the test's own (kept maps go there),
//! never a browser (except a stand-in on macOS and Linux), and never a write into the folder mapped.
mod common;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Place {
    _tmp: tempfile::TempDir,
    root: PathBuf,
}

impl Place {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        Self { _tmp: tmp, root }
    }

    /// Kept maps go under `state/maps`.
    fn maps(&self) -> PathBuf {
        self.root.join("state/maps")
    }

    fn coevon(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_coevon"));
        for name in [
            "ARCHMAP_TASK_REPO",
            "ARCHMAP_TASK_MAP",
            "COEVON_TIMINGS",
            "COEVON_MAP_MOST_CODE",
            "COEVON_MAP_MOST_FILES",
            "COEVON_MAPS",
            "LC_ALL",
            "LC_MESSAGES",
            "LANG",
        ] {
            command.env_remove(name);
        }
        command
            .env("ARCHMAP_LANGUAGE", "en")
            .env(
                "ARCHMAP_DESKTOP_STATE",
                self.root.join("state/workspace.json"),
            )
            .env("ARCHMAP_ACTIVITY_ROOT", self.root.join("activity"))
            .env("COEVON_HOME", self.root.join("coevon"))
            .current_dir(&self.root);
        command
    }

    /// `coevon map <folder> --no-open --json <more>` without a code reader.
    fn map(&self, folder: &Path, more: &[&str]) -> Output {
        self.coevon()
            .env("COEVON_CBM", self.root.join("no-such-reader"))
            .arg("map")
            .arg(folder)
            .args(["--no-open", "--json"])
            .args(more)
            .output()
            .unwrap()
    }
}

/// The one JSON object a successful `--json` run prints, and nothing else.
fn said(out: &Output) -> Value {
    let stdout = String::from_utf8(out.stdout.clone()).unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    let value: Value =
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("{e}: {stdout}\n{stderr}"));
    assert_eq!(stdout.trim_end().lines().count(), 1, "{stdout}");
    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["html", "map", "kind", "stages", "steps", "files", "seconds"]
    );
    for key in ["html", "map"] {
        let path = Path::new(value[key].as_str().unwrap());
        assert!(path.is_absolute() && path.is_file(), "{value}");
    }
    assert!(value["seconds"].is_f64() || value["seconds"].is_u64());
    value
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn write(root: &Path, files: &[(&str, &str)]) {
    for (file, text) in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// Every file and folder under `root` with its contents, to see that nothing was written there.
fn listing(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                all.insert(format!("{name}/"), Vec::new());
                dirs.push(path);
            } else {
                all.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    all
}

const SHOP: [(&str, &str); 4] = [
    ("app.py", "from orders import create\n\ndef main():\n    create({})\n"),
    ("orders.py", "def create(order):\n    return check(order)\n\ndef check(order):\n    return bool(order)\n"),
    ("web/page.js", "export function show() { return 1; }\n"),
    ("README.md", "# Shop\n"),
];

#[test]
fn without_a_reader_a_plain_folder_gets_a_folder_overview_and_nothing_is_written_into_it() {
    let place = Place::new();
    let folder = place.root.join("shop");
    write(&folder, &SHOP);
    let before = listing(&folder);
    let out = place.map(&folder, &[]);
    let done = said(&out);
    assert_eq!(done["kind"], "overview");
    assert_eq!(done["files"], 4);
    assert!(done["stages"].as_u64().unwrap() >= 1 && done["steps"].as_u64().unwrap() >= 1);
    assert!(
        stderr(&out).contains("The code reader can't be used, so the map is a folder overview"),
        "{}",
        stderr(&out)
    );
    let html = Path::new(done["html"].as_str().unwrap());
    let map = Path::new(done["map"].as_str().unwrap());
    assert!(html.starts_with(place.maps()) && map.starts_with(place.maps()));
    assert_eq!(html.parent(), map.parent());
    let page = fs::read_to_string(html).unwrap();
    assert!(page.starts_with("<html lang=\"en\" dir=\"ltr\">"));
    assert!(
        !page.contains("http-equiv"),
        "the map, not the waiting page"
    );
    let kept: Value = serde_json::from_slice(&fs::read(map).unwrap()).unwrap();
    assert_eq!(kept["overview"]["kind"], "source_tree");
    assert_eq!(listing(&folder), before, "nothing written into the folder");
}

#[test]
fn a_checkout_is_left_as_it_was_and_its_own_map_is_used_as_it_is() {
    let place = Place::new();
    let repo = place.root.join("shop");
    write(&repo, &SHOP);
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "shop"]);
    let status = || git(&repo, &["status", "--porcelain", "--ignored"]);
    let before = status();
    assert_eq!(said(&place.map(&repo, &[]))["kind"], "overview");
    assert_eq!(status(), before);

    // A1's location is an anchor, which only the code reader can check: without one it is not a mismatch.
    let own = json!({
        "schema": 2, "project": "Shop", "root": ".",
        "stages": [{"id": "A", "name": "Orders", "main": true, "nodes": [
            {"id": "A1", "title": "Create", "what": "Creates an order", "code": ["orders.py"],
                "anchors": [{"id": "a1", "kind": "file", "file": "orders.py"}]},
            {"id": "A2", "title": "Gone", "what": "Was here once", "code": ["orders.py:gone"]},
        ]}],
    });
    write(&repo, &[("docs/arch-map.json", &own.to_string())]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "map"]);
    let before = status();
    let out = place.map(&repo, &["--refresh"]);
    let done = said(&out);
    assert_eq!(done["kind"], "existing");
    assert_eq!(done["steps"], 2);
    assert_eq!(
        Path::new(done["map"].as_str().unwrap()),
        repo.join("docs/arch-map.json")
    );
    assert!(Path::new(done["html"].as_str().unwrap()).starts_with(place.maps()));
    let told = stderr(&out);
    assert!(told.contains("Using the repository's own map"), "{told}");
    assert!(told.contains("--refresh doesn't apply"), "{told}");
    // What no longer matches is said briefly; the page is made anyway.
    assert!(told.contains("don't match in 1 place"), "{told}");
    assert!(told.contains("orders.py:gone"), "{told}");
    assert!(!told.contains("ENGINE_"), "no machine words: {told}");
    assert_eq!(status(), before, "nothing written into the repository");
}

#[test]
fn a_tree_too_large_to_read_at_once_gets_an_overview_and_a_part_to_map_next() {
    let place = Place::new();
    let folder = place.root.join("big");
    write(
        &folder,
        &[
            ("core/a.c", "int a(void) { return 1; }\n"),
            ("core/b.c", "int b(void) { return 2; }\n"),
            ("core/c.c", "int c(void) { return 3; }\n"),
            ("lib/d.c", "int d(void) { return 4; }\n"),
        ],
    );
    let out = place
        .coevon()
        .env("COEVON_MAP_MOST_CODE", "2")
        .env("COEVON_TIMINGS", "1")
        .args(["map", "big", "--no-open", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    assert_eq!(done["kind"], "overview");
    let told = stderr(&out);
    let example = Path::new("big").join("core").display().to_string();
    assert!(
        told.contains("too large to read all of its code at once"),
        "{told}"
    );
    assert!(told.contains(&format!("coevon map {example}")), "{told}");
    // The phases and their times, on stderr only.
    assert!(
        told.contains("coevon timings (seconds):") && told.contains("count"),
        "{told}"
    );
    let out = place
        .coevon()
        .env("COEVON_MAP_MOST_CODE", "2")
        .env("COEVON_CBM", place.root.join("no-such-reader"))
        .args(["map", "big", "--no-open", "--json", "--full"])
        .output()
        .unwrap();
    assert_eq!(said(&out)["kind"], "overview");
    assert!(
        stderr(&out).contains("The code reader can't be used"),
        "--full reads the code: {}",
        stderr(&out)
    );
}

#[test]
fn the_home_folder_the_folders_above_it_and_roots_are_refused_unless_full() {
    let place = Place::new();
    let home = place.root.join("home");
    write(
        &home,
        &[
            ("notes.txt", "x\n"),
            ("code/shop/app.py", "def main():\n    pass\n"),
        ],
    );
    let run = |folder: &Path, more: &[&str]| {
        let mut command = place.coevon();
        command.env("HOME", &home).env("USERPROFILE", &home);
        command
            .env("COEVON_CBM", place.root.join("no-such-reader"))
            .arg("map")
            .arg(folder)
            .args(["--no-open", "--json"])
            .args(more)
            .output()
            .unwrap()
    };
    let top = place.root.ancestors().last().unwrap().to_path_buf();
    for broad in [&home, &place.root, &top] {
        let out = run(broad, &[]);
        assert!(!out.status.success(), "{}", broad.display());
        assert!(out.stdout.is_empty(), "nothing on stdout when it fails");
        assert!(
            stderr(&out).contains("is your home folder, a folder above it or the root of a drive"),
            "{}",
            stderr(&out)
        );
    }
    assert_eq!(said(&run(&home.join("code/shop"), &[]))["kind"], "overview");
    assert_eq!(said(&run(&home, &["--full"]))["kind"], "overview");
}

#[test]
fn a_kept_draft_is_drawn_again_until_someone_works_on_it_and_refresh_keeps_the_old_one() {
    let place = Place::new();
    let folder = place.root.join("shop");
    write(&folder, &SHOP);
    let first = said(&place.map(&folder, &[]));
    let map = PathBuf::from(first["map"].as_str().unwrap());
    let kept = map.parent().unwrap().to_path_buf();
    let drawn = fs::read(&map).unwrap();
    // Nobody touched it: drawn again, nothing kept aside.
    let again = place.map(&folder, &[]);
    assert_eq!(said(&again)["kind"], "overview");
    assert!(!stderr(&again).contains("Using the map kept"));
    let names = || {
        let mut names: Vec<String> = fs::read_dir(&kept)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    assert_eq!(
        names(),
        [".arch-map.drawn", "arch-map.html", "arch-map.json"]
    );

    // Someone records a change on it: it is used as it is.
    let mut worked: Value = serde_json::from_slice(&drawn).unwrap();
    worked["history"] = json!([{"at": "2026-12-14 10:00", "ids": ["A1"], "note": "looked"}]);
    let worked = serde_json::to_vec_pretty(&worked).unwrap();
    fs::write(&map, &worked).unwrap();
    let out = place.map(&folder, &[]);
    let done = said(&out);
    assert_eq!(done["kind"], "existing");
    assert_eq!(Path::new(done["map"].as_str().unwrap()), map);
    assert!(
        stderr(&out).contains("Using the map kept for this folder"),
        "{}",
        stderr(&out)
    );
    assert_eq!(fs::read(&map).unwrap(), worked, "used as it is");

    // --refresh draws it again, keeping the worked-on map beside it.
    let out = place.map(&folder, &["--refresh"]);
    assert_eq!(said(&out)["kind"], "overview");
    assert!(
        stderr(&out).contains("The earlier map was kept as"),
        "{}",
        stderr(&out)
    );
    let backups: Vec<String> = names()
        .into_iter()
        .filter(|n| n.starts_with("arch-map.json.before-refresh-"))
        .collect();
    assert_eq!(backups.len(), 1, "{:?}", names());
    assert_eq!(fs::read(kept.join(&backups[0])).unwrap(), worked);
    assert_ne!(fs::read(&map).unwrap(), worked);
}

#[test]
fn out_writes_the_map_and_page_where_asked_and_failures_print_nothing_on_stdout() {
    let place = Place::new();
    let folder = place.root.join("shop");
    write(&folder, &SHOP);
    let out_dir = place.root.join("pages");
    let done = said(&place.map(&folder, &["--out", out_dir.to_str().unwrap()]));
    assert_eq!(
        Path::new(done["html"].as_str().unwrap()),
        out_dir.join("arch-map.html")
    );
    assert_eq!(
        Path::new(done["map"].as_str().unwrap()),
        out_dir.join("arch-map.json")
    );
    assert!(!place.maps().exists(), "nothing kept elsewhere");
    for more in [&["--lang", "klingon"][..], &[][..]] {
        let missing = place.root.join("no-such-folder");
        let out = place.map(&missing, more);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
    }
    let out = place.map(&place.root.join("no-such-folder"), &[]);
    assert!(
        stderr(&out).contains("There is no folder"),
        "{}",
        stderr(&out)
    );
    let out = place.map(&folder, &["--lang", "klingon"]);
    assert!(
        stderr(&out).contains("There is no interface language"),
        "{}",
        stderr(&out)
    );
    // A person's own language, from the locale, without --json: one sentence on stdout.
    let out = place
        .coevon()
        .env_remove("ARCHMAP_LANGUAGE")
        .env("LC_ALL", "fr_FR.UTF-8")
        .env("COEVON_CBM", place.root.join("no-such-reader"))
        .args(["map", "shop", "--no-open"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with("Vue d’ensemble des dossiers de shop"),
        "{stdout}"
    );
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
}

#[test]
fn interactive_maps_follow_the_interface_but_first_map_defaults_to_english() {
    let place = Place::new();
    let repo = place.root.join("kernel");
    write(
        &repo,
        &[
            ("Kbuild", "obj-y += init/\n"),
            ("Makefile", "VERSION = 6\nPATCHLEVEL = 12\n"),
            ("init/main.c", "void start_kernel(void) {}\n"),
            ("include/linux/kernel.h", "void start_kernel(void);\n"),
            ("kernel/work.c", "void work(void) {}\n"),
            ("drivers/io.c", "void io(void) {}\n"),
        ],
    );
    let command = || {
        let mut cmd = place.coevon();
        cmd.env("ARCHMAP_LANGUAGE", "ru")
            .env("COEVON_CBM", place.root.join("no-such-reader"));
        cmd
    };
    for (args, interactive, agent) in [
        (&[][..], "Черновик", "Draft"),
        (&["--lang", "zh-CN"][..], "草图", "草图"),
    ] {
        let out = command()
            .arg("map")
            .arg(&repo)
            .args(["--no-open", "--json"])
            .args(args)
            .output()
            .unwrap();
        let map = fs::read_to_string(said(&out)["map"].as_str().unwrap()).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&map).unwrap()["version"],
            interactive
        );

        let out = command()
            .arg("--repo")
            .arg(&repo)
            .arg("first-map")
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", stderr(&out));
        assert_eq!(
            serde_json::from_slice::<Value>(&out.stdout).unwrap()["version"],
            agent
        );
    }
}

#[test]
fn the_reader_draws_a_first_map_whose_page_goes_down_to_functions() {
    if common::reader().is_none() {
        return;
    }
    let place = Place::new();
    let repo = place.root.join("fixture");
    write(
        &repo,
        &[
            ("types.h", "typedef int count_t;\n"),
            (
                "entry.c",
                "#include \"types.h\"\ncount_t next(count_t value);\nint main(void) { return next(1) == 2 ? 0 : 1; }\n",
            ),
            (
                "util.c",
                "#include \"types.h\"\ncount_t next(count_t value) { return value + 1; }\n",
            ),
        ],
    );
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "fixture"]);
    let before = git(&repo, &["status", "--porcelain", "--ignored"]);
    let run = || {
        place
            .coevon()
            .args(["map", "fixture", "--no-open", "--json"])
            .output()
            .unwrap()
    };
    let out = run();
    let done = said(&out);
    assert_eq!(done["kind"], "draft", "{}", stderr(&out));
    assert!(done["steps"].as_u64().unwrap() >= 1);
    assert_eq!(done["files"], 3);
    let page = fs::read_to_string(done["html"].as_str().unwrap()).unwrap();
    assert!(
        page.contains(r#""drill":{"#),
        "the page carries functions and calls"
    );
    assert!(page.contains("next"));
    assert_eq!(git(&repo, &["status", "--porcelain", "--ignored"]), before);
    // Drawn again while nobody has touched it.
    assert_eq!(said(&run())["kind"], "draft");

    // A folder's own map is used with the functions read once, its anchors checked against them; in a tree too large
    // to read, the code is not read at all.
    let own = place.root.join("own");
    write(
        &own,
        &[
            ("types.h", "typedef int count_t;\n"),
            (
                "util.c",
                "#include \"types.h\"\ncount_t next(count_t value) { return value + 1; }\n",
            ),
            (
                "docs/arch-map.json",
                &json!({
                    "schema": 2, "project": "Own", "root": ".",
                    "stages": [{"id": "A", "name": "Start", "main": true, "nodes": [
                        {"id": "A1", "title": "Next", "what": "Adds one", "code": ["util.c"],
                            "anchors": [{"id": "a1", "kind": "file", "file": "util.c"}]},
                    ]}],
                })
                .to_string(),
            ),
        ],
    );
    let before = listing(&own);
    let out = place
        .coevon()
        .env("COEVON_TIMINGS", "1")
        .args(["map", "own", "--no-open", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    let told = stderr(&out);
    assert_eq!(done["kind"], "existing", "{told}");
    assert!(!told.contains("don't match"), "{told}");
    let page = fs::read_to_string(done["html"].as_str().unwrap()).unwrap();
    assert!(page.contains(r#""drill":{"#), "{told}");
    let phases = |told: &str| -> Vec<String> {
        told.lines()
            .skip_while(|l| !l.starts_with("coevon timings"))
            .skip(1)
            .filter_map(|l| l.split_whitespace().next().map(str::to_owned))
            .collect()
    };
    assert!(phases(&told).contains(&"index".to_owned()), "{told}");
    let out = place
        .coevon()
        .env("COEVON_TIMINGS", "1")
        .env("COEVON_MAP_MOST_CODE", "1")
        .args(["map", "own", "--no-open", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    let told = stderr(&out);
    assert_eq!(done["kind"], "existing", "{told}");
    assert!(
        told.contains("too large to read all of its functions"),
        "{told}"
    );
    assert!(!told.contains("don't match"), "{told}");
    let read = phases(&told);
    assert!(
        read.contains(&"count".to_owned())
            && !read.contains(&"index".to_owned())
            && !read.contains(&"list".to_owned()),
        "the code is not read: {told}"
    );
    assert_eq!(listing(&own), before, "nothing written into the folder");
}

/// A repository's own map that names the checkout it was drawn in.
fn own_map(repo: Option<&Path>, root: &str, code: &str) -> String {
    let mut map = json!({
        "schema": 2, "project": "Shop", "root": root,
        "stages": [{"id": "A", "name": "Orders", "main": true, "nodes": [
            {"id": "A1", "title": "Only here", "what": "Is in this clone only", "code": [code]},
        ]}],
    });
    if let Some(repo) = repo {
        map["repo"] = repo.display().to_string().into();
    }
    map.to_string()
}

#[test]
fn a_repositorys_own_map_is_read_in_the_folder_named_wherever_it_was_drawn() {
    let place = Place::new();
    let original = place.root.join("shop");
    write(&original, &SHOP);
    // A second clone, with a function the first doesn't have; its map names the first clone, or a clone that is gone.
    let only_here = "def only_here():\n    return 1\n";
    let orders = format!("{}\n{only_here}", SHOP[1].1);
    for (name, named) in [
        ("clone", original.clone()),
        ("moved", place.root.join("no-such-place/shop")),
    ] {
        let clone = place.root.join(name);
        write(&clone, &SHOP);
        write(
            &clone,
            &[
                ("orders.py", &orders),
                (
                    "docs/arch-map.json",
                    &own_map(Some(&named), ".", "orders.py:only_here"),
                ),
            ],
        );
        let before = listing(&clone);
        let out = place.map(&clone, &[]);
        let done = said(&out);
        let told = stderr(&out);
        assert_eq!(done["kind"], "existing", "{told}");
        assert_eq!(done["steps"], 1);
        assert!(!told.contains("don't match"), "this clone's code: {told}");
        assert!(!told.contains("os error"), "{told}");
        assert_eq!(listing(&clone), before, "nothing written into the folder");
    }

    // A map whose code folder isn't in the folder mapped is shown as it is, and said so.
    let elsewhere = place.root.join("elsewhere");
    write(&elsewhere, &SHOP);
    write(
        &elsewhere,
        &[(
            "docs/arch-map.json",
            &own_map(None, "src", "orders.py:create"),
        )],
    );
    let out = place.map(&elsewhere, &[]);
    let done = said(&out);
    let told = stderr(&out);
    assert_eq!(done["kind"], "existing", "{told}");
    assert!(
        told.contains("The map says its code is in src, which isn't in"),
        "{told}"
    );
    assert!(!told.contains("os error"), "{told}");

    // --out never names a folder in the repository.
    let before = listing(&original);
    let into = original.join("maps");
    let out = place.map(&original, &["--out", into.to_str().unwrap()]);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(
        stderr(&out).contains("is inside this repository"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        listing(&original),
        before,
        "nothing written into the folder"
    );
}

#[test]
fn a_package_folders_map_and_another_clones_map_read_the_folder_named_once() {
    if common::reader().is_none() {
        return;
    }
    let place = Place::new();
    let code = |extra: &str| {
        [
            ("types.h", "typedef int count_t;\n".to_owned()),
            (
                "entry.c",
                "#include \"types.h\"\ncount_t next(count_t value);\nint main(void) { return next(1) == 2 ? 0 : 1; }\n"
                    .to_owned(),
            ),
            (
                "util.c",
                format!("#include \"types.h\"\ncount_t next(count_t value) {{ return value + 1; }}\n{extra}"),
            ),
        ]
    };
    let map = |repo: Option<&Path>| {
        let mut map = json!({
            "schema": 2, "project": "Fixture", "root": ".",
            "stages": [{"id": "A", "name": "Start", "main": true, "nodes": [
                {"id": "A1", "title": "Next", "what": "Adds one", "code": ["util.c"],
                    "anchors": [{"id": "a1", "kind": "file", "file": "util.c"}]},
            ]}],
        });
        if let Some(repo) = repo {
            map["repo"] = repo.display().to_string().into();
        }
        map.to_string()
    };
    let put = |folder: &Path, files: &[(&str, String)]| {
        let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
        write(folder, &files);
    };

    // A package in a checkout, with a map of its own that names its files from the package.
    let mono = place.root.join("mono");
    let pkg = mono.join("pkg");
    put(&pkg, &code(""));
    write(&pkg, &[("docs/arch-map.json", &map(None))]);
    write(&mono, &[("README.md", "# Mono\n")]);
    git(&mono, &["init", "-q"]);
    git(&mono, &["add", "-A"]);
    git(&mono, &["commit", "-qm", "mono"]);
    let status = || git(&mono, &["status", "--porcelain", "--ignored"]);
    let before = status();
    let out = place
        .coevon()
        .env("COEVON_TIMINGS", "1")
        .arg("map")
        .arg(&pkg)
        .args(["--no-open", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    let told = stderr(&out);
    assert_eq!(done["kind"], "existing", "{told}");
    assert!(
        !told.contains("don't match"),
        "checked against the code read: {told}"
    );
    assert!(
        !told.contains("MISMATCH") && !told.contains("ENGINE_"),
        "{told}"
    );
    let page = fs::read_to_string(done["html"].as_str().unwrap()).unwrap();
    assert!(page.contains(r#""drill":{"#), "{told}");
    assert_eq!(status(), before, "nothing written into the repository");

    // A second clone whose map names the first: the page has the second clone's functions.
    let first = place.root.join("first");
    put(&first, &code(""));
    let second = place.root.join("second");
    put(&second, &code("int only_in_second(void) { return 2; }\n"));
    write(&second, &[("docs/arch-map.json", &map(Some(&first)))]);
    let out = place
        .coevon()
        .arg("map")
        .arg(&second)
        .args(["--no-open", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    let told = stderr(&out);
    assert_eq!(done["kind"], "existing", "{told}");
    assert!(!told.contains("don't match"), "{told}");
    let page = fs::read_to_string(done["html"].as_str().unwrap()).unwrap();
    assert!(
        page.contains("only_in_second"),
        "the second clone's code: {told}"
    );
}

/// On macOS and Linux the page is opened with `$BROWSER`; a stand-in says what it was asked to open.
#[cfg(unix)]
#[test]
fn the_page_is_opened_in_the_persons_browser() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new();
    let folder = place.root.join("shop");
    write(&folder, &SHOP);
    let asked = place.root.join("asked.txt");
    let browser = place.root.join("browser.sh");
    fs::write(
        &browser,
        format!("#!/bin/sh\nprintf '%s' \"$1\" > '{}'\n", asked.display()),
    )
    .unwrap();
    fs::set_permissions(&browser, fs::Permissions::from_mode(0o755)).unwrap();
    let out = place
        .coevon()
        .env("COEVON_CBM", place.root.join("no-such-reader"))
        .env("BROWSER", &browser)
        .env("DISPLAY", ":99")
        .env_remove("WSL_DISTRO_NAME")
        .args(["map", "shop", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    let url = fs::read_to_string(&asked).unwrap();
    let page = Path::new(done["html"].as_str().unwrap());
    assert_eq!(url, format!("file://{}", page.display()));
    assert!(!fs::read_to_string(page).unwrap().contains("http-equiv"));
}
