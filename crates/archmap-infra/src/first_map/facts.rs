//! Reading a first map's input from the repository: the code index for functions and calls, the scanner for entry points,
//! contexts, interfaces and hand-offs, the project's configuration for more interfaces, and the source files for tests
//! written inside them. Everything that touches the disk or another component is here; composing touches neither.
use super::{aside, input::Input, names::last_segment_dot, registrations};
use crate::{
    facts::{Function, Index},
    importer,
    scanner::{Attribution, CallbackForm, MapHit, Scan},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};

/// What the scanner found in a repository, as `Scan::for_map` gives it.
pub(super) type Scanned = Result<(Scan, Vec<MapHit>), String>;

/// Everything a first map is made of, read from a repository whose code the index has read.
#[cfg(test)]
pub(super) fn read(repo: &Path, project: &str, index: &Index) -> Result<Input, String> {
    read_scanned(repo, project, index, None)
}

/// `read`, with what the scanner found when it has already been run (alongside the reading of the code).
pub(super) fn read_scanned(
    repo: &Path,
    project: &str,
    index: &Index,
    scan: Option<Scanned>,
) -> Result<Input, String> {
    let mut input = Input {
        project: project.to_owned(),
        repo: index.snapshot().repo_path.clone(),
        definitions: index.definitions()?,
        calls: index.call_pairs()?,
        adapter_calls: index.adapter_calls()?.clone(),
        exports: index.exported_functions()?.clone(),
        hands_off: index.hands_off()?.to_vec(),
        ..Input::default()
    };
    // Graph keys stay stable. Scanner hits and map locations use source-relative paths.
    let root = &index.snapshot().root;
    if root != "." {
        for f in &mut input.definitions {
            f.file = crate::map_code::in_map(root, &f.file);
        }
        for edge in &mut input.hands_off {
            edge.file = crate::map_code::in_map(root, &edge.file);
        }
    }
    super::kernel_tree::subsystem(repo, &mut input);
    scanned_with(repo, &mut input, scan)?;
    input.tests = written_as_tests(repo, &input.definitions);
    let prefix = if root == "." {
        String::new()
    } else {
        format!("{root}/")
    };
    input.others = aside::submodules(
        index
            .files()
            .filter(|f| f.rsplit('/').next() == Some(".gitmodules"))
            .filter_map(|f| f.strip_prefix(&prefix))
            .filter_map(|f| Some((f, std::fs::read_to_string(repo.join(f)).ok()?))),
    );
    input.source_files = index
        .files()
        .chain(index.unreadable().iter().map(String::as_str))
        .filter_map(|f| f.strip_prefix(&prefix))
        .filter(|f| crate::facts::is_source_file(f) && aside::why(f, &input.others).is_none())
        .map(str::to_owned)
        .collect();
    Ok(input)
}

fn qualifier(name: &str) -> Option<&str> {
    name.rsplit_once('.').map(|(class, _)| class)
}

/// What the scanner and the configuration say about the repository, in the form `compose` takes.
#[cfg(test)]
pub(super) fn scanned(repo: &Path, input: &mut Input) -> Result<(), String> {
    scanned_with(repo, input, None)
}

fn scanned_with(repo: &Path, input: &mut Input, scan: Option<Scanned>) -> Result<(), String> {
    let (scan, hits) = scan.unwrap_or_else(|| Scan::for_map(repo))?;
    let slash = |s: &str| s.replace('\\', "/");
    let mut names: HashMap<&str, Vec<&Function>> = HashMap::new();
    let mut files: HashMap<&str, Vec<&Function>> = HashMap::new();
    let mut c_names: HashMap<&str, Vec<&Function>> = HashMap::new();
    for f in input
        .definitions
        .iter()
        .filter(|f| f.line > 0 && matches!(f.kind.as_str(), "function" | "method" | "constructor"))
    {
        names.entry(last_segment_dot(&f.name)).or_default().push(f);
        if f.kind == "function"
            && !f.name.contains('.')
            && !f.name.contains("::")
            && (f.file.ends_with(".c") || f.file.ends_with(".h"))
        {
            c_names.entry(&f.name).or_default().push(f);
        }
        files.entry(&f.file).or_default().push(f);
    }
    let resolve_c = |file: &str, symbol: &str| {
        let candidates = c_names.get(symbol)?;
        candidates
            .iter()
            .copied()
            .find(|f| f.file == file)
            .or_else(|| (candidates.len() == 1).then(|| candidates[0]))
    };
    let around = |file: &str, line: u64| {
        files
            .get(file)?
            .iter()
            .copied()
            .filter(|f| f.line <= line && line <= f.end_line.max(f.line))
            .min_by_key(|f| f.end_line.saturating_sub(f.line))
    };
    for hit in hits {
        let line = hit.line as u64;
        let (kind, f) = match hit.attribution {
            Attribution::Line => {
                input.contexts.push((hit.kind, hit.file, line));
                continue;
            }
            Attribution::Startup(entry) => {
                let Some(f) = resolve_c(&hit.file, &hit.symbol) else {
                    continue;
                };
                input.startup.entry(f.key.clone()).or_insert(entry);
                ("启动".to_owned(), f)
            }
            Attribution::Symbol {
                key,
                future,
                form,
                setup,
            } => {
                let Some(candidates) = key.as_deref().and_then(|key| names.get(key)) else {
                    continue;
                };
                let owner = around(&hit.file, line);
                let owner_class = owner.and_then(|f| qualifier(&f.name));
                let prefer_free = form == CallbackForm::Bare
                    && matches!(
                        hit.file.rsplit('.').next(),
                        Some("py" | "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "rs" | "go")
                    );
                let f = candidates
                    .iter()
                    .copied()
                    .filter(|f| f.file == hit.file)
                    .min_by_key(|f| {
                        let same_class = owner_class.is_some() && owner_class == qualifier(&f.name);
                        (
                            f.line != line,
                            if prefer_free {
                                qualifier(&f.name).is_some()
                            } else {
                                !same_class
                            },
                            form == CallbackForm::Member && qualifier(&f.name).is_none(),
                        )
                    })
                    .or_else(|| {
                        (candidates.len() == 1
                            && (!future || aside::set_aside(&hit.file) != Some("测试")))
                        .then(|| candidates[0])
                    });
                let Some(f) = f else { continue };
                if let Some(title) = setup {
                    let replace = input.armed.get(&f.key).is_none_or(|(_, file, at)| {
                        owner.is_none_or(|o| o.key != f.key)
                            && around(file, *at).is_some_and(|o| o.key == f.key)
                    });
                    if replace {
                        input.armed.insert(f.key.clone(), (title, hit.file, line));
                    }
                }
                (hit.kind, f)
            }
        };
        input.contexts.push((kind, f.file.clone(), f.line));
    }
    for (_, _, file) in &scan.sizes {
        if !matches!(file.rsplit('.').next(), Some("c" | "h")) {
            continue;
        }
        let src = std::fs::read(repo.join(file)).map_err(|e| format!("{file}: {e}"))?;
        let functions = files.get(file.as_str()).map_or(&[][..], Vec::as_slice);
        registrations::collect(&src, file, functions, |symbol, registration| {
            if let Some(f) = resolve_c(file, symbol) {
                input
                    .registrations
                    .entry(f.key.clone())
                    .or_default()
                    .push(registration);
            }
        })?;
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
