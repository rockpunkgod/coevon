use super::super::{isolated, source};
use super::{
    harness::{Invocation, Unit},
    iio, Case, Language, Profile, Signature, Target,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};

pub(in crate::guide::signals::boundary) struct Compilers {
    pub clang: Option<PathBuf>,
    pub rustc: Option<PathBuf>,
}

fn tool(repo: &Path, supplied: Option<&Path>, rust: bool) -> Option<PathBuf> {
    let names: &[&str] = if rust {
        &["rustc.exe"]
    } else {
        &["clang.exe", "clang++.exe"]
    };
    let check = |p: &Path| {
        if !p.is_absolute() || !p.is_file() {
            return None;
        }
        let path = dunce::canonicalize(p).ok()?;
        let file = path.file_name()?.to_str()?;
        (!path.starts_with(repo) && names.iter().any(|n| file.eq_ignore_ascii_case(n)))
            .then_some(path)
    };
    if let Some(path) = supplied {
        return check(path);
    }
    if let Some(path) = env::var_os(if rust { "COEVON_RUSTC" } else { "COEVON_CLANG" }) {
        return check(Path::new(&path));
    }
    let mut dirs = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    if rust {
        if let Some(home) = env::var_os("CARGO_HOME") {
            dirs.push(PathBuf::from(home).join("bin"));
        }
        if let Some(home) = env::var_os("USERPROFILE") {
            dirs.push(PathBuf::from(home).join(".cargo/bin"));
        }
    } else if let Some(home) = env::var_os("ProgramFiles") {
        dirs.push(PathBuf::from(home).join("LLVM/bin"));
    }
    dirs.iter()
        .find_map(|dir| names.iter().find_map(|n| check(&dir.join(n))))
}

impl Compilers {
    pub(in crate::guide::signals::boundary) fn new(
        repo: &Path,
        clang: Option<&Path>,
        rustc: Option<&Path>,
    ) -> Self {
        Self {
            clang: tool(repo, clang, false),
            rustc: tool(repo, rustc, true),
        }
    }
}

fn flags(lang: Language) -> Vec<String> {
    let args =
        match lang {
            Language::Rust => vec![
                "--edition=2021",
                "--crate-name",
                "coevon_boundary",
                "-C",
                "overflow-checks=yes",
                "-C",
                "panic=unwind",
                "-C",
                "linker=rust-lld",
                "--color=never",
            ],
            Language::C | Language::Cpp => {
                vec![
            "-x", if lang == Language::C { "c" } else { "c++" },
            if lang == Language::C { "-std=gnu17" } else { "-std=c++17" },
            "-fuse-ld=lld",
            "-O0",
            "-fno-color-diagnostics",
            concat!(
                "-fsanitize=integer-divide-by-zero,signed-integer-overflow,",
                "unsigned-integer-overflow,shift,null,implicit-integer-sign-change,",
                "implicit-integer-truncation",
            ),
            "-fno-sanitize-recover=integer-divide-by-zero,signed-integer-overflow,shift,null",
            "-fno-sanitize-link-runtime",
        ]
            }
        };
    args.into_iter().map(str::to_owned).collect()
}

fn outcome(record: &str, call: &Invocation) -> Option<Value> {
    let fields = record.split_ascii_whitespace().collect::<Vec<_>>();
    let mut value = match &fields[..] {
        ["D"] => json!({"exception":"DivisionByZero"}),
        ["O"] => json!({"exception":"IntegerOverflow"}),
        ["S"] => json!({"exception":"InvalidShift"}),
        ["Z"] => json!({"exception":"NullDereference"}),
        ["P"] => json!({"exception":if call.def.language==Language::Rust{"Panic"}else{"Throw"}}),
        ["E"] if call.def.fallible => json!({"kind":"Err"}),
        ["N"] if call.def.result.nullable => json!({"value":null}),
        ["V" | "W", raw] if call.def.profile == Profile::Integer => {
            let num = raw.parse::<i128>().ok()?;
            let (min, max) = call.def.result.bounds();
            if !(min..=max).contains(&num) {
                return None;
            }
            json!({"value":super::number(num)})
        }
        ["I" | "J", tag, a, b] if call.def.profile != Profile::Integer => {
            let int = |s: &str| s.parse::<i32>().ok().map(i64::from);
            iio::scale_outcome(int(tag)?, int(a)?, int(b)?)
        }
        _ => return None,
    };
    if matches!(fields[0], "W" | "J") {
        value["warning"] = json!("conversion");
    }
    Some(value)
}

