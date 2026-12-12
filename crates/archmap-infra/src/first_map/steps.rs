//! A stage's steps: a few functions whose calls together reach most of the stage's files (what it does, not its small
//! helpers), put in the order the calls go from where the rest of the program comes in, each with what it calls inside
//! the stage that no other step has, and a description made only of facts.
use super::{
    code::Code,
    names::{last_segment, short},
    parts::Parts,
    MAX_CODE, MAX_STEPS,
};
use serde_json::{json, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
};

/// A stage takes more steps than its size suggests, up to `MAX_STEPS`, while another step still reaches this many files
/// no step reaches yet.
const MORE_FILES: usize = 2;

/// What the stages so far have taken: the step each function went to, and the code locations used.
pub(super) struct Taken {
    pub assigned: Vec<Option<String>>,
    pub heads: Vec<usize>,
    used: HashSet<String>,
}

impl Taken {
    pub fn new(functions: usize) -> Self {
        Self {
            assigned: vec![None; functions],
            heads: Vec::new(),
            used: HashSet::new(),
        }
    }
}

pub(super) struct Stage {
    pub nodes: Vec<Value>,
    pub lane: &'static str,
}

/// The steps of part `p`, as stage `sid`; none when no function in it can be a step.
pub(super) fn stage(
    code: &Code,
    parts: &Parts,
    p: usize,
    sid: &str,
    taken: &mut Taken,
    valid: &mut dyn FnMut(&str) -> bool,
    words: &super::Words,
) -> Option<Stage> {
    let part_of = &parts.part_of;
    let members: Vec<usize> = (0..code.len()).filter(|&i| part_of[i] == p).collect();
    if members.is_empty() {
        return None;
    }
    let ext_in = |i: usize| code.callers[i].iter().filter(|&&c| part_of[c] != p).count();
    // What each function reaches inside the stage by its calls: the work it stands for, and the files it gets to.
    let reach: HashMap<usize, HashSet<usize>> = members
        .iter()
        .map(|&i| {
            let mut seen = HashSet::from([i]);
            let mut frontier = vec![i];
            while let Some(f) = frontier.pop() {
                for &c in &code.callees[f] {
                    if part_of[c] == p && seen.insert(c) {
                        frontier.push(c);
                    }
                }
            }
            (i, seen)
        })
        .collect();
    let defs = &code.defs;
    // With an inferred entry, give an unreached file the same weight as an entry.
    // Otherwise many callbacks into one large implementation crowd out whole files.
    let file_weight = if code.start.is_some() { 10.0 } else { 3.0 };
    let bonus = |i: usize| -> f64 {
        let incoming = ext_in(i);
        // Independent callbacks often converge on the same implementation. Keep
        // credit for its reach even after another callback has covered its files.
        let boundary = code.start.is_some()
            && (incoming > 0
                || code
                    .input
                    .registrations
                    .get(&defs[i].key)
                    .is_some_and(|sites| sites.iter().any(|site| site.file != defs[i].file)));
        let reach_bonus = if boundary {
            1.5 * (reach[&i].len() as f64).log2()
        } else {
            0.0
        };
        reach_bonus
            + 2.0 * ((1 + incoming) as f64).ln()
            + 5.0 * code.scored_contexts(i) as f64
            + 10.0 * f64::from(u8::from(code.start == Some(i) || code.entries.contains(&i)))
    };
    let size = |i: usize| defs[i].end_line.saturating_sub(defs[i].line);
    // Hundreds of helpers in a single implementation used to fill every
    // available slot. Grow the usual budget with the breadth of the part;
    // a pick reaching several new files can still earn an extra slot.
    let breadth = members
        .iter()
        .map(|&i| &defs[i].file)
        .collect::<HashSet<_>>()
        .len();
    let want = ((members.len() as f64).sqrt().round() as usize)
        .clamp(2, MAX_STEPS)
        .min(4 + breadth.ilog2() as usize)
        .min(members.len());
    // A few functions whose calls together reach most of the stage's files: what it does, not its small helpers. A new
    // file counts most; more functions in files already reached count a little.
    let mut picks = Vec::new();
    let mut covered: HashSet<usize> = HashSet::new();
    let mut files: HashSet<&str> = HashSet::new();
    let mut refused: HashSet<usize> = HashSet::new();
    while picks.len() < MAX_STEPS {
        let new_files = |i: usize| {
            reach[&i]
                .iter()
                .map(|&f| defs[f].file.as_str())
                .filter(|f| !files.contains(f))
                .collect::<HashSet<_>>()
                .len()
        };
        let gain = |i: usize| {
            let functions = reach[&i].iter().filter(|f| !covered.contains(f)).count();
            file_weight * new_files(i) as f64 + (functions as f64).sqrt()
        };
        let best = members
            .iter()
            .copied()
            .filter(|i| !picks.contains(i) && !refused.contains(i) && taken.assigned[*i].is_none())
            .filter(|&i| size(i) > 2 || !code.callees[i].is_empty() || picks.len() + 1 < 2)
            .map(|i| (i, gain(i) + bonus(i)))
            .max_by(|&(a, score_a), &(b, score_b)| {
                (code.start == Some(a))
                    .cmp(&(code.start == Some(b)))
                    .then_with(|| score_a.total_cmp(&score_b))
                    .then_with(|| size(a).cmp(&size(b)))
                    .then_with(|| (&defs[b].file, defs[b].line).cmp(&(&defs[a].file, defs[a].line)))
            });
        let Some((i, score)) = best else { break };
        if score == 0.0 && picks.len() >= 2 {
            break;
        }
        // Past the stage's usual size, a step has to bring in files no step reaches yet.
        let fresh = new_files(i);
        if picks.len() >= want && fresh < MORE_FILES {
            break;
        }
        // Leave room for files with no path from the main selections, while
        // keeping at least half of a very broad part for the principal steps.
        let remaining = breadth - files.len() - fresh;
        let reserve = remaining.div_ceil(MAX_CODE).min(MAX_STEPS / 2);
        if picks.len() + reserve >= MAX_STEPS {
            break;
        }
        let anchor = code.anchor(i);
        if taken.used.contains(&anchor) || (code.start != Some(i) && !valid(&anchor)) {
            refused.insert(i);
            continue;
        }
        taken.used.insert(anchor);
        covered.extend(reach[&i].iter().copied());
        files.extend(reach[&i].iter().map(|&f| defs[f].file.as_str()));
        picks.push(i);
    }
    if picks.is_empty() {
        return None;
    }
    // In the order the calls go: first what the rest of the program comes in by.
    let mut place: HashMap<usize, usize> = HashMap::new();
    let mut queue: VecDeque<usize> = picks
        .iter()
        .copied()
        .filter(|&i| {
            ext_in(i) > 0
                || code.entries.contains(&i)
                || code.scored_contexts(i) > 0
                || code.start == Some(i)
        })
        .collect();
    let mut seen: HashSet<usize> = queue.iter().copied().collect();
    let mut tick = 0;
    while let Some(i) = queue.pop_front() {
        if picks.contains(&i) {
            place.entry(i).or_insert(tick);
            tick += 1;
        }
        for &c in &code.callees[i] {
            if part_of[c] == p && seen.insert(c) {
                queue.push_back(c);
            }
        }
    }
    picks.sort_by_key(|&i| {
        (
            code.start != Some(i),
            place.get(&i).copied().unwrap_or(usize::MAX),
            defs[i].file.clone(),
            defs[i].line,
        )
    });
    let mut nodes = Vec::new();
    for (k, &i) in picks.iter().enumerate() {
        let id = format!("{sid}{}", k + 1);
        taken.heads.push(i);
        taken.assigned[i] = Some(id.clone());
        let mut locations = vec![code.anchor(i)];
        // With it, what it calls inside the stage that is no other step, in call order.
        let mut queue = VecDeque::from(code.callees[i].clone());
        let mut seen: HashSet<usize> = HashSet::from([i]);
        while let Some(c) = queue.pop_front() {
            if locations.len() >= MAX_CODE {
                break;
            }
            if !seen.insert(c)
                || part_of[c] != p
                || picks.contains(&c)
                || taken.assigned[c].is_some()
            {
                continue;
            }
            let anchor = code.anchor(c);
            if !taken.used.contains(&anchor) && valid(&anchor) {
                taken.used.insert(anchor.clone());
                taken.assigned[c] = Some(id.clone());
                locations.push(anchor);
                queue.extend(code.callees[c].iter().copied());
            }
        }
        let extra_outside = code
            .extra_callers
            .get(&i)
            .into_iter()
            .flatten()
            .filter(|&&x| part_of[x] != p)
            .count();
        let description = what(code, i, ext_in(i) + extra_outside, words);
        nodes.push(json!({"id": id, "title": short(&defs[i].name), "what": description, "code": locations}));
    }
    Some(Stage {
        nodes,
        lane: code.lane(&picks),
    })
}

