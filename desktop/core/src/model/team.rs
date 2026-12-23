//! The team's words: who is on it, and what a run did round by round, without the paths, ids and digests of the engine.

use crate::json::word;
use crate::tr;
use serde_json::Value;
use std::collections::BTreeMap;

pub fn say(key: &str) -> String {
    tr!(format!("collab-{}", key.to_lowercase()))
}
/// A refusal of the team, said in words; anything else already is.
pub fn error(text: &str) -> String {
    if !text.starts_with("TEAM_") {
        return text.into();
    }
    let code = text
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase()
        .replace('_', "-");
    let id = format!("collab-{code}");
    let said = tr!(id);
    if said == id {
        say("issue-invalid")
    } else {
        said
    }
}

pub fn get(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}
pub fn list(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
pub fn client(id: &str) -> &'static str {
    match id {
        "codex" => "Codex",
        "claude" => "Claude",
        _ => "Antigravity",
    }
}
pub fn role(member: &Value) -> String {
    match get(member, "role").as_str() {
        "Plan and summarize" => say("role-plan"),
        "Implement" => say("role-implement"),
        "Review" => say("role-review"),
        "Implement second task" => say("role-second"),
        s => error(s),
    }
}
pub fn name(member: &Value) -> String {
    let own = get(member, "name");
    if !own.is_empty() {
        return error(&own);
    }
    match get(member, "id").as_str() {
        id @ ("lead" | "implement" | "review" | "second") => say(&format!("name-{id}")),
        _ => Some(role(member))
            .filter(|r| !r.is_empty())
            .unwrap_or_else(|| say("member")),
    }
}
pub fn model(member: &Value) -> String {
    let m = get(member, "model");
    if m == "default" { say("default") } else { m }
}
pub fn issue(reason: &str) -> String {
    say(match reason {
        "read-only-client" => "read-only-reason",
        "empty" => "issue-empty",
        "no-writable-scope" => "issue-scope",
        "not-positive" => "issue-positive",
        "bad-pattern" => "issue-path",
        "unreachable" => "issue-unreachable",
        "unknown-member" => "issue-member",
        "no-writer" => "issue-writer",
        "bad-edge" => "issue-edge",
        "missing-review" => "issue-review",
        "bad-member-id" => "issue-member-id",
        "bad-version" => "issue-version",
        "worktree-required" => "issue-worktree",
        "confirmation-required" => "issue-confirmation",
        "bad-json" => "issue-file",
        "bad-field" => "issue-field",
        _ => "issue-invalid",
    })
}
/// The member an issue is about, from its path `members[2].role`.
pub fn issue_member(path: &str) -> Option<usize> {
    path.strip_prefix("members[")?
        .split(']')
        .next()?
        .parse()
        .ok()
}

