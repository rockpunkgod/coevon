//! How a first map names things: steps by their function (class and method, or the function alone), stages by their
//! biggest folder, interfaces by an id made from their name; and when two steps would read the same, each says its file.
use super::parts::under;
use serde_json::Value;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
};

/// Folder names too common to name a stage by.
const GENERIC: [&str; 8] = [
    "src", "lib", "source", "sources", "include", "main", "java", "kotlin",
];

/// How a function is named on the map: the class and method, or the function alone.
pub fn short(name: &str) -> String {
    let parts: Vec<_> = name.split('.').filter(|p| !p.is_empty()).collect();
    match parts.as_slice() {
        [.., class, method] if class.chars().next().is_some_and(char::is_uppercase) => {
            format!("{class}.{method}")
        }
        [.., last] => (*last).to_owned(),
        [] => name.to_owned(),
    }
}

pub(super) fn last_segment(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub(super) fn last_segment_dot(name: &str) -> &str {
    name.rsplit(['.', ':']).next().unwrap_or(name)
}

/// Keep the established name if the most widely called member only names a utility.
/// Library prefixes occur on these files too (for example jutils.c).
fn utility_name(path: &str) -> bool {
    let file = last_segment(path);
    let stem = file
        .rsplit_once('.')
        .map_or(file, |(s, _)| s)
        .to_ascii_lowercase();
    let word = stem.rsplit(['-', '_']).next().unwrap_or(&stem);
    matches!(word, "common" | "log" | "logging" | "logs")
        || ["util", "utils", "helper", "helpers", "logger"]
            .iter()
            .any(|suffix| word.ends_with(suffix))
}

/// A part's name: its biggest folder or file, and "等" when others were put with it.
pub(super) fn part_names(
    parts: &[Vec<String>],
    weights: &BTreeMap<String, usize>,
    file_calls: &HashMap<(String, String), usize>,
    project: &str,
    words: &super::Words,
) -> Vec<String> {
    let lead = |part: &Vec<String>| -> String {
        let mut sizes = vec![0; part.len()];
        let mut member = HashMap::new();
        for (file, weight) in weights {
            if let Some(i) = part.iter().position(|p| under(p, file)) {
                sizes[i] += weight;
                member.insert(file.as_str(), i);
            }
        }
        let rank = |i: usize| (sizes[i], Reverse(&part[i]));
        let Some(biggest) = (0..part.len()).max_by_key(|&i| rank(i)) else {
            return String::new();
        };
        if part.len() < 3 {
            return part[biggest].clone();
        }
        let mut called_by = vec![HashSet::new(); part.len()];
        for (from, to) in file_calls.keys() {
            if let (Some(&a), Some(&b)) = (member.get(from.as_str()), member.get(to.as_str())) {
                if a != b {
                    called_by[b].insert(a);
                }
            }
        }
        let lead = if called_by[biggest].is_empty() {
            (0..part.len())
                .max_by_key(|&i| (called_by[i].len(), rank(i)))
                .filter(|&i| {
                    !utility_name(&part[i]) && sizes[i] * part.len() >= sizes.iter().sum::<usize>()
                })
                .unwrap_or(biggest)
        } else {
            biggest
        };
        part[lead].clone()
    };
    let plain = |p: &str, depth: usize| -> String {
        if p.is_empty() {
            return project.to_owned();
        }
        // A folder named like every project's ("src", "lib") says nothing; the one around it does.
        let mut segs: Vec<&str> = p.split('/').collect();
        while segs.len() > 1
            && GENERIC.contains(&segs[segs.len() - 1].to_ascii_lowercase().as_str())
        {
            segs.pop();
        }
        let start = segs.len().saturating_sub(depth);
        let mut text = segs[start..].join("/");
        if weights.contains_key(p) {
            if let Some((stem, _)) = text.rsplit_once('.') {
                text = stem.to_owned();
            }
        }
        text
    };
    let leads: Vec<String> = parts.iter().map(lead).collect();
    let short_names: Vec<String> = leads.iter().map(|p| plain(p, 1)).collect();
    // Parts with the same last folder name all say one more folder.
    let mut times: HashMap<&str, usize> = HashMap::new();
    for n in &short_names {
        *times.entry(n.as_str()).or_default() += 1;
    }
    let mut names: Vec<String> = short_names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            if times[n.as_str()] > 1 {
                plain(&leads[i], 2)
            } else {
                n.clone()
            }
        })
        .collect();
    for (i, part) in parts.iter().enumerate() {
        if part.len() > 1 {
            names[i] = words.say(
                "first-map-stage-and-more",
                &[("name", names[i].as_str().into())],
            );
        }
    }
    names
}