/// Independent callbacks and isolated modules often have no direct path from a
/// main step. Give them their own code locations, grouped within their part.
/// They are not callees of the preceding step or of each other.
pub(super) fn include_missing_files(
    code: &Code,
    parts: &Parts,
    stage_parts: &[usize],
    stages: &mut [Value],
    taken: &mut Taken,
    valid: &mut dyn FnMut(&str) -> bool,
    words: &super::Words,
) {
    let reached = super::coverage::reached(code, &taken.assigned);
    if reached.len() == code.weights.len() {
        return;
    }
    let mut missing = vec![BTreeMap::<&str, Vec<usize>>::new(); parts.len()];
    for (i, f) in code.defs.iter().enumerate() {
        if !reached.contains(f.file.as_str()) {
            missing[parts.part_of[i]]
                .entry(&f.file)
                .or_default()
                .push(i);
        }
    }
    let targets: HashSet<_> = code.input.hands_off.iter().map(|e| e.to.as_str()).collect();
    for (stage, &p) in stages.iter_mut().zip(stage_parts) {
        let sid = stage["id"].as_str().unwrap().to_owned();
        let nodes = stage["nodes"].as_array_mut().unwrap();
        let capacity = (MAX_STEPS - nodes.len()) * MAX_CODE;
        let mut selected = Vec::new();
        for choices in missing[p].values_mut() {
            if selected.len() == capacity {
                break;
            }
            choices.sort_by_key(|&i| {
                let f = code.defs[i];
                (
                    Reverse(
                        code.input.registrations.contains_key(&f.key)
                            || code.input.startup.contains_key(&f.key)
                            || code.input.exports.contains_key(&f.key)
                            || targets.contains(f.key.as_str()),
                    ),
                    Reverse(code.scored_contexts(i)),
                    Reverse(code.callees[i].len()),
                    Reverse(f.end_line.saturating_sub(f.line)),
                    f.line,
                    &f.name,
                )
            });
            for &i in choices.iter() {
                let anchor = code.anchor(i);
                if !taken.used.contains(&anchor) && valid(&anchor) {
                    taken.used.insert(anchor.clone());
                    selected.push((i, anchor));
                    break;
                }
            }
        }
        for chunk in selected.chunks(MAX_CODE) {
            let id = format!("{sid}{}", nodes.len() + 1);
            for (i, _) in chunk {
                taken.assigned[*i] = Some(id.clone());
            }
            let first = code.defs[chunk[0].0];
            let title = if chunk.len() == 1 {
                short(&first.name)
            } else {
                words.say(
                    "first-map-more-files",
                    &[
                        ("file", last_segment(&first.file).into()),
                        ("count", (chunk.len() as i64).into()),
                    ],
                )
            };
            let locations: Vec<_> = chunk.iter().map(|(_, anchor)| anchor).collect();
            let names: Vec<_> = chunk
                .iter()
                .take(3)
                .map(|(i, _)| short(&code.defs[*i].name))
                .collect();
            let what = words.say(
                "first-map-more-files-detail",
                &[("names", words.list(&names).into())],
            );
            nodes.push(json!({"id": id, "title": title, "what": what, "code": locations}));
        }
    }
}

