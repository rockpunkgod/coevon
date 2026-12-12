//! The order of the stages: starting where the entry point is, following the calls breadth first, heaviest first. Parts
//! that three or more others call are usually shared helpers, except at a callback's first hop.
use super::{code::Code, parts::Parts};
use std::{cmp::Reverse, collections::VecDeque};

pub(super) struct Order {
    /// Every part, in the order its stage goes on the map: the main path first, then the parts beside it.
    pub stages: Vec<usize>,
    /// The parts on the main path.
    pub main: Vec<usize>,
}

impl Order {
    pub fn new(code: &Code, parts: &Parts) -> Self {
        let np = parts.len();
        let flow = &parts.flow;
        let out_w: Vec<usize> = (0..np).map(|p| flow[p].iter().sum()).collect();
        let in_w: Vec<usize> = (0..np).map(|p| (0..np).map(|q| flow[q][p]).sum()).collect();
        // Where the entry point is, the part that calls out most; with none, the part that calls out more than it is called.
        let start = code
            .start
            .map(|i| parts.part_of[i])
            .or_else(|| {
                code.entries
                    .iter()
                    .map(|&i| parts.part_of[i])
                    .max_by_key(|&p| (out_w[p], Reverse(p)))
            })
            .or_else(|| (0..np).max_by_key(|&p| (out_w[p] as i64 - in_w[p] as i64, Reverse(p))));
        let mut reached = Vec::new();
        if let Some(start) = start {
            let mut seen = vec![false; np];
            let mut queue = VecDeque::from([start]);
            seen[start] = true;
            while let Some(p) = queue.pop_front() {
                reached.push(p);
                let mut next: Vec<usize> =
                    (0..np).filter(|&q| flow[p][q] > 0 && !seen[q]).collect();
                next.sort_by_key(|&q| (Reverse(flow[p][q]), q));
                for q in next {
                    seen[q] = true;
                    queue.push_back(q);
                }
            }
        }
        let shared = |p: usize| (0..np).filter(|&q| q != p && flow[q][p] > 0).count() >= 3;
        let mut main: Vec<usize> = Vec::new();
        for p in reached {
            if code.start.is_some() {
                // A callback-driven subsystem often enters shared code immediately.
                // Keep its strongest successor, but never jump across a discarded part.
                if let Some(&prev) = main.last() {
                    if flow[prev][p] == 0 || (main.len() > 1 && shared(p)) {
                        continue;
                    }
                }
            } else if Some(p) != start && shared(p) {
                continue;
            }
            main.push(p);
        }
        let mut beside: Vec<usize> = (0..np).filter(|p| !main.contains(p)).collect();
        beside.sort_by_key(|&p| (Reverse(parts.size(p)), p));
        let stages = main.iter().chain(beside.iter()).copied().collect();
        Self { stages, main }
    }
}
