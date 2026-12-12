//! Cutting a repository into the parts that become stages: by folder, opening big folders first, then putting small parts
//! together with the part they call or are called by most, until there are few enough and none is tiny. Then which part
//! each function is in, and how many calls go from each part to each other.
use super::{code::Code, names::part_names, MAX_STAGES, MIN_STAGES};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashMap},
};

pub(super) struct Parts {
    /// Each part's folders and files, as path prefixes; "" is the whole repository.
    pub list: Vec<Vec<String>>,
    pub names: Vec<String>,
    /// The part each function is in.
    pub part_of: Vec<usize>,
    /// Calls from each part to each other part.
    pub flow: Vec<Vec<usize>>,
}

impl Parts {
    pub fn new(code: &Code, project: &str, words: &super::Words) -> Self {
        let list = if code.weights.is_empty() {
            Vec::new()
        } else {
            merge(
                cut(&code.weights).into_iter().map(|p| vec![p]).collect(),
                &code.weights,
                &code.file_calls,
            )
        };
        let names = part_names(&list, &code.weights, &code.file_calls, project, words);
        let part_of: Vec<usize> = code
            .defs
            .iter()
            .map(|f| {
                list.iter()
                    .position(|p| p.iter().any(|x| under(x, &f.file)))
                    .unwrap_or(0)
            })
            .collect();
        let np = list.len();
        let mut flow = vec![vec![0usize; np]; np];
        for x in 0..code.len() {
            for &y in &code.callees[x] {
                if part_of[x] != part_of[y] {
                    flow[part_of[x]][part_of[y]] += 1;
                }
            }
        }
        Self {
            list,
            names,
            part_of,
            flow,
        }
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// How many functions a part has.
    pub fn size(&self, p: usize) -> usize {
        self.part_of.iter().filter(|&&q| q == p).count()
    }

    /// Where a part is, for the stage's "where": its folders and files.
    pub fn where_of(&self, p: usize, words: &super::Words) -> Option<String> {
        let wheres: Vec<&str> = self.list[p]
            .iter()
            .map(String::as_str)
            .filter(|s| !s.is_empty())
            .collect();
        (!wheres.is_empty()).then(|| words.list(&wheres))
    }
}

/// Whether a file is in a folder (or is that file) given as a path prefix; "" holds everything. A Rust module's file
/// goes with its folder (`facts.rs` with `facts/`): they are one module.
pub(super) fn under(prefix: &str, file: &str) -> bool {
    prefix.is_empty()
        || file == prefix
        || (file.len() > prefix.len()
            && file.starts_with(prefix)
            && file.as_bytes()[prefix.len()] == b'/')
        || file.strip_suffix(".rs") == Some(prefix)
}

/// A folder with folders in it, holding more than this share of the code (in hundredths), is opened into them, once
/// there are a few parts.
const OPEN_ABOVE: usize = 15;

/// Cuts the repository by folder into a few parts of reasonable size. Each part is a folder or a file, given as a path
/// prefix; "" is the whole repository. Big folders are opened up first; a folder holding only one folder stands for it.
fn cut(weights: &BTreeMap<String, usize>) -> Vec<String> {
    let total: usize = weights.values().sum();
    let weight = |p: &str| -> usize {
        weights
            .iter()
            .filter(|(f, _)| under(p, f))
            .map(|(_, w)| w)
            .sum()
    };
    let is_file = |p: &str| weights.contains_key(p);
    let children = |p: &str| -> Vec<String> {
        let mut out = BTreeSet::new();
        for f in weights.keys().filter(|f| under(p, f) && f.as_str() != p) {
            let rest = if p.is_empty() {
                f.as_str()
            } else {
                &f[p.len() + 1..]
            };
            let first = rest.split('/').next().unwrap_or(rest);
            out.insert(if p.is_empty() {
                first.to_owned()
            } else {
                format!("{p}/{first}")
            });
        }
        // A Rust module's file is part of its folder.
        let folders = out.clone();
        out.retain(|c| {
            c.strip_suffix(".rs")
                .is_none_or(|module| !folders.contains(module))
        });
        out.into_iter().collect()
    };
    let collapse = |mut p: String| loop {
        let c = children(&p);
        if c.len() == 1 && !is_file(&c[0]) {
            p = c[0].clone();
        } else {
            return p;
        }
    };
    let mut frontier = vec![collapse(String::new())];
    loop {
        let mut open: Vec<usize> = (0..frontier.len())
            .filter(|&i| !is_file(&frontier[i]) && children(&frontier[i]).len() > 1)
            .collect();
        open.sort_by_key(|&i| (Reverse(weight(&frontier[i])), frontier[i].clone()));
        // The heaviest part that should and can be opened. Once there are a few parts, one with folders in it is opened
        // while it holds more than `OPEN_ABOVE` of the code, and one of files only while it holds more than three tenths:
        // a folder of files is usually one thing. One that would come out in too many parts stays whole, unless it
        // holds that much: then it is opened anyway and the small parts are put together again by their calls.
        let chosen = open.iter().find_map(|&i| {
            let heavy = weight(&frontier[i]);
            let kids: Vec<String> = children(&frontier[i]).into_iter().map(collapse).collect();
            let folders = kids.iter().any(|k| !is_file(k));
            let small = if folders {
                heavy * 100 <= total * OPEN_ABOVE
            } else {
                heavy * 10 <= total * 3
            };
            if frontier.len() >= MIN_STAGES && small {
                return None;
            }
            let too_many =
                frontier.len() >= MIN_STAGES && frontier.len() - 1 + kids.len() > MAX_STAGES;
            let anyway = if folders {
                heavy * 100 > total * OPEN_ABOVE
            } else {
                heavy * 2 > total
            };
            (!too_many || anyway).then_some((i, kids))
        });
        let Some((i, kids)) = chosen else { break };
        frontier.splice(i..=i, kids);
    }
    frontier
}

fn common_prefix(a: &str, b: &str) -> usize {
    a.split('/')
        .zip(b.split('/'))
        .take_while(|(x, y)| x == y)
        .count()
}

/// Puts small parts together with the part they call or are called by most, until the parts are few enough and none is
/// tiny. A part with no calls to anyone goes with its nearest folder.
fn merge(
    mut parts: Vec<Vec<String>>,
    weights: &BTreeMap<String, usize>,
    file_calls: &HashMap<(String, String), usize>,
) -> Vec<Vec<String>> {
    let total: usize = weights.values().sum();
    let tiny_below = (total / 50).max(2);
    let files: Vec<(&str, usize)> = weights.iter().map(|(f, w)| (f.as_str(), *w)).collect();
    let at: HashMap<&str, usize> = files
        .iter()
        .enumerate()
        .map(|(k, (f, _))| (*f, k))
        .collect();
    // Which part each file is in, kept up to date as parts are put together, so a large repository stays quick.
    let mut owner: Vec<usize> = files
        .iter()
        .map(|(f, _)| {
            parts
                .iter()
                .position(|p| p.iter().any(|x| under(x, f)))
                .unwrap_or(0)
        })
        .collect();
    let pairs: Vec<(usize, usize, usize)> = file_calls
        .iter()
        .filter_map(|((a, b), count)| Some((*at.get(a.as_str())?, *at.get(b.as_str())?, *count)))
        .collect();
    loop {
        let n = parts.len();
        if n <= 1 {
            break;
        }
        let mut w = vec![0usize; n];
        for (k, (_, weight)) in files.iter().enumerate() {
            w[owner[k]] += weight;
        }
        let tiny = w.iter().any(|&x| x < tiny_below);
        if !(n > MAX_STAGES || (n > MIN_STAGES && tiny)) {
            break;
        }
        let i = (0..n)
            .min_by_key(|&i| (w[i], parts[i].clone()))
            .expect("parts");
        let mut link = vec![0usize; n];
        for &(a, b, count) in &pairs {
            let (x, y) = (owner[a], owner[b]);
            if x == i && y != i {
                link[y] += count;
            } else if y == i && x != i {
                link[x] += count;
            }
        }
        let j = (0..n)
            .filter(|&j| j != i)
            .max_by_key(|&j| {
                (
                    link[j],
                    common_prefix(&parts[i][0], &parts[j][0]),
                    Reverse(w[j]),
                    Reverse(j),
                )
            })
            .expect("another part");
        let moved = parts.remove(i);
        let j = if j > i { j - 1 } else { j };
        parts[j].extend(moved);
        for o in owner.iter_mut() {
            if *o == i {
                *o = j;
            } else if *o > i {
                *o -= 1;
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_repository_is_cut_by_file() {
        let mut weights = BTreeMap::new();
        for (f, w) in [("a.py", 5), ("b.py", 4), ("c.py", 6), ("d.py", 3)] {
            weights.insert(f.to_owned(), w);
        }
        assert_eq!(cut(&weights), ["a.py", "b.py", "c.py", "d.py"]);
        // A folder that holds only one folder stands for it, so a project's src/ wrapper is not a stage.
        let mut weights = BTreeMap::new();
        for (f, w) in [("src/x/a.rs", 9), ("src/y/b.rs", 8), ("src/z/c.rs", 7)] {
            weights.insert(f.to_owned(), w);
        }
        assert_eq!(cut(&weights), ["src/x", "src/y", "src/z"]);
        // One folder with most of the code and many subfolders is opened up all the same.
        let mut weights = BTreeMap::new();
        weights.insert("pkg/__init__.py".to_owned(), 1);
        weights.insert("pkg/runner.py".to_owned(), 1);
        for i in 0..15 {
            weights.insert(format!("pkg/_internal/m{i:02}/a.py"), 6);
        }
        assert_eq!(cut(&weights).len(), 17);
    }

    #[test]
    fn too_many_folders_are_put_together_by_their_calls() {
        let mut weights = BTreeMap::new();
        for i in 0..20 {
            weights.insert(format!("pkg/m{i:02}.py"), 3);
        }
        let parts: Vec<Vec<String>> = (0..20).map(|i| vec![format!("pkg/m{i:02}.py")]).collect();
        let mut calls = HashMap::new();
        calls.insert(("pkg/m00.py".to_owned(), "pkg/m01.py".to_owned()), 5);
        let merged = merge(parts, &weights, &calls);
        assert_eq!(merged.len(), MAX_STAGES);
        assert!(merged
            .iter()
            .any(|p| p.contains(&"pkg/m00.py".to_owned()) && p.contains(&"pkg/m01.py".to_owned())));
    }
}