/// A file and a name can denote multiple definitions, for instance the two
/// arms of an #ifdef. Remember only the choices a name alone cannot express.
pub(super) fn remember_definitions(code: &Code, taken: &Taken, stages: &mut [Value]) {
    let mut counts = HashMap::new();
    for f in &code.input.definitions {
        *counts.entry((&f.file, &f.name)).or_insert(0usize) += 1;
    }
    let mut choices = HashMap::new();
    for (i, step) in taken.assigned.iter().enumerate() {
        let f = code.defs[i];
        if step.is_some() && counts[&(&f.file, &f.name)] > 1 {
            choices.insert(code.anchor(i), f.line);
        }
    }
    if choices.is_empty() {
        return;
    }
    for node in stages
        .iter_mut()
        .flat_map(|s| s["nodes"].as_array_mut().unwrap())
    {
        let hints: serde_json::Map<_, _> = node["code"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|s| {
                let key = s.as_str()?;
                Some((key.to_owned(), (*choices.get(key)?).into()))
            })
            .collect();
        if !hints.is_empty() {
            node["code_lines"] = Value::Object(hints);
        }
    }
}

/// What a step does, in facts only: where it is, who calls it (and how many of them from other stages), what it calls,
/// and what the scanner recognised it as.
fn what(code: &Code, i: usize, from_other_stages: usize, words: &super::Words) -> String {
    let f = code.defs[i];
    let mut callees = code.callees[i].clone();
    if let Some(extra) = code.extra_callees.get(&i) {
        callees.extend(extra);
        callees.sort_by_key(|&j| (&code.defs[j].file, code.defs[j].line));
    }
    let names: Vec<String> = callees
        .iter()
        .map(|&c| short(&code.defs[c].name))
        .take(3)
        .collect();
    let mut what = words.say(
        "first-map-step-where",
        &[
            ("file", last_segment(&f.file).into()),
            ("line", (f.line as i64).into()),
        ],
    );
    let callers = (code.callers[i].len() + code.extra_callers.get(&i).map_or(0, Vec::len)) as i64;
    what += &match (callers, from_other_stages) {
        (0, _) => external_caller(code, i, words),
        (_, 0) => words.say("first-map-step-callers", &[("count", callers.into())]),
        (_, outside) => words.say(
            "first-map-step-callers-outside",
            &[
                ("count", callers.into()),
                ("outside", (outside as i64).into()),
            ],
        ),
    };
    let count = callees.len();
    what += &if names.is_empty() {
        words.say("first-map-step-calls-none", &[])
    } else if count > names.len() {
        words.say(
            "first-map-step-calls-more",
            &[
                ("names", words.list(&names).into()),
                ("count", (count as i64).into()),
            ],
        )
    } else {
        words.say(
            "first-map-step-calls",
            &[("names", words.list(&names).into())],
        )
    };
    let said_startup = callers == 0 && code.input.startup.contains_key(&f.key);
    let kinds: Vec<_> = code.contexts[i]
        .iter()
        .filter(|&&kind| !(said_startup && kind == "启动"))
        .map(|kind| words.context(kind))
        .collect();
    if !kinds.is_empty() {
        what += &words.say(
            "first-map-step-scanned",
            &[("kinds", words.list(&kinds).into())],
        );
    }
    what.trim_end().to_owned()
}

