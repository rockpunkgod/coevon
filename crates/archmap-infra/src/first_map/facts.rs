//! Reading a first map's input from the repository: the code index for functions and calls, the scanner for entry points,
//! contexts, interfaces and hand-offs, the project's configuration for more interfaces, and the source files for tests
//! written inside them. Everything that touches the disk or another component is here; composing touches neither.
use super::{aside, input::Input};
use crate::{
    facts::{Function, Index},
    importer,
    scanner::Scan,
};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

/// Everything a first map is made of, read from a repository whose code the index has read.
pub(super) fn read(repo: &Path, project: &str, index: &Index) -> Result<Input, String> {
    let mut input = Input {
        project: project.to_owned(),
        repo: repo.to_string_lossy().into_owned(),
        definitions: index.definitions()?,
        calls: index.call_pairs()?,
        ..Input::default()
    };
    scanned(repo, &mut input)?;
    input.tests = written_as_tests(repo, &input.definitions);
    input.others = aside::submodules(
        index
            .files()
            .filter(|f| f.rsplit('/').next() == Some(".gitmodules"))
            .filter_map(|f| Some((f, std::fs::read_to_string(repo.join(f)).ok()?))),
    );
    Ok(input)
}

/// What the scanner and the configuration say about the repository, in the form `compose` takes.
pub(super) fn scanned(repo: &Path, input: &mut Input) -> Result<(), String> {
    let scan = Scan::run(repo, false)?;
    let slash = |s: &str| s.replace('\\', "/");
    for (kind, hits) in &scan.groups {
        for (file, line, _, _) in hits {
            input
                .contexts
                .push((kind.clone(), slash(file), *line as u64));
        }
    }
    for ((kind, name), uses) in &scan.interfaces {
        input.interfaces.push((
            kind.clone(),
            name.clone(),
            uses.iter()
                .map(|(_, file, line)| (slash(file), *line as u64))
                .collect(),
        ));
    }
    for (name, uses) in &scan.handoffs {
        input.handoffs.push((
            name.clone(),
            uses.iter()
                .map(|(verb, _, file, line, _)| (verb.clone(), slash(file), *line as u64))
                .collect(),
        ));
    }
    input.imported = importer::draft_modules(repo)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    Ok(())
}

/// Definitions that are tests by how they are written, reading each source file once (see `aside::tests_in`).
pub(super) fn written_as_tests(repo: &Path, definitions: &[Function]) -> HashSet<String> {
    let mut by_file: BTreeMap<&str, Vec<&Function>> = BTreeMap::new();
    for f in definitions {
        if matches!(
            f.file.rsplit('.').next(),
            Some("rs" | "cs" | "java" | "kt" | "py")
        ) {
            by_file.entry(f.file.as_str()).or_default().push(f);
        }
    }
    let mut out = HashSet::new();
    for (file, list) in by_file {
        let Ok(text) = std::fs::read_to_string(repo.join(file)) else {
            continue;
        };
        out.extend(aside::tests_in(file, &text, &list));
    }
    out
}
