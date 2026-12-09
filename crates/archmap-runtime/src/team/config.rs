use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Client {
    Codex,
    Claude,
    Antigravity,
}
impl Client {
    pub(super) fn default_model(self) -> &'static str {
        match self {
            Self::Codex => "default",
            Self::Claude => "claude-opus-5-5",
            Self::Antigravity => "gemini-4-neon-high",
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Ro,
    Ws,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Assign,
    Handoff,
    Review,
    Rework,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Member {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub role: String,
    pub client: Client,
    pub model: String,
    pub effort: String,
    pub permission: Permission,
    pub allow: Vec<String>,
    pub deny: Vec<String>,
    pub include_diff: bool,
    pub resume_rework: bool,
    pub require_review: bool,
    pub max_seconds: u32,
    pub max_actions: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: String,
    pub kind: Kind,
    pub to: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Guards {
    pub worktree: bool,
    pub confirm_merge: bool,
    pub max_handoffs: u32,
    pub max_pair: u32,
    pub max_seconds: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    pub entry: String,
    pub members: Vec<Member>,
    pub edges: Vec<Edge>,
    pub guards: Guards,
}

fn valid_rule(rule: &str) -> bool {
    !rule.contains(['\\', ':', '\0', '<', '>', '|', '"'])
        && rule.split('/').all(|s| {
            !s.is_empty()
                && s != "."
                && s != ".."
                && !s.eq_ignore_ascii_case(".git")
                && !s.ends_with([' ', '.'])
                && (!s.contains("**") || s == "**")
        })
}

// Shell-style component patterns. ** matches zero or more complete components.
fn component(pattern: &str, name: &str) -> bool {
    let name: Vec<_> = name.chars().collect();
    let mut row = vec![false; name.len() + 1];
    row[0] = true;
    for ch in pattern.chars() {
        if ch == '*' {
            for i in 1..row.len() {
                row[i] |= row[i - 1];
            }
        } else {
            for i in (1..row.len()).rev() {
                row[i] = row[i - 1] && (ch == '?' || ch == name[i - 1]);
            }
            row[0] = false;
        }
    }
    row[name.len()]
}
fn matches(rule: &str, path: &str) -> bool {
    let fold = |s: &str| {
        if cfg!(windows) {
            s.to_lowercase()
        } else {
            s.to_owned()
        }
    };
    let path = fold(path);
    let names: Vec<_> = path.split('/').collect();
    let mut row = vec![false; names.len() + 1];
    row[0] = true;
    for part in fold(rule).split('/') {
        if part == "**" {
            for i in 1..row.len() {
                row[i] |= row[i - 1];
            }
        } else {
            for i in (1..row.len()).rev() {
                row[i] = row[i - 1] && component(part, names[i - 1]);
            }
            row[0] = false;
        }
    }
    row[names.len()]
}
impl Member {
    pub fn permits(&self, path: &str) -> bool {
        self.permission == Permission::Ws
            && self.client == Client::Codex
            && valid_rule(path)
            && !path.contains(['*', '?'])
            && self.allow.iter().any(|r| matches(r, path))
            && !self.deny.iter().any(|r| matches(r, path))
    }
}

/// Stable field diagnostics for the window; the CLI keeps the original human-readable error.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ConfigIssue {
    pub code: &'static str,
    pub reason: &'static str,
    pub path: String,
    #[serde(skip)]
    pub explanation: String,
}
impl ConfigIssue {
    fn new(path: impl Into<String>, reason: &'static str, explanation: impl Into<String>) -> Self {
        Self {
            code: "TEAM_CONFIG_INVALID",
            reason,
            path: path.into(),
            explanation: explanation.into(),
        }
    }
}
impl std::fmt::Display for ConfigIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}: {}", self.code, self.path, self.explanation)
    }
}

