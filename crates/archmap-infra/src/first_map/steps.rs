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
use std::collections::{HashMap, HashSet, VecDeque};

/// A stage takes more steps than its size suggests, up to `MAX_STEPS`, while another step still reaches this many files
/// no step reaches yet.
const MORE_FILES: usize = 2;

/// What the stages so far have taken: the step each function went to, and the code locations used.
pub(super) struct Taken {
    pub assigned: Vec<Option<String>>,
    used: HashSet<String>,
}

impl Taken {
    pub fn new(functions: usize) -> Self {
        Self {
            assigned: vec![None; functions],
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
    let bonus = |i: usize| -> f64 {
        2.0 * ((1 + ext_in(i)) as f64).ln()
            + 5.0 * code.contexts[i].len() as f64
            + 10.0 * f64::from(u8::from(code.entries.contains(&i)))
    };
    let defs = &code.defs;
    let size = |i: usize| defs[i].end_line.saturating_sub(defs[i].line);
    let want = ((members.len() as f64).sqrt().round() as usize)
        .clamp(2, MAX_STEPS)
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
            3.0 * new_files(i) as f64 + (functions as f64).sqrt()
        };
        let best = members
            .iter()
            .copied()
            .filter(|i| !picks.contains(i) && !refused.contains(i) && taken.assigned[*i].is_none())
            .filter(|&i| size(i) > 2 || !code.callees[i].is_empty() || picks.len() + 1 < 2)
            .max_by(|&a, &b| {
                (gain(a) + bonus(a))
                    .total_cmp(&(gain(b) + bonus(b)))
                    .then_with(|| size(a).cmp(&size(b)))
                    .then_with(|| (&defs[b].file, defs[b].line).cmp(&(&defs[a].file, defs[a].line)))
            });
        let Some(i) = best else { break };
        if gain(i) == 0.0 && bonus(i) == 0.0 && picks.len() >= 2 {
            break;
        }
        // Past the stage's usual size, a step has to bring in files no step reaches yet.
        if picks.len() >= want && new_files(i) < MORE_FILES {
            break;
        }
        let anchor = code.anchor(i);
        if taken.used.contains(&anchor) || !valid(&anchor) {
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
        .filter(|&i| ext_in(i) > 0 || code.entries.contains(&i) || !code.contexts[i].is_empty())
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
            place.get(&i).copied().unwrap_or(usize::MAX),
            defs[i].file.clone(),
            defs[i].line,
        )
    });
    let mut nodes = Vec::new();
    for (k, &i) in picks.iter().enumerate() {
        let id = format!("{sid}{}", k + 1);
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
        nodes.push(json!({"id": id, "title": short(&defs[i].name), "what": what(code, i, ext_in(i)), "code": locations}));
    }
    Some(Stage {
        nodes,
        lane: code.lane(&picks),
    })
}

/// What a step does, in facts only: where it is, who calls it (and how many of them from other stages), what it calls,
/// and what the scanner recognised it as.
fn what(code: &Code, i: usize, from_other_stages: usize) -> String {
    let f = code.defs[i];
    let names: Vec<String> = code.callees[i]
        .iter()
        .map(|&c| short(&code.defs[c].name))
        .take(3)
        .collect();
    let mut what = format!("在 {} 第 {} 行。", last_segment(&f.file), f.line);
    what += &match (code.callers[i].len(), from_other_stages) {
        (0, _) => "没有找到调用它的地方".to_owned(),
        (all, 0) => format!("被 {all} 处调用"),
        (all, ext) => format!("被 {all} 处调用，其中 {ext} 处在别的段"),
    };
    what += &if names.is_empty() {
        "；不调用这个项目里的别的函数。".to_owned()
    } else if code.callees[i].len() > names.len() {
        format!(
            "；调用 {} 等 {} 个。",
            names.join("、"),
            code.callees[i].len()
        )
    } else {
        format!("；调用 {}。", names.join("、"))
    };
    if !code.contexts[i].is_empty() {
        what += &format!(
            "扫描认出它是{}。",
            code.contexts[i]
                .iter()
                .copied()
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    what
}
