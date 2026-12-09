use super::{
    brief::Evidence,
    config::{Config, Kind},
    handoff::{Handoff, Status},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Ready,
    Running,
    AwaitingConfirmation,
    Merging,
    Merged,
    Discarded,
    Blocked(String),
    Failed(String),
    Stopped(String),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub member: String,
    pub from: Option<String>,
    pub kind: Option<Kind>,
    pub task: String,
    pub summary: String,
    pub evidence: Evidence,
    pub returned: bool,
    #[serde(default)]
    pub return_reason: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Machine {
    pub phase: Phase,
    pub round: u32,
    pub handoffs: u32,
    queue: VecDeque<Job>,
    /// Each reviewer sees the cumulative candidate. A rework request keeps
    /// their obligation open until that reviewer accepts a subsequent review.
    reviews_due: BTreeSet<String>,
    pub current: Option<Job>,
    pairs: BTreeMap<String, [u32; 2]>,
    pub returned: bool,
    pub repair: bool,
    pub deadline_ms: u64,
}
impl Machine {
    pub fn new(c: &Config, now: u64) -> Self {
        let entry = Job {
            member: c.entry.clone(),
            from: None,
            kind: None,
            task: String::new(),
            summary: String::new(),
            evidence: Evidence::default(),
            returned: false,
            return_reason: None,
        };
        Self {
            phase: Phase::Ready,
            round: 0,
            handoffs: 0,
            queue: VecDeque::from([entry]),
            reviews_due: BTreeSet::new(),
            current: None,
            pairs: BTreeMap::new(),
            returned: false,
            repair: false,
            deadline_ms: now.saturating_add(u64::from(c.guards.max_seconds) * 1000),
        }
    }
    pub fn guard(&self, now: u64, stop: bool) -> Self {
        let mut s = self.clone();
        if matches!(s.phase, Phase::Ready | Phase::Running) && (stop || now >= s.deadline_ms) {
            s.phase = Phase::Stopped(
                if stop {
                    "TEAM_STOPPED"
                } else {
                    "TEAM_DEADLINE"
                }
                .into(),
            );
        }
        s
    }
    pub fn dispatch(&self, c: &Config, now: u64, stop: bool) -> Self {
        let mut s = self.guard(now, stop);
        if s.phase != Phase::Ready {
            return s;
        }
        let Some(mut job) = s.queue.pop_front() else {
            s.phase = Phase::AwaitingConfirmation;
            return s;
        };
        if let Some(from) = &job.from {
            if s.handoffs >= c.guards.max_handoffs {
                s.phase = Phase::Stopped("TEAM_HANDOFF_LIMIT".into());
                return s;
            }
            s.handoffs += 1;
            let (a, b, dir) = if from < &job.member {
                (from, &job.member, 0)
            } else {
                (&job.member, from, 1)
            };
            let counts = s.pairs.entry(format!("{a}/{b}")).or_default();
            counts[dir] += 1;
            if counts[0].min(counts[1]) > c.guards.max_pair {
                if s.returned {
                    s.phase = Phase::Stopped("TEAM_PAIR_LIMIT".into());
                    return s;
                }
                s.returned = true;
                job.member = c.entry.clone();
                job.kind = None;
                job.returned = true;
                job.return_reason = Some("TEAM_PAIR_LIMIT".into());
                job.task = "Summarize the result after the pair limit".into();
            }
        }
        s.round += 1;
        s.current = Some(job);
        s.repair = false;
        s.phase = Phase::Running;
        s
    }
    /// A limit discards this turn's unaccepted changes. The upstream member
    /// gets the original evidence and decides how to proceed within the remaining guards.
    pub fn member_limit(&mut self, reason: &str) {
        let current = self.current.take().expect("running member");
        let Some(upstream) = current.from.filter(|from| from != &current.member) else {
            self.phase = Phase::Blocked(reason.into());
            return;
        };
        self.queue.push_front(Job {
            member: upstream,
            from: Some(current.member),
            kind: None,
            returned: true,
            return_reason: Some(reason.into()),
            summary: reason.into(),
            task: current.task,
            evidence: current.evidence,
        });
        self.phase = Phase::Ready;
    }
    pub fn malformed(&self, reason: String) -> Self {
        let mut s = self.clone();
        if s.phase == Phase::Running {
            if s.repair {
                s.phase = Phase::Failed(reason)
            } else {
                s.repair = true
            }
        }
        s
    }
    pub fn finish(&self, c: &Config, h: &Handoff, evidence: &Evidence) -> Self {
        let mut s = self.clone();
        if s.phase != Phase::Running {
            return s;
        }
        let current = s.current.as_ref().expect("running member");
        let id = &current.member;
        if h.status != Status::Done {
            s.phase = if h.status == Status::Blocked {
                Phase::Blocked(format!("TEAM_AGENT_BLOCKED: {}", h.summary))
            } else {
                Phase::Failed(format!("TEAM_AGENT_FAILED: {}", h.summary))
            };
            return s;
        }
        let member = c.member(id).expect("validated member");
        let mut deliveries = h.next.clone();
        if current.kind == Some(Kind::Review) && !deliveries.iter().any(|n| n.kind == Kind::Rework)
        {
            s.reviews_due.remove(id);
        }
        if member.require_review {
            if deliveries.is_empty() {
                let edge = c
                    .edges
                    .iter()
                    .find(|e| e.from == *id && e.kind == Kind::Review)
                    .expect("validated reviewer");
                deliveries.push(super::handoff::Next {
                    to: edge.to.clone(),
                    kind: Kind::Review,
                    task: "Review the completed changes".into(),
                    files: vec![],
                });
            } else if deliveries.iter().any(|n| n.kind != Kind::Review) {
                s.phase = Phase::Failed("TEAM_REVIEW_REQUIRED: review bypassed".into());
                return s;
            }
        }
        let mut seen = BTreeSet::new();
        // If the last worker finished without a route, summarize at the
        // entry only when the graph explicitly provides that handoff.
        if deliveries.is_empty()
            && s.queue.is_empty()
            && s.reviews_due.is_empty()
            && c.edges
                .iter()
                .any(|e| &e.from == id && e.to == c.entry && e.kind == Kind::Handoff)
        {
            deliveries.push(super::handoff::Next {
                to: c.entry.clone(),
                kind: Kind::Handoff,
                task: "Summarize the completed work".into(),
                files: vec![],
            });
        }
        for n in deliveries {
            if !c
                .edges
                .iter()
                .any(|e| &e.from == id && e.to == n.to && e.kind == n.kind)
                || !seen.insert((n.kind, n.to.clone(), n.task.clone()))
            {
                s.phase = Phase::Failed("TEAM_ROUTE_INVALID: illegal or duplicate handoff".into());
                return s;
            }
            if member.require_review {
                s.reviews_due.insert(n.to.clone());
            }
            // One excess entry is sufficient to trigger the total limit.
            if s.queue.len() as u64 > u64::from(c.guards.max_handoffs - s.handoffs) {
                continue;
            }
            s.queue.push_back(Job {
                member: n.to,
                from: Some(id.clone()),
                kind: Some(n.kind),
                task: n.task,
                summary: h.summary.clone(),
                evidence: evidence.clone(),
                returned: false,
                return_reason: None,
            });
        }
        s.current = None;
        s.phase = if !s.queue.is_empty() {
            Phase::Ready
        } else if s.reviews_due.is_empty() {
            Phase::AwaitingConfirmation
        } else {
            Phase::Blocked("TEAM_REVIEW_REQUIRED: outstanding".into())
        };
        s
    }
}
