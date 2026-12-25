//! An opt-in local snapshot for short queries. Only explicit indexing writes
//! here. An index never expands what a client can read or edit.
mod symbols;

use super::{local_name, signals::scan, MapDocument, Workspace};
use crate::{activity, git, map_code, map_edit, scope};
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

const MAX_FILES: usize = 5000;
const MAX_BYTES: usize = 96 * 1024 * 1024;
const MAX_FILE: u64 = 2 * 1024 * 1024;
const MAX_ROWS: usize = 500;
const MAX_CHECKS: usize = 64;
/// Reserve half of the file checks for endpoints on the requested page.
pub const PAGE_ROWS: usize = MAX_CHECKS / 2;
const INDEX_FILE: &str = "hints-v3.sqlite";

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Bind by both map and checkout. Two worktrees using the same external
/// map must not share a snapshot or a selected edit scope.
pub fn local_file(
    ws: &Workspace,
    map: &Path,
    root: Option<&Path>,
    name: &str,
) -> Result<PathBuf, String> {
    if !matches!(
        name,
        INDEX_FILE | "selection.json" | "blocked.jsonl" | "finish.json" | "finish-state.json"
    ) {
        return Err("invalid local file".into());
    }
    let key = map_edit::revision(map, ws.repo.to_str().ok_or("UTF-8 repo")?.as_bytes())?;
    let file = activity::root(root)?.join("quick").join(key).join(name);
    if activity::inside(&activity::resolved(&file)?, &ws.repo)
        || fs::symlink_metadata(&file).is_ok_and(|m| scope::is_link(&m))
    {
        return Err("本地索引和授权文件必须保存在项目外".into());
    }
    Ok(file)
}

#[derive(Default, Serialize)]
pub struct Stats {
    pub files: usize,
    pub parsed: usize,
    pub reused: usize,
    pub removed: usize,
    pub skipped: usize,
    pub partial: usize,
    pub links: usize,
}

fn supported(file: &str) -> bool {
    scope::plain_relative(file)
        && file
            .rsplit_once('.')
            .is_some_and(|(_, ext)| scan::language(ext).is_some())
}

fn files(doc: &MapDocument, ws: &Workspace, stats: &mut Stats) -> Result<Vec<String>, String> {
    let mapped: BTreeSet<String> = doc
        .nodes()
        .flat_map(|n| &n.code)
        .chain(doc.modules.iter().flat_map(|m| &m.code))
        .filter_map(|a| local_name(a))
        .filter(|f| supported(f))
        .collect();
    let mut more: BTreeSet<String> = doc
        .extra
        .get("guideSources")
        .and_then(|v| v["files"].as_array())
        .into_iter()
        .flatten()
        .take(2000)
        .filter_map(Value::as_str)
        .filter(|f| supported(f))
        .map(str::to_owned)
        .collect();
    if ws.repo.join(".git").exists() {
        let tracked = git::run(&ws.source, &["ls-files", "-z", "--cached"])?;
        more.extend(
            tracked
                .split(|&b| b == 0)
                .filter_map(|f| std::str::from_utf8(f).ok())
                .filter(|f| {
                    supported(f)
                        && !f.split('/').any(|s| {
                            matches!(
                                s,
                                "node_modules"
                                    | "vendor"
                                    | "dist"
                                    | "target"
                                    | "__pycache__"
                                    | "venv"
                            )
                        })
                })
                .map(str::to_owned),
        );
    }
    more.retain(|s| !mapped.contains(s));
    stats.skipped += (mapped.len() + more.len()).saturating_sub(MAX_FILES);
    let root = map_code::root_of(ws);
    Ok(mapped
        .into_iter()
        .chain(more)
        .take(MAX_FILES)
        .map(|f| map_code::in_repo(&root, &f))
        .collect())
}

