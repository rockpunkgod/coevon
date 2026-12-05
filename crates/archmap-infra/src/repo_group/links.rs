//! How the repositories of a group connect, inferred from names their code uses. Each repository's scan already
//! recognises what it offers and what it uses: HTTP routes it serves and URLs it calls, topics and channels it writes
//! and reads (publish/subscribe, Electron IPC, events). Here the two sides are matched across repositories by name,
//! with route paths written one way (`/orders/{id}`, `/orders/:id`, `/orders/42` and `f"http://svc/orders/{i}"` are
//! all `/orders/{}`). A name offered by more than one repository is not drawn as certain: it says "maybe".
use crate::scanner::Scan;
use regex::Regex;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::LazyLock,
};

/// Which side of a connection a name is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// Serves a route, writes a topic or channel.
    Gives,
    /// Calls a route, reads a topic or channel.
    Takes,
}

/// A name a repository's code uses for a connection, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    /// "网络接口" or "消息".
    pub kind: &'static str,
    /// What both sides must write the same: a route path in one form, or a topic or channel name.
    pub key: String,
    pub side: Side,
    pub file: String,
    pub line: u64,
}

/// The first quoted path or URL on a line of code: the route a decorator or router call names, or the address a call
/// fetches. The scanner records where these are; the path itself is read here.
fn quoted_path(line: &str) -> Option<String> {
    static QUOTED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"f?["'`]((?:/|https?://)[^"'`]*)["'`]"#).unwrap());
    QUOTED
        .captures(line)
        .and_then(|c| route_key(c.get(1)?.as_str()))
}

/// The names a repository's scan found, files relative to the repository with forward slashes. The lines are read from
/// the repository, once per file.
pub fn names(scan: &Scan, repo: &Path) -> Vec<Name> {
    let slash = |s: &str| s.replace('\\', "/");
    let mut files: HashMap<String, Vec<String>> = HashMap::new();
    let mut at = |file: &str, line: usize| -> Option<String> {
        let lines = files.entry(file.to_owned()).or_insert_with(|| {
            std::fs::read_to_string(repo.join(file))
                .map(|t| t.lines().map(str::to_owned).collect())
                .unwrap_or_default()
        });
        lines.get(line.checked_sub(1)?).and_then(|l| quoted_path(l))
    };
    let mut out = Vec::new();
    for (file, line, _, why) in scan.groups.get("宿主扩展点").into_iter().flatten() {
        if why.starts_with("HTTP 接口") {
            if let Some(key) = at(file, *line) {
                out.push(Name {
                    kind: "网络接口",
                    key,
                    side: Side::Gives,
                    file: slash(file),
                    line: *line as u64,
                });
            }
        }
    }
    for ((kind, _), uses) in &scan.interfaces {
        if kind != "外部 HTTP" {
            continue;
        }
        for (_, file, line) in uses {
            let Some(key) = at(file, *line) else { continue };
            out.push(Name {
                kind: "网络接口",
                key,
                side: Side::Takes,
                file: slash(file),
                line: *line as u64,
            });
        }
    }
    for (name, uses) in &scan.handoffs {
        for (verb, _, file, line, _) in uses {
            let side = match verb.as_str() {
                "写" => Side::Gives,
                "读" => Side::Takes,
                _ => continue,
            };
            out.push(Name {
                kind: "消息",
                key: name.clone(),
                side,
                file: slash(file),
                line: *line as u64,
            });
        }
    }
    out
}

/// A route path written one way: no scheme, host, query or trailing slash; every parameter (`{id}`, `:id`, `<int:id>`,
/// `${id}`, a number) is `{}`. None when it is not a path (a bare name, a template with nothing fixed).
pub fn route_key(text: &str) -> Option<String> {
    let mut t = text.trim();
    for prefix in ["f\"", "f'", "`", "\"", "'"] {
        t = t.strip_prefix(prefix).unwrap_or(t);
    }
    let t = t.trim_end_matches(['"', '\'', '`']);
    let path = match t.find("://") {
        Some(at) => {
            let rest = &t[at + 3..];
            &rest[rest.find('/')?..]
        }
        None => t,
    };
    let path = path.split(['?', '#']).next().unwrap_or("");
    if !path.starts_with('/') {
        return None;
    }
    let parts: Vec<String> = path
        .split('/')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let param = (p.starts_with('{') && p.ends_with('}'))
                || p.starts_with(':')
                || (p.starts_with('<') && p.ends_with('>'))
                || (p.starts_with("${") && p.ends_with('}'))
                || p.chars().all(|c| c.is_ascii_digit());
            if param {
                "{}".to_owned()
            } else {
                p.to_ascii_lowercase()
            }
        })
        .collect();
    if parts.iter().all(|p| p == "{}") {
        return None;
    }
    Some(format!("/{}", parts.join("/")))
}

/// One end of a connection: a repository, and the file and line in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct End {
    pub repo: String,
    pub file: String,
    pub line: u64,
}