/// A name used by more than one step says which file it is in: "main（cli）", "main（server）".
pub(super) fn distinct_titles(stages: &mut [Value], words: &super::Words) {
    let mut titles: HashMap<String, usize> = HashMap::new();
    for node in stages
        .iter()
        .flat_map(|s| s["nodes"].as_array().cloned().unwrap_or_default())
    {
        *titles
            .entry(node["title"].as_str().unwrap_or_default().to_owned())
            .or_default() += 1;
    }
    for stage in stages.iter_mut() {
        for node in stage["nodes"].as_array_mut().into_iter().flatten() {
            let title = node["title"].as_str().unwrap_or_default().to_owned();
            if titles.get(&title).is_some_and(|k| *k > 1) {
                let file = node["code"][0]
                    .as_str()
                    .and_then(|c| c.split_once(':'))
                    .map_or("", |(f, _)| f);
                let segs: Vec<&str> = file.split('/').collect();
                let stem = segs
                    .last()
                    .map_or("", |f| f.rsplit_once('.').map_or(*f, |(s, _)| s));
                // "main" in main.rs or mod.rs says nothing more; the folder does.
                let mut place = stem;
                if matches!(
                    stem,
                    "main" | "mod" | "lib" | "index" | "__init__" | "__main__"
                ) {
                    // The nearest folder that is not named like every project's.
                    place = segs[..segs.len().saturating_sub(1)]
                        .iter()
                        .rev()
                        .find(|d| !GENERIC.contains(&d.to_ascii_lowercase().as_str()))
                        .copied()
                        .unwrap_or(stem);
                }
                node["title"] = words
                    .say(
                        "first-map-title-in",
                        &[("title", title.into()), ("place", place.into())],
                    )
                    .into();
            }
        }
    }
}

/// An interface's id: its name in lowercase letters, digits and dashes, not one already taken.
pub(super) fn module_id(name: &str, taken: &HashSet<String>) -> String {
    let mut id = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            id.push(c.to_ascii_lowercase());
        } else if !id.ends_with('-') && !id.is_empty() {
            id.push('-');
        }
    }
    let mut id: String = id.trim_matches('-').chars().take(32).collect();
    id = id.trim_end_matches('-').to_owned();
    if id.is_empty() {
        id = "found".into();
    }
    let mut out = id.clone();
    let mut n = 2;
    while taken.contains(&out) {
        out = format!("{id}-{n}");
        n += 1;
    }
    out
}

/// Whether a name is one code would use as an identifier, so the map can match the interface by it.
pub(super) fn identifier_like(name: &str) -> bool {
    name.chars().count() >= 3
        && name.chars().any(|c| c.is_alphabetic())
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_with_the_same_folder_name_all_say_the_folder_above() {
        let mut weights = BTreeMap::new();
        for f in [
            "foo/util/a.py",
            "bar/util/b.py",
            "baz/util/c.py",
            "core/d.py",
        ] {
            weights.insert(f.to_owned(), 3);
        }
        let parts: Vec<Vec<String>> = ["foo/util", "bar/util", "baz/util", "core"]
            .iter()
            .map(|p| vec![(*p).to_owned()])
            .collect();
        assert_eq!(
            part_names(
                &parts,
                &weights,
                &HashMap::new(),
                "x",
                &crate::first_map::Words::new("zh-CN")
            ),
            ["foo/util", "bar/util", "baz/util", "core"]
        );
    }
}