/// What an agent wrote, without the paths of this computer, digests and ids, and with the engine's codes in words.
pub fn safe(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let wordy = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < c.len() {
        let before = i.checked_sub(1).map(|b| c[b]);
        let drive = c[i].is_ascii_alphabetic()
            && c.get(i + 1) == Some(&':')
            && matches!(c.get(i + 2), Some('\\' | '/'));
        let share = c[i] == '\\' && c.get(i + 1) == Some(&'\\');
        let root = c[i] == '/' && before.is_none_or(char::is_whitespace);
        let lead = if drive {
            3
        } else if share {
            2
        } else {
            1
        };
        if (drive || share || root) && c.get(i + lead).is_some_and(|n| !n.is_whitespace()) {
            while i < c.len() && !c[i].is_whitespace() {
                i += 1;
            }
            out += &say("hidden");
            continue;
        }
        if before.is_none_or(|b| !wordy(b)) && wordy(c[i]) {
            let run = |mut at: usize, ok: &dyn Fn(char) -> bool| {
                while at < c.len() && ok(c[at]) {
                    at += 1;
                }
                at
            };
            let hex = |ch: char| ch.is_ascii_hexdigit();
            // 8-4-4-4-12
            let mut at = i;
            let uuid = [8, 4, 4, 4, 12].iter().enumerate().all(|(n, len)| {
                if n > 0 {
                    if c.get(at) != Some(&'-') {
                        return false;
                    }
                    at += 1;
                }
                let end = run(at, &hex);
                let fits = end - at == *len;
                at = end;
                fits
            }) && c.get(at).is_none_or(|n| !wordy(*n));
            let end = run(i, &wordy);
            let one: String = c[i..end].iter().collect();
            if uuid {
                out += &say("hidden");
                i = at;
            } else if (32..=64).contains(&(end - i)) && one.chars().all(hex) {
                out += &say("hidden");
                i = end;
            } else if one.starts_with("TEAM_")
                && one.len() > 5
                && one.chars().all(|c| c == '_' || c.is_ascii_uppercase())
            {
                out += &error(&one);
                i = end;
            } else {
                out += &one;
                i = end;
            }
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// The files of a list that are written from the repository's root, one to a line.
pub fn files(v: Option<&Value>) -> String {
    list(v)
        .iter()
        .map(word)
        .filter(|f| !f.is_empty() && !f.starts_with(['/', '\\']) && !f.contains(':'))
        .map(|f| error(&f))
        .collect::<Vec<_>>()
        .join("\n")
}
/// A phase is a word, or a word with its reason.
pub fn phase(v: Option<&Value>) -> (String, String) {
    match v {
        Some(Value::Object(o)) => o.iter().next().map_or_else(Default::default, |(k, v)| {
            (k.clone(), error(v.as_str().unwrap_or("")))
        }),
        Some(Value::String(s)) => (s.clone(), String::new()),
        _ => Default::default(),
    }
}

/// One round of a run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Round {
    pub number: i64,
    pub title: String,
    pub active: bool,
    /// Each part's heading and words.
    pub parts: Vec<(String, String)>,
    pub usage: Option<(String, String)>,
    pub rejected: Option<String>,
    pub warnings: Vec<String>,
}

fn warning(e: &Value) -> String {
    let none = Value::Null;
    let body = e.get("body").unwrap_or(&none);
    let some = |s: String| if s.is_empty() { s } else { error(&s) };
    match get(e, "kind").as_str() {
        "originalCheckoutChanged" => say("directory-changed"),
        "dispatched" => match get(body, "returnReason").as_str() {
            "TEAM_PAIR_LIMIT" => say("pair-limit"),
            "" if body.get("returned") == Some(&Value::Bool(true)) => say("returned"),
            why => some(why.into()),
        },
        "memberBlocked" | "invalidHandoff" | "roundEnded" | "dispatchEnded" => {
            let code = [get(body, "code"), get(body, "reason")]
                .into_iter()
                .find(|c| !c.is_empty());
            code.map_or_else(|| phase(Some(body.get("phase").unwrap_or(body))).1, some)
        }
        "interrupted" => say("team-interrupted"),
        "discarded" if body.get("hadUncommittedChanges") == Some(&Value::Bool(true)) => {
            say("discard-dirty")
        }
        _ => String::new(),
    }
}

/// What was said before the first round, and the rounds in order. `brief` is what the run was asked.
pub fn rounds(run: &Value, brief: &str) -> (Vec<String>, Vec<Round>) {
    let mut groups: BTreeMap<i64, Vec<&Value>> = BTreeMap::new();
    let mut last = 0;
    for e in list(run.get("events")) {
        if let Some(n) = e
            .pointer("/body/round")
            .and_then(Value::as_i64)
            .filter(|n| *n > 0)
        {
            last = n;
        }
        groups.entry(last).or_default().push(e);
    }
    let current = run.get("round").and_then(Value::as_i64).unwrap_or(0);
    let running = phase(run.get("phase")).0 == "Running";
    let members = list(run.get("members"));
    let person = |id: &str| members.iter().find(|m| get(m, "id") == id);
    let named = |id: &str| person(id).map_or_else(|| say("member"), name);
    let mut before = Vec::new();
    let mut out = Vec::new();
    for (number, events) in &groups {
        let warnings = events
            .iter()
            .map(|e| warning(e))
            .filter(|w| !w.is_empty())
            .fold(Vec::new(), |mut all, w| {
                if !all.contains(&w) {
                    all.push(w);
                }
                all
            });
        if *number == 0 {
            before = warnings;
            continue;
        }
        let none = Value::Null;
        let body = |kind: &str| {
            events
                .iter()
                .find(|e| get(e, "kind") == kind)
                .and_then(|e| e.get("body"))
                .unwrap_or(&none)
        };
        let dispatched = body("dispatched");
        let id = [dispatched, body("memberBlocked"), body("roundEnded")]
            .iter()
            .map(|b| get(b, "member"))
            .find(|m| !m.is_empty())
            .unwrap_or_else(|| {
                if *number == current {
                    run.pointer("/current/member")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .into()
                } else {
                    String::new()
                }
            });
        let who = person(&id);
        let mut parts = Vec::new();
        let mut add = |label: &str, words: String| {
            if !words.trim().is_empty() {
                parts.push((say(label), words));
            }
        };
        let mut task = if get(dispatched, "returnReason") == "TEAM_PAIR_LIMIT" {
            say("round-return-task")
        } else {
            get(dispatched, "task")
        };
        if task.trim().is_empty() {
            task = if *number == 1 && !brief.is_empty() {
                brief.into()
            } else {
                who.map(role).unwrap_or_default()
            };
        }
        add("round-task", safe(&task));

        let join = |words: [String; 3]| {
            words
                .into_iter()
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        };
        let receipt = body("handoff").get("receipt").unwrap_or(&none);
        let mut given: Vec<String> = list(receipt.get("next"))
            .iter()
            .map(|n| {
                join([
                    named(&get(n, "to")),
                    say(&get(n, "kind")),
                    safe(&get(n, "task")),
                ])
            })
            .collect();
        let next = groups
            .get(&(number + 1))
            .and_then(|all| all.iter().find(|e| get(e, "kind") == "dispatched"))
            .and_then(|e| e.get("body"));
        if let Some(n) = next
            .filter(|n| given.is_empty() && get(n, "from") == id && !get(n, "member").is_empty())
        {
            let (kind, why) = (get(n, "kind"), get(n, "returnReason"));
            let kind = if kind.is_empty() { kind } else { say(&kind) };
            given.push(join([
                named(&get(n, "member")),
                kind,
                if why.is_empty() {
                    safe(&get(n, "task"))
                } else {
                    error(&why)
                },
            ]));
        }
        let summary = safe(&get(receipt, "summary"));
        if given.is_empty() {
            add("round-result", summary);
        } else {
            if !summary.is_empty() {
                given.push(summary);
            }
            add("round-handoff", given.join("\n"));
        }
        let accepted = body("roundAccepted");
        add("accepted", files(accepted.get("files")));
        let rejected = accepted
            .get("rejected")
            .filter(|r| r.is_object())
            .map(|r| files(r.get("paths")));
        let used = events
            .iter()
            .rev()
            .find(|e| get(e, "kind") == "usage")
            .and_then(|e| e.get("body"));
        let counts = used.and_then(|b| {
            b.get("roundUsage")
                .filter(|u| !u.is_null())
                .or_else(|| b.get("usage"))
        });
        let usage = counts
            .map(|c| (get(c, "short"), get(c, "text")))
            .filter(|u| !u.0.is_empty());
        let agent = who.map_or_else(|| say("unknown"), |m| client(&get(m, "client")).into());
        out.push(Round {
            number: *number,
            title: tr!(
                "collab-round-title",
                number = *number,
                name = who.map_or_else(|| say("member"), name),
                agent = agent
            ),
            active: running && *number == current,
            parts,
            usage,
            rejected,
            warnings,
        });
    }
    (before, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nothing_of_this_computer_shows() {
        crate::tr::set("en");
        let hidden = say("hidden");
        for (said, shown) in [
            ("see /home/a/b.rs now", format!("see {hidden} now")),
            ("src/lib.rs and a/b", "src/lib.rs and a/b".into()),
            ("at C:\\x\\y.txt", format!("at {hidden}")),
            ("0123456789abcdef0123456789abcdef!", format!("{hidden}!")),
            (
                "id 01234567-89ab-cdef-0123-456789abcdef.",
                format!("id {hidden}."),
            ),
            ("TEAM_STOPPED", say("team-stopped")),
            ("改 / 删", "改 / 删".into()),
        ] {
            assert_eq!(safe(said), shown);
        }
    }

    #[test]
    fn a_run_is_read_round_by_round() {
        crate::tr::set("en");
        let run = json!({
            "phase": "Running", "round": 2, "current": { "member": "b" },
            "members": [{ "id": "a", "name": "Ann", "client": "codex" }, { "id": "b", "name": "Ben", "client": "claude" }],
            "events": [
                { "kind": "originalCheckoutChanged" },
                { "kind": "dispatched", "body": { "round": 1, "member": "a", "task": "" } },
                { "kind": "handoff", "body": { "round": 1, "receipt": { "summary": "done", "next": [{ "to": "b", "kind": "review", "task": "look" }] } } },
                { "kind": "roundAccepted", "body": { "round": 1, "files": ["src/a.rs", "/etc/passwd"], "rejected": { "paths": ["b.rs"] } } },
                { "kind": "usage", "body": { "round": 1, "usage": { "short": "3 steps", "text": "long" } } },
                { "kind": "dispatched", "body": { "round": 2, "member": "b", "returnReason": "TEAM_PAIR_LIMIT" } },
            ],
        });
        let (before, rounds) = rounds(&run, "make it");
        assert_eq!(before, [say("directory-changed")]);
        assert_eq!(rounds.len(), 2);
        assert_eq!(rounds[0].parts[0].1, "make it");
        assert_eq!(
            rounds[0].parts[1].1,
            format!("Ben · {} · look\ndone", say("review"))
        );
        assert_eq!(rounds[0].parts[2].1, "src/a.rs");
        assert_eq!(rounds[0].rejected.as_deref(), Some("b.rs"));
        assert!(!rounds[0].active && rounds[1].active);
        assert_eq!(rounds[1].warnings, [say("pair-limit")]);
    }
}
