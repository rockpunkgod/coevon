//! What is not the program's own code, and so stays off a first map: tests, examples, other people's code, generated code,
//! documentation and build scripts, by where they are; and tests written inside source files, by how they are marked.
//! These are rules about names and text only; reading the files is `facts`' job.
use crate::facts::Function;
use std::collections::{BTreeMap, BTreeSet};

/// Why a file stays out of the stages, if it does: tests, examples, other people's code or generated code.
pub fn set_aside(file: &str) -> Option<&'static str> {
    let parts: Vec<&str> = file.split('/').collect();
    let (name, dirs) = parts.split_last()?;
    let stem = name.rsplit_once('.').map_or(*name, |(s, _)| s);
    let lower = stem.to_ascii_lowercase();
    let dir_is = |names: &[&str]| {
        dirs.iter()
            .any(|d| names.contains(&d.to_ascii_lowercase().as_str()))
    };
    if dir_is(&[
        "test",
        "tests",
        "__tests__",
        "spec",
        "specs",
        "testing",
        "testdata",
    ]) || lower.starts_with("test_")
        || ["_test", "_tests", ".test", ".spec", "_spec"]
            .iter()
            .any(|s| lower.ends_with(s))
        || stem.ends_with("Tests")
        || stem.ends_with("Test")
        || lower == "tests"
        || lower == "test"
        || lower == "conftest"
    {
        Some("测试")
    } else if dir_is(&[
        "example",
        "examples",
        "sample",
        "samples",
        "demo",
        "demos",
        "bench",
        "benches",
        "benchmark",
        "benchmarks",
    ]) {
        Some("示例")
    } else if dir_is(&[
        "vendor",
        "third_party",
        "thirdparty",
        "third-party",
        "node_modules",
        "external",
        "extern",
        "deps",
        "_vendor",
        "vendored",
        "_vendored",
        "3rdparty",
        "middlewares",
        "cmsis",
    ]) || dirs
        .iter()
        .any(|d| d.to_ascii_lowercase().ends_with("_hal_driver"))
    {
        Some("第三方")
    } else if dir_is(&["doc", "docs", "documentation", "javadoc", "apidoc"]) {
        Some("文档")
    } else if dir_is(&[
        "build",
        "dist",
        "target",
        "generated",
        "gen",
        "__pycache__",
        "obj",
    ]) || [".g", "_pb2", ".designer", ".generated"]
        .iter()
        .any(|s| lower.ends_with(s))
    {
        Some("生成的")
    } else if matches!(lower.as_str(), "build" | "setup" | "noxfile" | "fabfile")
        && matches!(name.rsplit_once('.').map(|(_, e)| e), Some("rs" | "py"))
        && !dir_is(&["src", "lib", "source"])
        || matches!(*name, "Makefile" | "makefile" | "GNUmakefile" | "Kbuild")
        || name.starts_with("Makefile.")
        || name.starts_with("Kconfig")
        || name.ends_with(".mk")
        || name.ends_with(".mak")
        || name.ends_with(".cmake")
        || name.eq_ignore_ascii_case("CMakeLists.txt")
    {
        // How the code is built and packaged, not what the program does.
        Some("构建脚本")
    } else {
        None
    }
}

/// Why a file stays out, by its name or by being in a folder of other people's code the repository names (`others`,
/// each ending in `/`: the paths of its git submodules).
pub(super) fn why(file: &str, others: &[String]) -> Option<&'static str> {
    set_aside(file).or_else(|| {
        others
            .iter()
            .any(|o| file.starts_with(o.as_str()))
            .then_some("第三方")
    })
}

/// The folders a repository's `.gitmodules` files name as submodules, each ending in `/`, from the files' text by
/// where each file is.
pub(super) fn submodules<'a>(files: impl IntoIterator<Item = (&'a str, String)>) -> Vec<String> {
    let mut out = Vec::new();
    for (file, text) in files {
        let folder = file.rsplit_once('/').map_or("", |(d, _)| d);
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let path = value.trim().trim_matches('/');
            if key.trim() == "path" && !path.is_empty() && !path.contains("..") {
                out.push(if folder.is_empty() {
                    format!("{path}/")
                } else {
                    format!("{folder}/{path}/")
                });
            }
        }
    }
    out
}

/// The files set aside, by why; the map's note counts them.
pub(super) fn tally<'a>(
    definitions: &'a [Function],
    others: &[String],
) -> BTreeMap<&'static str, BTreeSet<&'a str>> {
    let mut aside: BTreeMap<&'static str, BTreeSet<&str>> = BTreeMap::new();
    for f in definitions {
        if let Some(why) = why(&f.file, others) {
            aside.entry(why).or_default().insert(&f.file);
        }
    }
    aside
}