/// The external caller recorded by an init macro, designated initializer or assignment.
fn external_caller(code: &Code, i: usize, words: &super::Words) -> String {
    let key = &code.defs[i].key;
    if let Some(entry) = code.input.startup.get(key) {
        return words.say(
            "first-map-step-startup",
            &[("macro", entry.as_str().into())],
        );
    }
    let Some(reg) = code.input.registrations.get(key).and_then(|sites| {
        sites
            .iter()
            .filter(|s| {
                !matches!(s.site, super::RegistrationSite::Assignment { .. })
                    || code.around(&s.file, s.line).is_some()
            })
            .min_by_key(|s| {
                (
                    matches!(s.site, super::RegistrationSite::Assignment { .. }),
                    s.file != code.defs[i].file,
                    &s.file,
                    s.line,
                )
            })
    }) else {
        if let Some((title, file, line)) = code.input.armed.get(key) {
            if title.is_empty() {
                return words.say("first-map-step-armed-unnamed", &[]);
            }
            let args = [("macro", title.as_str().into())];
            return match code.around(file, *line) {
                Some(owner) if owner != i => words.say(
                    "first-map-step-armed",
                    &[
                        ("macro", title.as_str().into()),
                        ("owner", short(&code.defs[owner].name).into()),
                    ],
                ),
                None if !code.input.definitions.iter().any(|f| {
                    f.file == *file
                        && matches!(f.kind.as_str(), "function" | "method" | "constructor")
                        && f.line > 0
                        && f.line <= *line
                        && *line <= f.end_line.max(f.line)
                }) =>
                {
                    words.say("first-map-step-armed-top", &args)
                }
                _ => words.say("first-map-step-armed-by", &args),
            };
        }
        use crate::facts::HandoffSite;
        if let Some((edge, owner)) = code
            .input
            .hands_off
            .iter()
            .filter(|edge| &edge.to == key)
            .filter_map(|edge| Some((edge, code.defs[*code.by_key.get(edge.from.as_str())?])))
            .min_by_key(|(edge, _)| {
                (
                    edge.site,
                    edge.file != code.defs[i].file,
                    &edge.file,
                    edge.line,
                )
            })
        {
            let identifier = |s: &str| {
                s.as_bytes()
                    .first()
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                    && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            };
            let key = match edge.site {
                HandoffSite::Registrar | HandoffSite::Dispatch => "first-map-step-handed-via",
                HandoffSite::Argument if identifier(&edge.via) => "first-map-step-handed-argument",
                _ => "first-map-step-handed-value",
            };
            return words.say(
                key,
                &[
                    ("owner", short(&owner.name).into()),
                    ("via", edge.via.as_str().into()),
                ],
            );
        }
        if let Some(api) = code.input.exports.get(key) {
            return words.say("first-map-step-exported", &[("macro", api.as_str().into())]);
        }
        return words.say("first-map-step-callers-none", &[]);
    };
    match &reg.site {
        super::RegistrationSite::Assignment { owner } => words.say(
            "first-map-step-assigned",
            &[
                ("owner", owner.as_str().into()),
                ("field", reg.field.as_str().into()),
            ],
        ),
        super::RegistrationSite::Table { ty, object, .. } => {
            let member = ty.as_ref().or(object.as_ref()).map_or_else(
                || reg.field.clone(),
                |table| format!("{table}.{}", reg.field),
            );
            words.say("first-map-step-registered", &[("member", member.into())])
        }
    }
}
