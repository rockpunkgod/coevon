use super::super::{isolated, source, Tool};
use super::{
    harness::{Invocation, Unit},
    iio, Case, Language, Profile, Signature, Target,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(in crate::guide::signals::boundary) struct Compilers {
    pub clang: Option<PathBuf>,
    pub rustc: Option<PathBuf>,
    /// The macOS SDK, where the system headers are.
    sdk: Option<String>,
}

/// `/usr/bin/clang` on a Mac only looks up the real compiler and its SDK, and that lookup does not work in the sandbox.
/// It is done here instead. Without the developer tools that program would ask to install them, so it is not used.
fn apple(clang: Option<PathBuf>) -> (Option<PathBuf>, Option<String>) {
    let ask = |program: &str, arg: &[&str]| {
        let out = Command::new(program)
            .args(arg)
            .stdin(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())?;
        let line = String::from_utf8(out.stdout).ok()?.trim().to_owned();
        (!line.is_empty()).then_some(line)
    };
    let tools = ask("/usr/bin/xcode-select", &["-p"]).is_some();
    let sdk = tools
        .then(|| ask("/usr/bin/xcrun", &["--sdk", "macosx", "--show-sdk-path"]))
        .flatten();
    let clang = clang.and_then(|path| {
        if !path.starts_with("/usr/bin") {
            return Some(path);
        }
        let name = path.file_name()?.to_str()?;
        tools
            .then(|| ask("/usr/bin/xcrun", &["--find", name]))
            .flatten()
            .map(PathBuf::from)
    });
    (clang, sdk)
}

impl Compilers {
    pub(in crate::guide::signals::boundary) fn new(
        repo: &Path,
        clang: Option<&Path>,
        rustc: Option<&Path>,
    ) -> Self {
        let clang = Tool::Clang.find(repo, clang);
        let (clang, sdk) = if cfg!(target_os = "macos") {
            apple(clang)
        } else {
            (clang, None)
        };
        Self {
            clang,
            rustc: Tool::Rustc.find(repo, rustc),
            sdk,
        }
    }
}

const SIGN_CHANGE: &str = "-fsanitize=implicit-integer-sign-change";

fn flags(lang: Language) -> Vec<String> {
    let mut args =
        match lang {
            Language::Rust => vec![
                "--edition=2021",
                "--crate-name",
                "coevon_boundary",
                "-C",
                "overflow-checks=yes",
                "-C",
                "panic=unwind",
                "--color=never",
            ],
            Language::C | Language::Cpp => {
                vec![
            "-x", if lang == Language::C { "c" } else { "c++" },
            if lang == Language::C { "-std=gnu17" } else { "-std=c++17" },
            "-O0",
            "-fno-color-diagnostics",
            concat!(
                "-fsanitize=integer-divide-by-zero,signed-integer-overflow,",
                "unsigned-integer-overflow,shift,null,implicit-integer-truncation",
            ),
            "-fno-sanitize-recover=integer-divide-by-zero,signed-integer-overflow,shift,null",
            "-fno-sanitize-link-runtime",
        ]
            }
        };
    // Windows has no linker of its own. macOS and Linux use the one that belongs to the compiler.
    if cfg!(windows) {
        args.extend(match lang {
            Language::Rust => &["-C", "linker=rust-lld"][..],
            Language::C | Language::Cpp => &["-fuse-ld=lld"],
        });
    }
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

fn run(
    root: &Path,
    unit: &Unit,
    compiler: &Path,
    sdk: Option<&str>,
    results: &mut [Value],
) -> Result<(), String> {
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
    if let Some(sdk) = sdk.filter(|_| unit.language != Language::Rust) {
        args.extend(["-isysroot".into(), sdk.into()]);
    }
    // `clang` compiles C++ but, unlike `clang++`, does not link the library that exceptions need.
    if unit.language == Language::Cpp && !cfg!(windows) {
        let library = if cfg!(target_os = "macos") {
            "-lc++"
        } else {
            "-lstdc++"
        };
        args.push(library.into());
    }
    let mut signs_at_compile = false;
    let (success, diagnostics) = if unit.language == Language::Rust {
        isolated::execute(root, compiler, &args)?
    } else {
        let mut checked = args.clone();
        checked.push(SIGN_CHANGE.into());
        let first = isolated::execute(root, compiler, &checked)?;
        if !first.0 && first.1.contains("unsupported option") && first.1.contains(SIGN_CHANGE) {
            args.push("-DCOEVON_STATIC_SIGNS".into());
            signs_at_compile = true;
            isolated::execute(root, compiler, &args)?
        } else {
            first
        }
    };
    let blocked = |results: &mut [Value], code: &str| {
        for call in &unit.calls {
            results[call.id] = json!({"error":code});
        }
    };
    if !success || !exe.is_file() || dunce::canonicalize(&exe).ok().as_ref() != Some(&exe) {
        let link = diagnostics.contains("lld-link: error:")
            || diagnostics.contains("linking with")
            || diagnostics.contains("linker command failed");
        #[cfg(test)]
        eprintln!("{}: {diagnostics}", compiler.display());
        blocked(results, if link { "link" } else { "compile" });
        return Ok(());
    }
    let (success, log) = isolated::execute(root, &exe, &[])?;
    if success {
        collect(unit, marker, &log, results);
        // The compiler cannot say which call it concerns, so none of them counts as free of it.
        if signs_at_compile && diagnostics.contains("[-Wsign-conversion]") {
            for call in &unit.calls {
                if results[call.id].get("value").is_some() {
                    results[call.id]["warning"] = json!("conversion");
                }
            }
        }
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
            if let Err(e) = run(root, &unit, compiler, compilers.sdk.as_deref(), results) {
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