/// A connection between two repositories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub kind: &'static str,
    pub key: String,
    /// The side that serves or writes.
    pub from: End,
    /// The side that calls or reads.
    pub to: End,
    /// False when more than one repository offers this name, so which one is meant is not known.
    pub sure: bool,
}

/// The connections between repositories: each name offered in one repository and used in another. Within a repository
/// its own map already shows how its parts connect. One link per pair of repositories and name, at the first place
/// each side uses it.
pub fn links(repos: &[(String, Vec<Name>)]) -> Vec<Link> {
    // By kind and name: who offers it and who uses it, first place in each repository.
    type Places<'a> = BTreeMap<&'a str, &'a Name>;
    let mut found: BTreeMap<(&str, &str), (Places, Places)> = BTreeMap::new();
    for (repo, names) in repos {
        for name in names {
            let sides = found.entry((name.kind, name.key.as_str())).or_default();
            let side = if name.side == Side::Gives {
                &mut sides.0
            } else {
                &mut sides.1
            };
            side.entry(repo.as_str()).or_insert(name);
        }
    }
    let mut out = Vec::new();
    for ((kind, key), (gives, takes)) in found {
        let sure = gives.len() == 1;
        for (from_repo, from) in &gives {
            for (to_repo, to) in &takes {
                if from_repo == to_repo {
                    continue;
                }
                out.push(Link {
                    kind,
                    key: key.to_owned(),
                    from: End {
                        repo: (*from_repo).to_owned(),
                        file: from.file.clone(),
                        line: from.line,
                    },
                    to: End {
                        repo: (*to_repo).to_owned(),
                        file: to.file.clone(),
                        line: to.line,
                    },
                    sure,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_is_read_from_the_line_the_scanner_found() {
        assert_eq!(
            quoted_path(r#"@app.get("/refunds/{refund_id}")"#).as_deref(),
            Some("/refunds/{}")
        );
        assert_eq!(
            quoted_path("  return fetch(`/refunds/${id}`);").as_deref(),
            Some("/refunds/{}")
        );
        assert_eq!(
            quoted_path(r#"requests.get(f"http://svc/api/items/{i}")"#).as_deref(),
            Some("/api/items/{}")
        );
        assert_eq!(
            quoted_path(r#"router.post('/orders', handler)"#).as_deref(),
            Some("/orders")
        );
        assert_eq!(quoted_path("x = 1"), None);
    }

    #[test]
    fn route_paths_are_written_one_way() {
        for (text, key) in [
            ("/orders/{id}", Some("/orders/{}")),
            ("/orders/:id/", Some("/orders/{}")),
            ("/orders/<int:id>", Some("/orders/{}")),
            ("f\"http://svc/orders/{i}\"", Some("/orders/{}")),
            ("`/api/orders/${id}?full=1`", Some("/api/orders/{}")),
            (
                "https://example.invalid/API/Orders/42",
                Some("/api/orders/{}"),
            ),
            ("/{id}", None),
            ("orders", None),
            ("https://example.invalid", None),
        ] {
            assert_eq!(route_key(text).as_deref(), key, "{text}");
        }
    }

    fn name(kind: &'static str, key: &str, side: Side, file: &str) -> Name {
        Name {
            kind,
            key: key.into(),
            side,
            file: file.into(),
            line: 1,
        }
    }

    #[test]
    fn names_offered_in_one_repository_and_used_in_another_connect() {
        let repos = vec![
            (
                "service".to_owned(),
                vec![
                    name("网络接口", "/refunds/{}", Side::Gives, "api.py"),
                    name("网络接口", "/health", Side::Gives, "api.py"),
                    name("消息", "orders", Side::Gives, "pub.py"),
                    // Its own use of its own route is not a connection between repositories.
                    name("网络接口", "/refunds/{}", Side::Takes, "selftest.py"),
                ],
            ),
            (
                "web".to_owned(),
                vec![
                    name("网络接口", "/refunds/{}", Side::Takes, "page.ts"),
                    name("网络接口", "/nowhere", Side::Takes, "page.ts"),
                    name("消息", "orders", Side::Takes, "listen.ts"),
                ],
            ),
            (
                "mock".to_owned(),
                vec![name("消息", "orders", Side::Gives, "fake.py")],
            ),
        ];
        let found = links(&repos);
        let refunds: Vec<_> = found.iter().filter(|l| l.key == "/refunds/{}").collect();
        assert_eq!(refunds.len(), 1);
        assert_eq!(
            (refunds[0].from.repo.as_str(), refunds[0].to.repo.as_str()),
            ("service", "web")
        );
        assert!(refunds[0].sure);
        // Two repositories write "orders": each link says it is only maybe the one.
        let orders: Vec<_> = found.iter().filter(|l| l.key == "orders").collect();
        assert_eq!(orders.len(), 2);
        assert!(orders.iter().all(|l| !l.sure && l.to.repo == "web"));
        assert!(!found
            .iter()
            .any(|l| l.key == "/nowhere" || l.key == "/health"));
    }
}
