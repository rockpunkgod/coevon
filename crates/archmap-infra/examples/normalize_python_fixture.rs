//! Development oracle driver. Accepts source file paths and emits one JSON row per file.
fn main() {
    for path in std::env::args_os().skip(1) {
        let source = std::fs::read(path).expect("fixture must be readable");
        let (definitions, complete) =
            archmap_infra::facts::python::definitions(&source).expect("normalize");
        println!(
            "{}",
            serde_json::json!({"complete":complete,"definitions":definitions})
        );
    }
}