/// A function named like a test (`tests.…`, `test_…`) wherever it is.
pub(super) fn is_test_function(f: &Function) -> bool {
    f.name
        .split('.')
        .any(|p| p == "tests" || p == "test" || p.starts_with("test_"))
}

/// Name rules shared by the first map and the desktop drill.
pub fn named_test(f: &Function) -> bool {
    is_test_function(f) || set_aside(&f.file) == Some("测试")
}

/// Inline Rust test modules in a source file. Reuse their spans for all
/// functions in the layer instead of scanning the file per function.
#[derive(Default)]
pub struct TestLocations(Vec<(usize, usize)>);

impl TestLocations {
    pub fn new(file: &str, text: &str) -> Self {
        if !file.ends_with(".rs") || !text.contains("cfg") || !text.contains("test") {
            return Self::default();
        }
        let mut parser = tree_sitter::Parser::new();
        if parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .is_err()
        {
            return Self::default();
        }
        let Some(tree) = parser.parse(text, None) else {
            return Self::default();
        };
        let mut spans = Vec::new();
        let mut stack = vec![tree.root_node()];
        while let Some(scope) = stack.pop() {
            let mut test = false;
            for item in scope.named_children(&mut scope.walk()) {
                if item.is_extra() {
                    continue;
                }
                if item.kind() == "attribute_item" {
                    let attr: String = text[item.byte_range()].split_whitespace().collect();
                    test |= attr == "#[cfg(test)]";
                    continue;
                }
                if item.kind() == "mod_item" && !item.has_error() {
                    if let Some(body) = item.child_by_field_name("body") {
                        if test {
                            spans
                                .push((body.start_position().row + 1, body.end_position().row + 1));
                        } else {
                            stack.push(body);
                        }
                    }
                }
                test = false;
            }
        }
        Self(spans)
    }

    pub fn contains(&self, lines: &[impl AsRef<str>], line: u64) -> bool {
        let at = line as usize;
        self.0.iter().any(|&(from, to)| from <= at && at <= to) || test_marked(lines, at)
    }
}

/// Resolve test markers once per file, including helpers inside test-only modules.
pub(super) fn tests_in(file: &str, text: &str, definitions: &[&Function]) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let tests = TestLocations::new(file, text);
    definitions
        .iter()
        .filter(|f| tests.contains(&lines, f.line))
        .map(|f| f.key.clone())
        .collect()
}