fn source(ws: &Workspace, file: &str) -> Option<(String, Vec<u8>)> {
    let mut text = String::new();
    scope::open_plain(&ws.repo, file)
        .ok()?
        .take(MAX_FILE + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > MAX_FILE || text.contains('\0') {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(ws.source.as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(text.as_bytes());
    let digest = hash.finalize().to_vec();
    Some((text, digest))
}

/// Read a consistent generation of syntax hints. Reuse only byte-identical
/// inputs, including when a checkout changes content but restores timestamps.
pub fn refresh(
    doc: &MapDocument,
    ws: &Workspace,
    map: &Path,
    bytes: &[u8],
) -> Result<Stats, String> {
    map_edit::check_scope(map, Some(&ws.repo))?;
    if !ws.source.starts_with(&ws.repo) {
        return Err("WORKSPACE_MISMATCH".into());
    }
    let path = local_file(ws, map, None, INDEX_FILE)?;
    fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
    let mut db = Connection::open(&path).map_err(err)?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(err)?;
    tx.execute_batch("
        CREATE TABLE IF NOT EXISTS meta(revision TEXT,limited INTEGER);
        CREATE TABLE IF NOT EXISTS file(path TEXT PRIMARY KEY, digest BLOB, partial INTEGER, web BLOB);
        CREATE TABLE IF NOT EXISTS site(path TEXT, symbol TEXT, line INTEGER, last INTEGER, kind TEXT);
        CREATE INDEX IF NOT EXISTS by_name ON site(symbol,kind);
        CREATE INDEX IF NOT EXISTS by_path ON site(path);
        CREATE TABLE IF NOT EXISTS link(src TEXT, dst TEXT, line INTEGER, target INTEGER, kind TEXT, label TEXT);
        CREATE INDEX IF NOT EXISTS by_src ON link(src);
        CREATE INDEX IF NOT EXISTS by_dst ON link(dst);
    ").map_err(err)?;
    let mut old: BTreeMap<String, (Vec<u8>, bool)> = tx
        .prepare("SELECT path,digest,partial FROM file")
        .map_err(err)?
        .query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut stats = Stats::default();
    let files = files(doc, ws, &mut stats)?;
    let mut remaining = MAX_BYTES;

    let root = map_code::root_of(ws);
    {
        let mut insert = tx
            .prepare("INSERT INTO site VALUES(?,?,?,?,?)")
            .map_err(err)?;
        for batch in files.chunks(16) {
            if remaining == 0 {
                stats.skipped += batch.len();
                continue;
            }
            let reads = crate::parallel::parse(batch, |f| source(ws, f));
            let mut pending = vec![];
            for (file, read) in batch.iter().zip(reads) {
                let Some((text, digest)) = read.filter(|(s, _)| s.len() <= remaining) else {
                    stats.skipped += 1;
                    continue;
                };
                remaining -= text.len();
                if let Some((hash, partial)) = old.remove(file) {
                    if hash == digest {
                        stats.reused += 1;
                        stats.partial += usize::from(partial);
                        continue;
                    }
                    tx.execute("DELETE FROM site WHERE path=?", [file])
                        .map_err(err)?;
                    tx.execute("DELETE FROM file WHERE path=?", [file])
                        .map_err(err)?;
                }
                pending.push((file, text, digest));
            }
            let parsed = crate::parallel::parse(&pending, |(f, src, _)| {
                symbols::parse(&map_code::in_map(&root, f), src)
            });
            for ((file, _, digest), parsed) in pending.into_iter().zip(parsed) {
                let Some(parsed) = parsed else {
                    stats.skipped += 1;
                    continue;
                };
                tx.execute(
                    "INSERT INTO file VALUES(?,?,?,?)",
                    params![
                        file,
                        digest,
                        parsed.partial,
                        parsed
                            .web
                            .as_ref()
                            .map(serde_json::to_vec)
                            .transpose()
                            .map_err(err)?
                    ],
                )
                .map_err(err)?;
                for (name, start, end, kind) in parsed.sites {
                    insert
                        .execute(params![file, name, start, end, kind])
                        .map_err(err)?;
                }
                stats.parsed += 1;
                stats.partial += usize::from(parsed.partial);
            }
        }
    }
    for gone in old.keys() {
        tx.execute("DELETE FROM site WHERE path=?", [gone])
            .map_err(err)?;
        tx.execute("DELETE FROM file WHERE path=?", [gone])
            .map_err(err)?;
    }
    stats.removed = old.len();
    stats.files = stats.parsed + stats.reused;
    let revision = map_edit::revision(map, bytes)?;
    tx.execute("DELETE FROM link", []).map_err(err)?;
    let mut web = BTreeMap::new();
    {
        let mut query = tx
            .prepare("SELECT path, web FROM file WHERE web IS NOT NULL")
            .map_err(err)?;
        let mut rows = query.query([]).map_err(err)?;
        while let Some(row) = rows.next().map_err(err)? {
            let file: String = row.get(0).map_err(err)?;
            let body: Vec<u8> = row.get(1).map_err(err)?;
            web.insert(
                map_code::in_map(&root, &file),
                serde_json::from_slice(&body).map_err(err)?,
            );
        }
    }
    if !web.is_empty() {
        let (links, limited) = super::web::indexed_links(&ws.source, web);
        stats.partial += usize::from(limited);
        let mut insert = tx
            .prepare("INSERT INTO link VALUES(?,?,?,?,?,?)")
            .map_err(err)?;
        for edge in links {
            stats.links += insert
                .execute(params![
                    map_code::in_repo(&root, &edge.file),
                    map_code::in_repo(&root, &edge.target_file),
                    edge.line,
                    edge.target_line,
                    edge.kind,
                    edge.label
                ])
                .map_err(err)?;
        }
    }
    tx.execute("DELETE FROM meta", []).map_err(err)?;
    tx.execute(
        "INSERT INTO meta VALUES(?,?)",
        params![revision, stats.skipped + stats.partial > 0],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(stats)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    pub file: String,
    pub line: usize,
    pub last: usize,
    pub kind: String,
    pub label: String,
}

#[derive(Default)]
pub struct Hints {
    pub active: bool,
    pub partial: bool,
    pub stale: bool,
    pub file: Option<String>,
    pub total_defs: usize,
    /// A window on an ambiguous symbol. A changed file keeps its place in
    /// the cursor but must not expose old line numbers or a scope badge.
    pub choices: Option<Vec<Option<Hit>>>,
    pub defs: BTreeSet<Hit>,
    /// Unverified destinations. Sort and page them first, then check the
    /// visible files against this same read transaction before display.
    pub related: BTreeSet<Hit>,
}

pub struct Reader<'a> {
    db: Connection,
    ws: &'a Workspace,
    checked: BTreeMap<String, bool>,
    result: Hints,
}

impl Reader<'_> {
    pub fn hints(&self) -> &Hints {
        &self.result
    }

    // Verify a bounded batch in parallel for popular helpers. The SQLite
    // snapshot stays on this thread. Only plain file reads go to workers.
    pub fn verify<'a>(&mut self, files: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
        let mut pending = BTreeMap::new();
        let mut statement = self
            .db
            .prepare_cached("SELECT digest FROM file WHERE path=?")
            .map_err(err)?;
        for file in files {
            if self.checked.contains_key(file) || pending.contains_key(file) {
                continue;
            }
            if self.checked.len() + pending.len() >= MAX_CHECKS {
                self.result.partial = true;
                break;
            }
            if !self.ws.repo.join(file).starts_with(&self.ws.source) || !supported(file) {
                return Err("invalid cached source".into());
            }
            let expected: Vec<u8> = statement.query_row([file], |r| r.get(0)).map_err(err)?;
            pending.insert(file, expected);
        }
        let batch: Vec<_> = pending.into_iter().collect();
        let ws = self.ws;
        let verify = |(file, expected): &(&str, Vec<u8>)| {
            source(ws, file).is_some_and(|(_, hash)| hash == *expected)
        };
        let results = if batch.len() < 8 {
            batch.iter().map(verify).collect()
        } else {
            crate::parallel::parse(&batch, verify)
        };
        for ((file, _), ok) in batch.into_iter().zip(results) {
            self.result.stale |= !ok;
            self.checked.insert(file.into(), ok);
        }
        Ok(())
    }

    pub fn current(&self, file: &str) -> bool {
        self.checked.get(file) == Some(&true)
    }

    fn symbols(
        &mut self,
        name: &str,
        kind: &str,
        only: Option<&str>,
        offset: usize,
    ) -> Result<(), String> {
        let choices = kind == "def" && only.is_none() && self.result.total_defs > 1;
        let (limit, skip) = if choices {
            (PAGE_ROWS, offset.min(self.result.total_defs))
        } else {
            (MAX_ROWS + 1, 0)
        };
        let sql = "SELECT path,line,last FROM site WHERE symbol=? AND kind=?
            AND (? IS NULL OR path=?) ORDER BY path,line,last LIMIT ? OFFSET ?";
        let rows = self
            .db
            .prepare(sql)
            .map_err(err)?
            .query_map(params![name, kind, only, only, limit, skip], |row| {
                Ok(Hit {
                    file: row.get(0)?,
                    line: row.get(1)?,
                    last: row.get(2)?,
                    kind: kind.into(),
                    label: name.into(),
                })
            })
            .map_err(err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        self.result.partial |= rows.len() > MAX_ROWS;
        if kind != "def" {
            self.result.related.extend(rows.into_iter().take(MAX_ROWS));
            return Ok(());
        }
        self.verify(rows.iter().take(MAX_ROWS).map(|h| h.file.as_str()))?;
        if choices {
            self.result.choices = Some(
                rows.into_iter()
                    .map(|h| self.current(&h.file).then_some(h))
                    .collect(),
            );
            return Ok(());
        }
        for hit in rows.into_iter().take(MAX_ROWS) {
            if self.current(&hit.file) {
                self.result.defs.insert(hit);
            }
        }
        Ok(())
    }

    fn links(&mut self, paths: &BTreeSet<String>) -> Result<(), String> {
        self.result.partial |= paths.len() > PAGE_ROWS;
        for file in paths.iter().take(PAGE_ROWS) {
            if self.checked.len() >= MAX_CHECKS - PAGE_ROWS && !self.checked.contains_key(file) {
                self.result.partial = true;
                continue;
            }
            let rows = self
                .db
                .prepare(
                    "SELECT src,line,kind,label,'in' FROM link WHERE dst=?1
                UNION ALL SELECT dst,target,kind,label,'out' FROM link WHERE src=?1
                ORDER BY 1,2,3,4 LIMIT ?2",
                )
                .map_err(err)?
                .query_map(params![file, MAX_ROWS + 1], |row| {
                    Ok(Hit {
                        file: row.get(0)?,
                        line: row.get(1)?,
                        last: row.get(1)?,
                        kind: format!("{} {}", row.get::<_, String>(4)?, row.get::<_, String>(2)?),
                        label: row.get(3)?,
                    })
                })
                .map_err(err)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(err)?;
            if rows.is_empty() {
                continue;
            }
            self.verify([file.as_str()])?;
            if !self.current(file) {
                continue;
            }
            for hit in rows {
                if self.result.related.len() >= MAX_ROWS {
                    self.result.partial = true;
                    return Ok(());
                }
                self.result.related.insert(hit);
            }
        }
        Ok(())
    }
}

/// Query only the named symbol and adjacent sites. No Git or parser process on
/// the hot path. Check the origin here. Keep the snapshot open so the caller
/// can verify the other endpoints once it knows which rows will be visible.
pub fn lookup<'a>(
    ws: &'a Workspace,
    map: &Path,
    bytes: &[u8],
    root: Option<&Path>,
    files: &BTreeSet<String>,
    symbol: Option<(&str, Option<&str>)>,
    offset: usize,
) -> Result<Option<Reader<'a>>, String> {
    let path = local_file(ws, map, root, INDEX_FILE)?;
    if !path.try_exists().map_err(err)? {
        return Ok(None);
    }
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
    db.execute_batch("BEGIN").map_err(err)?;
    let (revision, partial): (String, bool) = db
        .query_row("SELECT revision,limited FROM meta", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(err)?;
    if revision != map_edit::revision(map, bytes)? {
        return Err("索引已变化，请运行 coevon index 后重查".into());
    }
    let mut reader = Reader {
        db,
        ws,
        checked: BTreeMap::new(),
        result: Hints {
            active: true,
            partial,
            ..Default::default()
        },
    };
    let mut paths = files.clone();
    if let Some((name, only)) = symbol {
        if only.is_none()
            && supported(name)
            && reader
                .db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM file WHERE path=?)",
                    [name],
                    |r| r.get::<_, bool>(0),
                )
                .map_err(err)?
        {
            reader.verify([name])?;
            if reader.current(name) {
                reader.result.file = Some(name.into());
                paths.insert(name.into());
            }
        } else {
            reader.result.total_defs = reader
                .db
                .query_row(
                    "SELECT count(*) FROM site WHERE symbol=? AND kind='def'",
                    [name],
                    |r| r.get(0),
                )
                .map_err(err)?;
            reader.symbols(name, "def", only, offset)?;
            if reader.result.choices.is_some() {
                return Ok(Some(reader));
            }
        }
        if reader.result.defs.len() == 1 {
            paths.insert(reader.result.defs.first().unwrap().file.clone());
        }
    }
    if reader.result.defs.len() <= 1 {
        // A file qualifier selects a definition but cannot disambiguate
        // same-name callers in unrelated components.
        reader.links(&paths)?;
        if let Some((name, _)) = symbol {
            if reader.result.total_defs == 1 && reader.result.defs.len() == 1 {
                reader.symbols(name, "ref?", None, 0)?;
            }
        }
    }
    Ok(Some(reader))
}

