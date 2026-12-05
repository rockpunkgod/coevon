//! Exercise the same compiler check as the CLI in a disposable SDK workspace.
use std::{env, path::Path};
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [repo, db, driver, engine, file, line, col] = args.as_slice() else {
        panic!("repo db driver clangd file line col");
    };
    let v = archmap_infra::clangd::check(
        Path::new(repo),
        Path::new(db),
        Path::new(driver),
        Path::new(engine),
        Path::new(file),
        Some((line.parse().unwrap(), col.parse().unwrap())),
    );
    println!("{v}");
    if v["status"] != "ok" {
        std::process::exit(1);
    }
}