impl Config {
    pub fn member(&self, id: &str) -> Option<&Member> {
        self.members.iter().find(|m| m.id == id)
    }
    pub fn validate(&self) -> Result<(), String> {
        self.validate_fields().map_err(|issue| issue.to_string())
    }
    fn validate_fields(&self) -> Result<(), ConfigIssue> {
        if self.version != 1 {
            return Err(ConfigIssue::new("version", "bad-version", "expected 1"));
        }
        if !self.guards.worktree {
            return Err(ConfigIssue::new(
                "guards.worktree",
                "worktree-required",
                "isolated worktrees are mandatory",
            ));
        }
        if !self.guards.confirm_merge {
            return Err(ConfigIssue::new(
                "guards.confirmMerge",
                "confirmation-required",
                "human confirmation is mandatory",
            ));
        }
        for (key, n) in [
            ("maxSeconds", self.guards.max_seconds),
            ("maxPair", self.guards.max_pair),
            ("maxHandoffs", self.guards.max_handoffs),
        ] {
            if n == 0 {
                return Err(ConfigIssue::new(
                    format!("guards.{key}"),
                    "not-positive",
                    "must be positive",
                ));
            }
        }
        let mut ids = BTreeSet::new();
        for (i, m) in self.members.iter().enumerate() {
            let err =
                |key, reason, why| ConfigIssue::new(format!("members[{i}].{key}"), reason, why);
            if m.id.is_empty()
                || !m
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
                || !ids.insert(&m.id)
            {
                return Err(err("id", "bad-member-id", "expected unique identifier"));
            }
            for (key, s) in [
                ("role", &m.role),
                ("model", &m.model),
                ("effort", &m.effort),
            ] {
                if s.trim().is_empty() {
                    return Err(err(key, "empty", "empty value"));
                }
            }
            if m.permission == Permission::Ws {
                if m.client != Client::Codex {
                    return Err(err("permission", "read-only-client", "only Codex supports ws; Claude and Antigravity require host-supplied read-only materials"));
                }
                if m.allow.is_empty()
                    || m.allow.iter().all(|r| {
                        m.deny.iter().any(|d| {
                            d == "**"
                                || d == r
                                || (!r.contains(['*', '?']) && matches(d, r))
                                || d.strip_suffix("/**").is_some_and(|dir| {
                                    !dir.contains(['*', '?'])
                                        && r.strip_prefix(dir)
                                            .is_some_and(|rest| rest.starts_with('/'))
                                })
                        })
                    })
                {
                    return Err(err("allow", "no-writable-scope", "no writable scope"));
                }
            }
            for (key, rules) in [("allow", &m.allow), ("deny", &m.deny)] {
                for (j, rule) in rules.iter().enumerate() {
                    if !valid_rule(rule) {
                        return Err(ConfigIssue::new(
                            format!("members[{i}].{key}[{j}]"),
                            "bad-pattern",
                            "invalid repository-relative pattern",
                        ));
                    }
                }
            }
            if m.max_seconds == 0 {
                return Err(err("maxSeconds", "not-positive", "must be positive"));
            }
            if m.max_tokens == Some(0) {
                return Err(err("maxTokens", "not-positive", "must be positive"));
            }
            if m.max_actions == Some(0) {
                return Err(err("maxActions", "not-positive", "must be positive"));
            }
            if m.require_review
                && !self
                    .edges
                    .iter()
                    .any(|e| e.from == m.id && e.kind == Kind::Review)
            {
                return Err(err(
                    "requireReview",
                    "missing-review",
                    "missing review edge",
                ));
            }
        }
        if !ids.contains(&self.entry) {
            return Err(ConfigIssue::new(
                "entry",
                "unknown-member",
                "unknown member",
            ));
        }
        let mut edges = BTreeSet::new();
        for (i, e) in self.edges.iter().enumerate() {
            for (key, id) in [("from", &e.from), ("to", &e.to)] {
                if !ids.contains(id) {
                    return Err(ConfigIssue::new(
                        format!("edges[{i}].{key}"),
                        "unknown-member",
                        "unknown member",
                    ));
                }
            }
            if e.from == e.to || !edges.insert(e) {
                return Err(ConfigIssue::new(
                    format!("edges[{i}]"),
                    "bad-edge",
                    "self or duplicate edge",
                ));
            }
        }
        let mut seen = BTreeSet::from([&self.entry]);
        loop {
            let before = seen.len();
            for e in &self.edges {
                if seen.contains(&e.from) {
                    seen.insert(&e.to);
                }
            }
            if seen.len() == before {
                break;
            }
        }
        if let Some(i) = self.members.iter().position(|m| !seen.contains(&m.id)) {
            return Err(ConfigIssue::new(
                format!("members[{i}].id"),
                "unreachable",
                "unreachable from entry",
            ));
        }
        if !self.members.iter().any(|m| m.permission == Permission::Ws) {
            return Err(ConfigIssue::new(
                "entry",
                "no-writer",
                "no reachable writable member",
            ));
        }
        Ok(())
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::parse_checked(bytes).map_err(|issue| issue.to_string())
    }
    pub fn parse_checked(bytes: &[u8]) -> Result<Self, ConfigIssue> {
        let config = Self::decode(bytes)?;
        config.validate_fields()?;
        Ok(config)
    }
    fn decode(bytes: &[u8]) -> Result<Self, ConfigIssue> {
        use serde_json::{from_value, Value};
        let v: Value = serde_json::from_slice(bytes)
            .map_err(|e| ConfigIssue::new("config", "bad-json", e.to_string()))?;
        // Give structural errors their array index as well as the offending key.
        fn field<T: serde::de::DeserializeOwned>(
            obj: &Value,
            key: &str,
            path: &str,
        ) -> Result<T, ConfigIssue> {
            from_value(obj.get(key).cloned().unwrap_or(Value::Null))
                .map_err(|e| ConfigIssue::new(format!("{path}{key}"), "bad-field", e.to_string()))
        }
        for (i, m) in field::<Vec<Value>>(&v, "members", "")?.iter().enumerate() {
            let p = format!("members[{i}].");
            for k in ["id", "role", "model", "effort"] {
                field::<String>(m, k, &p)?;
            }
            field::<Client>(m, "client", &p)?;
            field::<Permission>(m, "permission", &p)?;
            for k in ["allow", "deny"] {
                for (j, r) in field::<Vec<Value>>(m, k, &p)?.iter().enumerate() {
                    if !r.is_string() {
                        return Err(ConfigIssue::new(
                            format!("{p}{k}[{j}]"),
                            "bad-field",
                            "expected string",
                        ));
                    }
                }
            }
            for k in ["requireReview", "includeDiff", "resumeRework"] {
                field::<bool>(m, k, &p)?;
            }
            field::<u32>(m, "maxSeconds", &p)?;
            field::<Option<u32>>(m, "maxActions", &p)?;
            field::<Option<u64>>(m, "maxTokens", &p)?;
            from_value::<Member>(m.clone()).map_err(|e| {
                ConfigIssue::new(format!("members[{i}]"), "bad-field", e.to_string())
            })?;
        }
        for (i, e) in field::<Vec<Value>>(&v, "edges", "")?.iter().enumerate() {
            let p = format!("edges[{i}].");
            field::<Kind>(e, "kind", &p)?;
            for k in ["from", "to"] {
                field::<String>(e, k, &p)?;
            }
            from_value::<Edge>(e.clone()).map_err(|err| {
                ConfigIssue::new(format!("edges[{i}]"), "bad-field", err.to_string())
            })?;
        }
        let g = &v["guards"];
        for k in ["worktree", "confirmMerge"] {
            field::<bool>(g, k, "guards.")?;
        }
        for k in ["maxSeconds", "maxHandoffs", "maxPair"] {
            field::<u32>(g, k, "guards.")?;
        }
        field::<Guards>(&v, "guards", "")?;
        field::<String>(&v, "entry", "")?;
        field::<u32>(&v, "version", "")?;
        serde_json::from_slice(bytes)
            .map_err(|e| ConfigIssue::new("config", "bad-field", e.to_string()))
    }
}