/// The files the snapshot joins directly to `file`: one uses what the other alone defines, or a page, a request or a
/// component leads from one to the other. Empty when there is no snapshot of this map.
pub fn neighbors(
    ws: &Workspace,
    map: &Path,
    bytes: &[u8],
    root: Option<&Path>,
    file: &str,
) -> Result<BTreeSet<String>, String> {
    let Some(reader) = lookup(ws, map, bytes, root, &BTreeSet::new(), None, 0)? else {
        return Ok(BTreeSet::new());
    };
    let mut query = reader
        .db
        .prepare(
            "SELECT dst FROM link WHERE src=?1 UNION SELECT src FROM link WHERE dst=?1
            UNION SELECT d.path FROM site r JOIN site d ON d.symbol=r.symbol AND d.kind='def'
                WHERE r.path=?1 AND r.kind='ref?'
                AND (SELECT count(*) FROM site x WHERE x.symbol=r.symbol AND x.kind='def')=1
            UNION SELECT r.path FROM site d JOIN site r ON r.symbol=d.symbol AND r.kind='ref?'
                WHERE d.path=?1 AND d.kind='def'
                AND (SELECT count(*) FROM site x WHERE x.symbol=d.symbol AND x.kind='def')=1",
        )
        .map_err(err)?;
    let found = query.query_map([file], |row| row.get(0)).map_err(err)?;
    let mut found: BTreeSet<String> = found.collect::<Result<_, _>>().map_err(err)?;
    found.remove(file);
    Ok(found)
}