/// Whether a definition is marked as a test: on its own first line, or on the lines right above it, going up only through
/// attributes, comments and blank lines (`#[test]`, `[Fact]`, `@Test`, `@pytest.mark…`).
fn test_marked(lines: &[impl AsRef<str>], at: usize) -> bool {
    const MARKS: &[&str] = &[
        "#[test",
        "#[cfg(test)",
        "#[tokio::test",
        "#[rstest",
        "#[test_case",
        "#[wasm_bindgen_test",
        "#[bench",
        "[Fact",
        "[Theory",
        "[Test",
        "[TestCase",
        "[TestMethod",
        "@Test",
        "@pytest",
    ];
    let marked = |l: &str| {
        MARKS.iter().any(|m| {
            l.trim_start()
                .strip_prefix(m)
                .is_some_and(|tail| !tail.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
        })
    };
    if at == 0 || at > lines.len() {
        return false;
    }
    if marked(lines[at - 1].as_ref()) {
        return true;
    }
    for k in (0..at - 1).rev() {
        let t = lines[k].as_ref().trim();
        // An attribute on the same line as the previous declaration is spent.
        if (t.starts_with("#[") || t.starts_with('['))
            && t.rsplit_once(']').is_some_and(|(_, tail)| {
                !tail.trim().is_empty() && !tail.trim_start().starts_with("//")
            })
        {
            return false;
        }
        if marked(t) {
            return true;
        }
        let attribute_or_comment = t.is_empty()
            || t.starts_with("#[")
            || t.starts_with("//")
            || t.starts_with("/*")
            || t.starts_with('*')
            || t.starts_with('#') && !t.starts_with("#!")
            || (t.starts_with('[') && t.ends_with(']'))
            || t.starts_with('@');
        if !attribute_or_comment {
            return false;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_examples_and_generated_code_stay_out() {
        assert_eq!(set_aside("tests/test_orders.py"), Some("测试"));
        assert_eq!(set_aside("src/orders_test.go"), Some("测试"));
        assert_eq!(set_aside("win/Tests/MapTests.cs"), Some("测试"));
        assert_eq!(set_aside("examples/demo.py"), Some("示例"));
        assert_eq!(set_aside("vendor/lib/x.c"), Some("第三方"));
        assert_eq!(set_aside("proto/orders_pb2.py"), Some("生成的"));
        assert_eq!(set_aside("src/bin/main.rs"), None);
        assert_eq!(set_aside("pip/_vendor/rich/console.py"), Some("第三方"));
        assert_eq!(set_aside("crates/ring/build.rs"), Some("构建脚本"));
        assert_eq!(set_aside("cmake/GNUInstallDirs.cmake"), Some("构建脚本"));
        assert_eq!(set_aside("src/builder.rs"), None);
        assert_eq!(set_aside("src/build.rs"), None);
        assert_eq!(set_aside("doc/html/dynsections.js"), Some("文档"));
        assert_eq!(set_aside("src/orders.py"), None);
        // A microcontroller project's vendor folders (STM32CubeMX).
        assert_eq!(
            set_aside("Drivers/STM32F4xx_HAL_Driver/Src/stm32f4xx_hal_can.c"),
            Some("第三方")
        );
        assert_eq!(
            set_aside("Drivers/CMSIS/Include/core_cm4.h"),
            Some("第三方")
        );
        assert_eq!(
            set_aside("Middlewares/ST/STM32_USB_Device_Library/Core/Src/usbd_core.c"),
            Some("第三方")
        );
        for file in [
            "net/ipv4/Makefile",
            "Kconfig",
            "Kconfig.debug",
            "Makefile.am",
            "Makefile.in",
            "Kbuild",
            "makefile",
            "GNUmakefile",
            "rules.mk",
            "project.mak",
        ] {
            assert_eq!(set_aside(file), Some("构建脚本"), "{file}");
        }
        assert_eq!(set_aside("Core/Src/main.c"), None);
        assert_eq!(set_aside("User/driver/chassis_link.cpp"), None);
    }

    #[test]
    fn a_repository_s_submodules_are_other_people_s_code() {
        let others = submodules([
            (
                "chassis/xr-example/.gitmodules",
                "[submodule \"lib/libxr\"]\n\tpath = lib/libxr\n\turl = https://example.org/libxr.git\n".to_owned(),
            ),
            (".gitmodules", "[submodule \"x\"]\npath = third/x/\npath = ../escape\n".to_owned()),
        ]);
        assert_eq!(others, ["chassis/xr-example/lib/libxr/", "third/x/"]);
        assert_eq!(
            why(
                "chassis/xr-example/lib/libxr/src/core/rw/read_port.cpp",
                &others
            ),
            Some("第三方")
        );
        assert_eq!(why("chassis/xr-example/src/main.cpp", &others), None);
        assert_eq!(why("chassis/xr-example/lib/libxrs/a.c", &others), None);
    }

    #[test]
    fn a_test_module_is_bounded_by_its_braces_and_a_declared_one_is_elsewhere() {
        let text = "#[cfg(test)]\nmod tests;\n\npub fn real() {}\n\n#[test]\nfn t() {}\npub fn after() {}\n\n#[cfg(test)]\nmod inner {\n    fn helper() {}\n}\n\npub fn last() {}\n";
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(TestLocations::new("src/lib.rs", text).0, [(11, 13)]);
        assert!(!test_marked(&lines, 200), "stale definition line");
        // Line numbers of each function, 1-based.
        assert!(!test_marked(&lines, 4), "real");
        assert!(test_marked(&lines, 7), "t");
        assert!(
            !test_marked(&lines, 8),
            "after, right below a one-line test"
        );
        assert!(!test_marked(&lines, 15), "last");
    }

    #[test]
    fn inline_test_markers_cannot_consume_neighbouring_production_functions() {
        let text = r#"#[cfg(test)]
mod helpers;
mod production {
    fn real() {}
}
#[cfg(test)] mod specs {
    fn first() { let _ = "}"; }
    fn second() {}
}
#[test] fn one() {}
fn after() {}
#[test_support]
fn not_a_test() {}"#;
        let tests = TestLocations::new("src/lib.rs", text);
        let lines = text.lines().collect::<Vec<_>>();
        for line in [7, 8, 10] {
            assert!(tests.contains(&lines, line), "{line}");
        }
        for line in [0, 4, 11, 13, 1000] {
            assert!(!tests.contains(&lines, line), "{line}");
        }
        assert!(!test_marked(
            &["[Fact] void Example() {}", "void Real() {}"],
            2
        ));
    }
}