fn collect(unit: &Unit, marker: &str, log: &str, results: &mut [Value]) {
    let calls = unit
        .calls
        .iter()
        .map(|c| (c.id, c))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    for line in log
        .lines()
        .filter_map(|s| s.strip_prefix(marker))
        .filter(|s| s.len() <= 128)
    {
        let Some((id, data)) = line.strip_prefix(' ').and_then(|s| s.split_once(' ')) else {
            continue;
        };
        let Some(call) = id.parse::<usize>().ok().and_then(|n| calls.get(&n)) else {
            continue;
        };
        results[call.id] = seen
            .insert(call.id)
            .then(|| outcome(data, call))
            .flatten()
            .unwrap_or_else(|| json!({"error":"output"}));
    }
    for c in &unit.calls {
        if !seen.contains(&c.id) {
            results[c.id] = json!({"error":"output"});
        }
    }
}

fn run(root: &Path, unit: &Unit, compiler: &Path, results: &mut [Value]) -> Result<(), String> {
    let scratch = tempfile::Builder::new()
        .prefix("coevon_native_")
        .tempdir_in(root)
        .map_err(|e| e.to_string())?;
    let dir = scratch.path();
    let marker = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Bad compiler scratch directory")?;
    let file = match unit.language {
        Language::Rust => "suite.rs",
        Language::C => "suite.c",
        Language::Cpp => "suite.cpp",
    };
    let src = source(root, unit.file).ok_or("Cannot load native definition")?;
    let (suite, _module) = unit.render(root, &src, marker)?;
    fs::write(dir.join(file), suite).map_err(|e| e.to_string())?;
    let exe = dir.join("suite.exe");
    let mut args = flags(unit.language);
    args.extend([
        format!("{marker}/{file}"),
        "-o".into(),
        format!("{marker}/suite.exe"),
    ]);
    let (success, diagnostics) = isolated::execute(root, compiler, &args)?;
    let blocked = |results: &mut [Value], code: &str| {
        for call in &unit.calls {
            results[call.id] = json!({"error":code});
        }
    };
    if !success || !exe.is_file() || dunce::canonicalize(&exe).ok().as_ref() != Some(&exe) {
        let link = diagnostics.contains("lld-link: error:")
            || diagnostics.contains("linking with")
            || diagnostics.contains("linker command failed");
        blocked(results, if link { "link" } else { "compile" });
        return Ok(());
    }
    let (success, log) = isolated::execute(root, &exe, &[])?;
    if success {
        collect(unit, marker, &log, results);
    } else {
        blocked(results, "process");
    }
    Ok(())
}

pub(in crate::guide::signals::boundary) fn execute(
    root: &Path,
    targets: &[Target],
    signatures: &[Option<Signature>],
    cases: &[Case],
    compilers: &Compilers,
    results: &mut [Value],
) -> Result<(), String> {
    let mut groups = BTreeMap::new();
    for (i, (t, sig)) in targets.iter().zip(signatures).enumerate() {
        let Some(sig) = sig else {
            continue;
        };
        let Some(def) = &sig.native else {
            continue;
        };
        let driver = def.profile != Profile::Integer;
        let unit = groups
            .entry((&t.file, def.language, driver))
            .or_insert_with(|| Unit {
                language: def.language,
                file: &t.file,
                driver,
                definitions: vec![],
                calls: vec![],
            });
        unit.definitions.push(sig);
        for (id, case) in cases.iter().enumerate().filter(|(_, c)| c.target == i) {
            unit.calls.push(Invocation {
                id,
                target: t,
                case,
                def,
            });
        }
    }
    for unit in groups.into_values() {
        let rust = unit.language == Language::Rust;
        let compiler = if rust {
            &compilers.rustc
        } else {
            &compilers.clang
        };
        if let Some(compiler) = compiler {
            if let Err(e) = run(root, &unit, compiler, results) {
                if e != "Required test timed out" {
                    return Err(e);
                }
                for call in unit.calls {
                    results[call.id] = json!({"error":"timeout"});
                }
            }
        } else {
            for call in unit.calls {
                results[call.id] = json!({"error":if rust{"rustc"}else{"clang"}});
            }
        }
    }
    Ok(())
}
