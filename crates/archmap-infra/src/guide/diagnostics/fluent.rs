//! Check Fluent resources on disk, before runtime fallback can hide a broken
//! translation. Keep only identifiers, variable names and source locations.
use super::{web, Check, Owners, Report, Site};
use crate::guide::sources::Sources;
use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

type Vars = BTreeSet<String>;

fn inline(value: &InlineExpression<&str>, vars: &mut Vars) {
    match value {
        InlineExpression::VariableReference { id } => {
            vars.insert(id.name.to_owned());
        }
        InlineExpression::Placeable { expression } => collect(expression, vars),
        InlineExpression::FunctionReference { arguments, .. }
        | InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => {
            for arg in arguments
                .positional
                .iter()
                .chain(arguments.named.iter().map(|arg| &arg.value))
            {
                inline(arg, vars);
            }
        }
        _ => {}
    }
}

fn variables(pattern: &Pattern<&str>, vars: &mut Vars) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            collect(expression, vars);
        }
    }
}

fn collect(expression: &Expression<&str>, vars: &mut Vars) {
    match expression {
        Expression::Inline(value) => inline(value, vars),
        Expression::Select { selector, variants } => {
            inline(selector, vars);
            for variant in variants {
                variables(&variant.value, vars);
            }
        }
    }
}

#[derive(Default)]
struct Catalog {
    errors: Vec<Check>,
    messages: BTreeMap<String, (usize, Vars)>,
}

fn parse(file: &str, src: &str, _: &str) -> Option<Catalog> {
    let mut catalog = Catalog::default();
    let newlines: Vec<_> = src.match_indices('\n').map(|(pos, _)| pos).collect();
    let line = |offset| newlines.partition_point(|&n| n < offset) + 1;
    let resource = match fluent_syntax::parser::parse_runtime(src) {
        Ok(resource) => resource,
        Err((resource, errors)) => {
            let mut seen = BTreeSet::new();
            for err in errors {
                let at = line(err.slice.map_or(err.pos.start, |range| range.start));
                if seen.insert(at) {
                    catalog.errors.push(Check {
                        code: "invalidTranslation",
                        at: Site::at(file, at),
                        ..Default::default()
                    });
                }
            }
            resource
        }
    };
    for entry in resource.body {
        let Entry::Message(message) = entry else {
            continue;
        };
        let name = message.id.name;
        // The parser borrows each identifier directly from src.
        let at = line(name.as_ptr() as usize - src.as_ptr() as usize);
        if let Some((first, _)) = catalog.messages.get(name) {
            catalog.errors.push(Check {
                code: "duplicateTranslation",
                subject: name.into(),
                at: Site::at(file, at),
                receiver: Some(Site::at(file, *first)),
                ..Default::default()
            });
            continue;
        }
        let mut vars = Vars::new();
        for value in message
            .value
            .iter()
            .chain(message.attributes.iter().map(|attr| &attr.value))
        {
            variables(value, &mut vars);
        }
        catalog.messages.insert(name.into(), (at, vars));
    }
    Some(catalog)
}

// Compare sibling en.ftl / fr.ftl, or en/app.ftl / fr/app.ftl. No
// language is authoritative. Differences require review, not automatic edits.
fn family(file: &str) -> Option<(&str, &str)> {
    let locale = |name: &str| {
        matches!(name.split('-').next().map(str::len), Some(2 | 3))
            && name.parse::<unic_langid::LanguageIdentifier>().is_ok()
    };
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    let (root, parent) = dir.rsplit_once('/').unwrap_or(("", dir));
    let stem = name.strip_suffix(".ftl")?;
    // Common directories like src and app also parse as three-letter
    // language ids. Prefer the more specific en.ftl / zh-CN.ftl there.
    if parent.len() == 3 && stem.len() != 3 && locale(stem) {
        return Some((dir, ""));
    }
    if locale(parent) {
        return Some((root, name));
    }
    locale(stem).then_some((dir, ""))
}

pub(in crate::guide) fn translations(
    source: &Path,
    owners: &Owners,
    extra: &Sources,
    report: &mut Report,
) {
    let files: Vec<_> = owners
        .keys()
        .filter(|f| f.ends_with(".ftl"))
        .chain(&extra.translations)
        .map(|f| (f.as_str(), "ftl"))
        .collect();
    let parsed = web::parse_files(source, &files, 16 * 1024 * 1024, parse);
    report.translation_files = parsed.len();
    report.truncated |= extra.translations_limited || parsed.len() != files.len();
    for (file, _) in files {
        if !parsed.contains_key(file) {
            report.gap("skippedFile", String::new(), Site::at(file, 0), vec![]);
        }
    }
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (file, catalog) in &parsed {
        report.translation_messages += catalog.messages.len();
        // Broken syntax can remove whole sections. Avoid secondary reports
        // about every missing key until that resource parses cleanly.
        if catalog.errors.is_empty() {
            if let Some(group) = family(file) {
                groups.entry(group).or_default().push((file, catalog));
            }
        }
    }
    for mut translations in groups.into_values() {
        if translations.len() < 2 {
            continue;
        }
        // Start with the fullest file but include keys that only occur in
        // smaller ones. Report each missing (file, key) exactly once.
        translations.sort_by_key(|(_, catalog)| catalog.messages.len());
        let mut references = BTreeMap::new();
        for &(file, catalog) in translations.iter().rev() {
            for (name, (line, vars)) in &catalog.messages {
                references.entry(name).or_insert((file, *line, vars));
            }
        }
        'files: for (file, catalog) in translations {
            for (&name, &(reference, line, vars)) in &references {
                if report.review > 512 {
                    break 'files;
                }
                if file == reference {
                    continue;
                }
                if let Some((at, other)) = catalog.messages.get(name) {
                    if vars != other {
                        report.push(Check {
                            code: "translationVariables",
                            subject: name.clone(),
                            at: Site::at(file, *at),
                            receiver: Some(Site::at(reference, line)),
                            missing: vars.difference(other).cloned().collect(),
                            extra: other.difference(vars).cloned().collect(),
                            ..Default::default()
                        });
                    }
                } else {
                    report.push(Check {
                        code: "missingTranslation",
                        subject: name.clone(),
                        at: Site::at(file, 0),
                        receiver: Some(Site::at(reference, line)),
                        ..Default::default()
                    });
                }
            }
        }
    }
    for catalog in parsed.into_values() {
        for error in catalog.errors {
            report.push(error);
        }
    }
}
