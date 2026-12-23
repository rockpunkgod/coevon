//! Several repositories as one group: moving between their maps, a search over all of them, and putting steps of theirs
//! together as a new project.

use crate::app::{App, app};
use crate::json::Take;
use crate::model::activity::{strings, text};
use crate::model::host_types::*;
use crate::model::same_path;
use crate::tr::joined;
use crate::ui::keyed::{Keyed, item};
use crate::ui::kit::{self, Entry, LabelExt, Panel, go};
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use gtk::{Align, gdk, glib};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

/// The maps gone through, to go back to one and forward again.
#[derive(Default)]
pub struct Trail {
    maps: Vec<(String, Option<String>)>,
    at: usize,
}
impl Trail {
    pub fn step(&mut self, map: &str, repo: Option<&str>) {
        if self.maps.get(self.at).is_some_and(|m| same_path(&m.0, map)) {
            return;
        }
        self.maps.truncate(self.at + 1);
        self.maps.push((map.into(), repo.map(Into::into)));
        if self.maps.len() > 50 {
            self.maps.remove(0);
        }
        self.at = self.maps.len() - 1;
    }
    fn walk(&mut self, by: isize) -> Option<(String, Option<String>)> {
        let next = self.at.checked_add_signed(by)?;
        let found = self.maps.get(next).cloned()?;
        // Opening it finds itself here already, so the maps after it stay.
        self.at = next;
        Some(found)
    }
}

#[derive(Default)]
struct Here {
    rows: Option<Rc<Keyed>>,
    problem: Option<String>,
    system_asked: bool,
    order_asked: bool,
    sources_said: String,
    /// The project steps are put together in, as last read, and what that reading was for.
    tray: Option<Value>,
    tray_for: String,
    asked: u64,
    waiting: Vec<(String, async_channel::Sender<TakePreviewState>)>,
}
thread_local!(static HERE: RefCell<Here> = RefCell::default());
fn here<T>(act: impl FnOnce(&mut Here) -> T) -> T {
    HERE.with(|h| act(&mut h.borrow_mut()))
}

fn group() -> RepoGroupState {
    app().host.get("repoGroup").unwrap_or_default()
}
fn listed(v: &Value, key: &str) -> String {
    joined(strings(v, key))
}

fn status(r: &RepoItem) -> String {
    if let Some(busy) = &r.busy {
        return tr!(match busy.as_str() {
            "cloning" => "group-cloning",
            "checking" => "group-checking",
            _ => "group-pulling",
        });
    }
    if !r.here {
        return tr!("group-not-here");
    }
    let mut bits: Vec<String> = r
        .problem
        .clone()
        .filter(|p| !p.is_empty())
        .into_iter()
        .collect();
    if r.dirty {
        bits.push(tr!("group-dirty"));
    }
    if r.behind > 0 {
        bits.push(if r.ahead > 0 {
            tr!("group-diverged")
        } else {
            tr!("group-behind", count = r.behind)
        });
    }
    if r.pulled.is_some() {
        bits.push(tr!("group-pulled"));
    }
    if r.map.is_none() {
        bits.push(tr!("group-no-map"));
    }
    if bits.is_empty() {
        tr!("group-latest")
    } else {
        bits.join(" · ")
    }
}
fn dot(color: &str) -> gtk::Label {
    let l = gtk::Label::new(Some("●"));
    let known = ["blue", "green", "orange", "purple", "teal", "pink", "brown"].contains(&color);
    l.add_css_class(&format!("repo-{}", if known { color } else { "gray" }));
    l.set_valign(Align::Start);
    l.set_accessible_role(gtk::AccessibleRole::Presentation);
    l
}

// ---------------------------------------------------------------- the menu

const KEYS: [&str; 9] = [
    "Ctrl+Shift+1",
    "Ctrl+Shift+2",
    "Ctrl+Shift+3",
    "Ctrl+Shift+4",
    "Ctrl+Shift+5",
    "Ctrl+Shift+6",
    "Ctrl+Shift+7",
    "Ctrl+Shift+8",
    "Ctrl+Shift+9",
];

/// What the project menu says about the group, and about a project put together from others.
pub fn menu() -> Vec<Entry> {
    let mut out = Vec::new();
    if is_assembly() {
        out.push(
            kit::item("edit-copy-symbolic", tr!("assembly-copy"), || {
                go(copy_order())
            })
            .with_tip(&tr!("assembly-copy-tip")),
        );
        out.push(Entry::Line);
    }
    let repos = group().repos;
    if repos.iter().filter(|r| r.map.is_some()).count() >= 2 {
        let open = || {
            go(async {
                here(|h| h.system_asked = true);
                let a = app();
                if a.ask("systemMap", Value::Null).await {
                    a.message(&tr!("group-drawing"), false);
                } else {
                    here(|h| h.system_asked = false);
                }
            })
        };
        out.push(
            kit::item("network-workgroup-symbolic", tr!("group-system"), open)
                .with_tip(&tr!("group-system-tip")),
        );
    }
    for (i, r) in repos.iter().enumerate() {
        let words = if r.current {
            tr!("group-current", name = r.name.as_str())
        } else {
            r.name.clone()
        };
        let own = r.clone();
        let icon = if r.current {
            "object-select-symbolic"
        } else {
            "folder-symbolic"
        };
        out.push(kit::item(icon, words, move || open(&own)).with_tip(&status(r)));
        out.extend(KEYS.get(i).map(|k| Entry::Keys(k)));
    }
    if !repos.is_empty() {
        out.push(
            kit::item("system-search-symbolic", tr!("group-find"), show_library)
                .with_tip(&tr!("group-find-tip")),
        );
        out.push(Entry::Keys("Ctrl+Shift+F"));
    }
    out.push(kit::item(
        "folder-documents-symbolic",
        tr!(if repos.is_empty() {
            "group-start"
        } else {
            "group-manage"
        }),
        show,
    ));
    out.push(Entry::Line);
    out
}
fn open(r: &RepoItem) {
    let a = app();
    let Some(repo) = r.repo.clone().filter(|_| r.here) else {
        a.message(&tr!("group-missing-here"), true);
        return;
    };
    match r.map.clone() {
        Some(map) => go(async move { a.open_map(&map, Some(&repo), false).await }),
        None => crate::entry::start(Some(repo)),
    }
}
/// Ctrl+Shift and a digit. Whether there is such a repository.
pub fn open_nth(index: usize) -> bool {
    let repos = group().repos;
    repos.get(index).map(open).is_some()
}
pub fn walk(by: isize) -> bool {
    let a = app();
    let next = a.trail.borrow_mut().walk(by);
    next.map(|(map, repo)| go(async move { a.open_map(&map, repo.as_deref(), false).await }))
        .is_some()
}

// ---------------------------------------------------------------- the group's own panel

async fn add_folders(folders: Vec<String>) {
    let a = app();
    let Some(reply) = a.call("addRepos", json!({ "folders": folders })).await else {
        return;
    };
    let (added, none) = (strings(&reply, "added"), strings(&reply, "none"));
    let without = if none.is_empty() {
        String::new()
    } else {
        tr!("group-no-git", names = joined(&none))
    };
    let said = match (added.is_empty(), none.is_empty()) {
        (false, _) => tr!("group-added", names = joined(&added)) + &without,
        (true, false) => without,
        (true, true) => tr!("group-already"),
    };
    a.message(&said, added.is_empty() && !none.is_empty());
}
/// Folders dropped anywhere on the window join the group.
pub fn take_drops(window: &impl IsA<gtk::Widget>) {
    let target = gtk::DropTarget::new(
        gdk::FileList::static_type(),
        gdk::DragAction::COPY | gdk::DragAction::LINK,
    );
    target.connect_enter(|_, _, _| {
        app().announce(&tr!("group-drop"));
        gdk::DragAction::COPY
    });
    target.connect_drop(|_, value, _, _| {
        let Ok(files) = value.get::<gdk::FileList>() else {
            return false;
        };
        let folders: Vec<String> = files
            .files()
            .iter()
            .filter_map(|f| f.path())
            .filter(|p| p.is_dir())
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let any = !folders.is_empty();
        if any {
            go(add_folders(folders));
        }
        any
    });
    window.add_controller(target);
}

fn tipped(b: gtk::Button, id: &str) -> gtk::Button {
    kit::tip(&b, &tr!(id));
    b
}
pub fn show() {
    let panel = Panel::new(&tr!("group-title"), 760);
    let add = kit::secondary_slow("folder-new-symbolic", &tr!("group-add-folder"), || async {
        if let Some(folder) = app().pick_folder(&tr!("group-add-folder")).await {
            add_folders(vec![folder]).await;
        }
        true
    });
    let clone = kit::secondary("folder-download-symbolic", &tr!("group-clone"), || {
        go(clone_repo())
    });
    let check = kit::secondary("view-refresh-symbolic", &tr!("group-check"), || {
        app().send("checkUpdates", Value::Null)
    });
    let pull = kit::secondary("folder-download-symbolic", &tr!("group-pull-all"), || {
        app().send("pullRepos", json!({ "names": [] }))
    });
    let hourly = gtk::CheckButton::with_label(&tr!("group-hourly"));
    hourly.set_active(group().check_hourly);
    kit::tip(&hourly, &tr!("group-hourly-tip"));
    hourly.connect_toggled(|c| app().send("setHourlyCheck", json!({ "on": c.is_active() })));
    let save = kit::ghost("document-save-symbolic", &tr!("group-save"), || {
        go(async {
            let a = app();
            let name = format!("{}.json", tr!("group-file-name"));
            if let Some(path) = a
                .pick_file(&tr!("group-save"), &["json"], Some(&name))
                .await
            {
                if a.ask("exportGroup", json!({ "path": path })).await {
                    a.message(&tr!("group-saved"), false);
                }
            }
        })
    });
    let load = kit::ghost("document-open-symbolic", &tr!("group-load"), || {
        go(async {
            let a = app();
            let Some(path) = a.pick_file(&tr!("group-load"), &["json"], None).await else {
                return;
            };
            let Some(reply) = a.call("importGroup", json!({ "path": path })).await else {
                return;
            };
            let missing = listed(&reply, "missing");
            a.message(
                &if missing.is_empty() {
                    tr!("group-all-here")
                } else {
                    tr!("group-still-missing", names = missing)
                },
                false,
            );
        })
    });
    let rows = Rc::new(Keyed::new(8));
    here(|h| h.rows = Some(rows.clone()));
    fill_rows();
    kit::Kid::put(kit::hint(&tr!("group-said")), &panel.body);
    kit::Kid::put(
        wrap![
            tipped(add, "group-add-folder-tip"),
            tipped(clone, "group-clone-tip"),
            tipped(check, "group-check-tip"),
            tipped(pull, "group-pull-all-tip"),
            hourly
        ],
        &panel.body,
    );
    panel.body.append(&rows.root);
    kit::Kid::put(
        wrap![
            tipped(save, "group-save-tip"),
            tipped(load, "group-load-tip")
        ],
        &panel.body,
    );
    panel.dialog.connect_closed(move |_| {
        here(|h| {
            h.rows.take_if(|r| Rc::ptr_eq(r, &rows));
        })
    });
    app().present(&panel.dialog);
}
fn fill_rows() {
    let Some(rows) = here(|h| h.rows.clone()) else {
        return;
    };
    let repos = group().repos;
    if repos.is_empty() {
        rows.show(vec![item("", version!(), || {
            kit::hint(&tr!("group-empty")).upcast()
        })]);
        return;
    }
    rows.show(
        repos
            .into_iter()
            .map(|r| item(r.name.clone(), version!(r), move || repo_row(r).upcast()))
            .collect(),
    );
}
fn repo_row(r: RepoItem) -> gtk::Box {
    let named = |b: gtk::Button, name: &str, tip: &str| {
        b.update_property(&[gtk::accessible::Property::Label(&tr!(
            name,
            name = r.name.as_str()
        ))]);
        kit::tip(&b, &tr!(tip));
        b
    };
    let title = kit::strong(&tr!(
        if r.current {
            "group-row-current"
        } else {
            "group-row"
        },
        name = r.name.as_str(),
        short = r.short.as_str()
    ));
    let words = row![8; dot(&r.color), col![2; title, kit::hint(&status(&r))]];
    let mut acts: Vec<gtk::Widget> = Vec::new();
    if r.here {
        let only = gtk::CheckButton::with_label(&tr!("group-map-only"));
        only.set_active(r.map_only);
        only.update_property(&[gtk::accessible::Property::Label(&tr!(
            "group-map-only-name",
            name = r.name.as_str()
        ))]);
        kit::tip(&only, &tr!("group-map-only-tip"));
        let name = r.name.clone();
        only.connect_toggled(move |c| {
            app().send("setMapOnly", json!({ "name": name, "on": c.is_active() }))
        });
        acts.push(only.upcast());
    } else if r.url.is_some() && r.busy.is_none() {
        let name = r.name.clone();
        let fetch = kit::ghost("", &tr!("group-fetch"), move || {
            let name = name.clone();
            go(async move {
                let a = app();
                if let Some(folder) = a.pick_folder(&tr!("group-fetch")).await {
                    a.ask("cloneMissing", json!({ "name": name, "folder": folder }))
                        .await;
                }
            })
        });
        acts.push(named(fetch, "group-fetch-name", "group-fetch-tip").upcast());
    }
    let own = r.clone();
    let opens = kit::ghost("", &tr!("group-open"), move || {
        if own.here {
            if let Some(d) = app().window.visible_dialog() {
                d.force_close();
            }
        }
        open(&own)
    });
    let name = r.name.clone();
    let pull = kit::ghost("", &tr!("group-pull"), move || {
        app().send("pullRepos", json!({ "names": [name] }))
    });
    pull.set_sensitive(r.here && r.busy.is_none() && r.behind > 0);
    let name = r.name.clone();
    let remove = kit::ghost("", &tr!("group-remove"), move || {
        let name = name.clone();
        go(async move {
            let a = app();
            if a.confirm(
                &tr!("group-remove-ask", name = name.as_str()),
                &tr!("group-remove-said"),
                &tr!("group-remove"),
            )
            .await
            {
                a.ask("removeRepo", json!({ "name": name })).await;
            }
        })
    });
    acts.push(named(opens, "group-open-name", "group-open-tip").upcast());
    acts.push(named(pull, "group-pull-name", "group-pull-tip").upcast());
    acts.push(named(remove, "group-remove-name", "group-remove-tip").upcast());
    kit::split(&words, &row![4; acts])
}
async fn clone_repo() {
    let a = app();
    let (url, branch) = (
        kit::entry("", &tr!("group-url-placeholder")),
        kit::entry("", &tr!("group-branch-placeholder")),
    );
    let fields =
        col![8; kit::field(&tr!("group-url"), &url), kit::field(&tr!("group-branch"), &branch)];
    let asked = a
        .form(
            &tr!("group-clone-title"),
            &tr!("group-clone-said"),
            Some(fields.upcast_ref()),
            &tr!("group-clone-where"),
            true,
        )
        .await;
    let url = url.text().trim().to_owned();
    if !asked || url.is_empty() {
        return;
    }
    let Some(folder) = a.pick_folder(&tr!("group-clone-where")).await else {
        return;
    };
    let branch = Some(branch.text().trim().to_owned()).filter(|b| !b.is_empty());
    if let Some(reply) = a
        .call(
            "cloneRepo",
            json!({ "url": url, "folder": folder, "branch": branch }),
        )
        .await
    {
        a.message(
            &tr!("group-cloning-said", name = text(&reply, "name")),
            false,
        );
    }
}

impl App {
    pub fn group_changed(self: &Rc<Self>, scope: &str) {
        match scope {
            "repoGroup" => {
                fill_rows();
                let now = group().problem;
                let before = here(|h| std::mem::replace(&mut h.problem, now.clone()));
                if let Some(p) = now.filter(|p| before.as_ref() != Some(p)) {
                    self.message(&p, true);
                }
            }
            "systemMap" => self.system_map_drawn(),
            "takePreview" => {
                let Some(v) = self
                    .host
                    .get::<TakePreviewState>("takePreview")
                    .filter(|v| v.state != "reading")
                else {
                    return;
                };
                let told = here(|h| {
                    h.waiting
                        .extract_if(.., |w| w.0 == v.key)
                        .collect::<Vec<_>>()
                });
                told.into_iter().for_each(|(_, tell)| {
                    let _ = tell.try_send(v.clone());
                });
            }
            _ => self.assembly_changed(),
        }
    }
    fn system_map_drawn(self: &Rc<Self>) {
        let Some(made) = self
            .host
            .get::<SystemMapState>("systemMap")
            .filter(|m| m.state != "building")
        else {
            return;
        };
        if !here(|h| std::mem::take(&mut h.system_asked)) {
            return;
        }
        let Some(map) = made.map.filter(|_| made.state == "ready") else {
            self.message(
                &made.problem.unwrap_or_else(|| tr!("group-not-drawn")),
                true,
            );
            return;
        };
        let own = self.clone();
        go(async move { own.open_map(&map, None, false).await });
        let mut said = tr!("group-drawn", repos = made.repos, links = made.links);
        if made.maybe > 0 {
            said += &tr!("group-drawn-maybe", count = made.maybe);
        }
        if made.lost > 0 {
            said += &tr!("group-drawn-lost", count = made.lost);
        }
        if !made.map_only.is_empty() {
            said += &tr!("group-drawn-unread", names = joined(&made.map_only));
        }
        self.message(&(said + &tr!("group-drawn-end")), false);
    }
    fn assembly_changed(self: &Rc<Self>) {
        read_tray();
        let Some(made) = self.host.get::<AssemblyState>("assembly") else {
            return;
        };
        let said = made
            .sources_changed
            .iter()
            .map(|c| {
                let files = joined(c.files.iter().take(3));
                if c.files.len() > 3 {
                    tr!(
                        "assembly-source-more",
                        name = c.name.as_str(),
                        files = files,
                        count = c.files.len()
                    )
                } else {
                    tr!(
                        "assembly-source-files",
                        name = c.name.as_str(),
                        files = files
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(&tr!("assembly-warning-sep"));
        let before = here(|h| std::mem::replace(&mut h.sources_said, said.clone()));
        if said != before && !said.is_empty() {
            self.message(&tr!("assembly-source-changed", said = said), true);
        }
        if made.state == "writing" || !here(|h| std::mem::take(&mut h.order_asked)) {
            return;
        }
        match made.text.filter(|_| made.state == "ready") {
            Some(text) => {
                self.copy_text(&text, &tr!("assembly-copied"));
                if !made.files.is_empty() {
                    let own = self.clone();
                    go(async move {
                        own.quietly(
                            "orderScope",
                            json!({ "files": made.files, "label": tr!("assembly-order-label") }),
                        )
                        .await
                    });
                }
            }
            None => self.message(
                &made.problem.unwrap_or_else(|| tr!("assembly-not-written")),
                true,
            ),
        }
    }
}

// ---------------------------------------------------------------- a search over all of them

fn found_row(
    r: Value,
    picked: Rc<RefCell<Vec<Value>>>,
    changed: Rc<dyn Fn()>,
    dialog: &adw::Dialog,
) -> gtk::Widget {
    let own = |k: &str| text(&r, k).to_owned();
    let (kind, repo, title, id) = (own("kind"), own("repo"), own("title"), own("id"));
    let step = kind == "步骤";
    let said = match kind.as_str() {
        "段" => tr!("library-kind-stage"),
        "步骤" => tr!("library-kind-step"),
        "接口" => tr!("library-kind-module"),
        other => other.into(),
    };
    let place = [said, repo.clone(), own("place")]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let what = Some(own("what"))
        .filter(|w| !w.is_empty())
        .map(|w| kit::hint(&w));
    let heading = kit::strong(&if step {
        format!("{id} {title}")
    } else {
        title.clone()
    })
    .one_line();
    let b = kit::ghost("", "", {
        let (map, repo_path, id, dialog) =
            (own("map"), own("repoPath"), id.clone(), dialog.downgrade());
        let stage = kind == "段";
        move || {
            if map.is_empty() {
                return;
            }
            if let Some(d) = dialog.upgrade() {
                d.force_close();
            }
            open_at(
                map.clone(),
                repo_path.clone(),
                Some(id.clone()).filter(|_| !stage),
            );
        }
    });
    b.set_child(Some(
        &row![8; dot(text(&r, "color")), col![2; heading, kit::hint(&place).one_line(), what]],
    ));
    b.set_halign(Align::Fill);
    b.set_hexpand(true);
    b.update_property(&[gtk::accessible::Property::Label(
        &tr!("library-row-name", title = title.as_str(), where = place),
    )]);
    if !step {
        return b.upcast();
    }
    let same = move |e: &Value| text(e, "repo") == repo && text(e, "id") == id;
    let tick = gtk::CheckButton::new();
    tick.set_valign(Align::Center);
    tick.set_active(picked.borrow().iter().any(&same));
    kit::name(
        &tick,
        &tr!(
            "library-tick",
            repo = text(&r, "repo"),
            id = text(&r, "id"),
            title = title
        ),
    );
    let r = r.clone();
    tick.connect_toggled(move |t| {
        picked.borrow_mut().retain(|e| !same(e));
        if t.is_active() {
            picked.borrow_mut().push(r.clone());
        }
        changed();
    });
    row![4; tick, b].upcast()
}
fn open_at(map: String, repo: String, id: Option<String>) {
    go(async move {
        let a = app();
        a.open_map(&map, Some(repo.as_str()).filter(|r| !r.is_empty()), false)
            .await;
        if let Some(id) = id.filter(|i| a.data().is_some_and(|d| d.has(i))) {
            a.select(vec![id.clone()], None);
            a.reveal(&id, None);
        }
    });
}
pub fn show_library() {
    let a = app();
    if group().repos.is_empty() {
        a.message(&tr!("library-empty-group"), true);
        return;
    }
    let panel = Panel::new(&tr!("library-title"), 640);
    panel.dialog.set_content_height(620);
    let search = gtk::SearchEntry::new();
    search.set_search_delay(250);
    search.set_placeholder_text(Some(&tr!("library-placeholder")));
    kit::name(&search, &tr!("library-title"));
    let status = kit::hint("");
    let rows = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let picked: Rc<RefCell<Vec<Value>>> = Default::default();
    let compare = kit::secondary("view-dual-symbolic", &tr!("library-compare"), {
        let (picked, dialog) = (picked.clone(), panel.dialog.downgrade());
        move || {
            if let Some(d) = dialog.upgrade() {
                d.force_close();
            }
            go(compare_steps(picked.borrow().clone()));
        }
    });
    kit::tip(&compare, &tr!("library-compare-tip"));
    compare.set_sensitive(false);
    let changed: Rc<dyn Fn()> = Rc::new({
        let (picked, compare, status) = (picked.clone(), compare.clone(), status.clone());
        move || {
            let n = picked.borrow().len();
            compare.set_sensitive((2..=4).contains(&n));
            if n > 0 {
                let more = if n > 4 {
                    tr!("library-picked-max")
                } else if n < 2 {
                    tr!("library-picked-more")
                } else {
                    String::new()
                };
                status.set_text(&(tr!("library-picked", count = n) + &more));
            }
        }
    });
    let asked = Rc::new(Cell::new(0u32));
    search.connect_search_changed({
        let (rows, status, dialog) = (rows.clone(), status.clone(), panel.dialog.downgrade());
        move |e| {
            let query = e.text().trim().to_owned();
            let mine = asked.get() + 1;
            asked.set(mine);
            if query.is_empty() {
                kit::clear(&rows);
                status.set_text("");
                return;
            }
            let (rows, status, dialog, picked, changed, asked) = (
                rows.clone(),
                status.clone(),
                dialog.clone(),
                picked.clone(),
                changed.clone(),
                asked.clone(),
            );
            go(async move {
                let reply = app()
                    .host
                    .call("searchLibrary", json!({ "query": query }))
                    .await;
                let Some(dialog) = dialog.upgrade().filter(|_| asked.get() == mine) else {
                    return;
                };
                match reply {
                    Err(e) => status.set_text(&e),
                    Ok(reply) => {
                        kit::clear(&rows);
                        let results = Vec::<Value>::take(reply["results"].clone());
                        status.set_text(&if results.is_empty() {
                            tr!("library-none")
                        } else {
                            tr!("library-found", count = results.len())
                        });
                        app().announce(&status.text());
                        results.into_iter().for_each(|r| {
                            rows.append(&found_row(r, picked.clone(), changed.clone(), &dialog))
                        });
                    }
                }
            });
        }
    });
    panel.body.append(&search);
    panel.body.append(&kit::split(&status, &compare));
    panel.body.append(&rows);
    a.present(&panel.dialog);
    search.grab_focus();
}

async fn compare_steps(picked: Vec<Value>) {
    let a = app();
    let items: Vec<Value> = picked
        .iter()
        .map(|p| json!({ "repo": text(p, "repo"), "step": text(p, "id") }))
        .collect();
    let Some(reply) = a.call("compareSteps", json!({ "items": items })).await else {
        return;
    };
    let items = Vec::<Value>::take(reply["items"].clone());
    fn count(e: &Value, k: &str) -> i64 {
        e[k].as_i64()
            .or_else(|| e[k].as_array().map(|l| l.len() as i64))
            .unwrap_or(0)
    }
    let dash = |s: String| if s.is_empty() { "—".to_owned() } else { s };
    let license = |e: &Value| {
        let l = &e["license"];
        match text(l, "id") {
            _ if !l.is_object() => tr!("compare-no-license"),
            "" => tr!("compare-unknown-license"),
            id => {
                id.to_owned()
                    + &if l["shareAlike"] == true {
                        tr!("compare-share-alike")
                    } else {
                        String::new()
                    }
            }
        }
    };
    let tests = |e: &Value| match count(e, "tests") {
        0 => tr!("compare-no-tests"),
        n => tr!("compare-tests-said", count = n),
    };
    let size = |e: &Value| {
        tr!(
            "compare-size-said",
            files = count(e, "files"),
            functions = count(e, "functions"),
            lines = count(e, "lines")
        )
    };
    let said: [(&str, &dyn Fn(&Value) -> String); 7] = [
        ("compare-size", &size),
        ("compare-interfaces", &|e| dash(listed(e, "interfaces"))),
        ("compare-takes-from", &|e| dash(listed(e, "dependsOn"))),
        ("compare-tests", &tests),
        ("compare-callers", &|e| {
            tr!("compare-callers-said", count = count(e, "callers"))
        }),
        ("compare-changed", &|e| dash(text(e, "changed").into())),
        ("compare-license", &license),
    ];
    let panel = Panel::new(&tr!("compare-title"), 240 + 190 * items.len() as i32);
    let table = gtk::Grid::new();
    table.set_column_spacing(16);
    table.set_row_spacing(10);
    for (i, s) in said.iter().enumerate() {
        let l = kit::hint(&tr!(s.0));
        l.set_wrap(false);
        l.set_valign(Align::Start);
        table.attach(&l, 0, i as i32 + 1, 1, 1);
    }
    for (c, e) in items.iter().enumerate() {
        let c = c as i32 + 1;
        let head = row![6; dot(text(e, "color")),
            col![2; kit::strong(&format!("{} {}", text(e, "step"), text(e, "title"))), kit::hint(text(e, "repo")).one_line()]];
        head.set_hexpand(true);
        head.set_width_request(150);
        table.attach(&head, c, 0, 1, 1);
        for (i, s) in said.iter().enumerate() {
            let l = kit::text(&(s.1)(e)).selectable();
            l.set_valign(Align::Start);
            table.attach(&l, c, i as i32 + 1, 1, 1);
        }
        let Some(source) = picked
            .iter()
            .find(|p| text(p, "repo") == text(e, "repo") && text(p, "id") == text(e, "step"))
            .cloned()
        else {
            continue;
        };
        let dialog = panel.dialog.downgrade();
        let open = kit::ghost("", &tr!("compare-open"), move || {
            if let Some(d) = dialog.upgrade() {
                d.force_close();
            }
            if !text(&source, "map").is_empty() {
                open_at(
                    text(&source, "map").into(),
                    text(&source, "repoPath").into(),
                    Some(text(&source, "id").into()),
                );
            }
        });
        kit::tip(&open, &tr!("compare-open-tip"));
        open.update_property(&[gtk::accessible::Property::Label(&tr!(
            "compare-open-name",
            repo = text(e, "repo"),
            id = text(e, "step")
        ))]);
        table.attach(&open, c, said.len() as i32 + 1, 1, 1);
    }
    panel.body.append(&kit::scroll_code(&table, 0));
    panel.body.append(&kit::hint(&tr!("compare-approximate")));
    a.present(&panel.dialog);
}

// ---------------------------------------------------------------- a new project from steps of others

fn is_assembly() -> bool {
    app()
        .data()
        .is_some_and(|d| d.doc.sources.as_ref().is_some_and(|s| !s.is_empty()))
}
fn target() -> Option<String> {
    app()
        .choices
        .borrow()
        .assembly
        .clone()
        .filter(|t| Path::new(t).is_file())
}
/// Whether it makes sense to say what a step would take along to another project.
pub fn shows_take_along() -> bool {
    group().repos.len() >= 2 || app().choices.borrow().assembly.is_some()
}

pub async fn add_to_project(ids: Vec<String>) {
    let a = app();
    let Some(current) = group().repos.into_iter().find(|r| r.current) else {
        a.message(&tr!("assembly-need-group"), true);
        return;
    };
    let Some(d) = a.data() else { return };
    let steps: Vec<String> = ids.into_iter().filter(|i| d.is_step(i)).collect();
    if steps.is_empty() {
        return;
    }
    let last = target();
    let to_new = gtk::CheckButton::with_label(&tr!("assembly-to-new"));
    let to_last = last.as_ref().map(|t| {
        let c = gtk::CheckButton::with_label(&tr!(
            "assembly-to-last",
            name = App::folder_name(t, None)
        ));
        c.set_group(Some(&to_new));
        c
    });
    to_last.as_ref().unwrap_or(&to_new).set_active(true);
    let name = kit::entry("", &tr!("assembly-name-placeholder"));
    let fields = col![10; to_last.clone(), &to_new, kit::field(&tr!("assembly-name"), &name)];
    let title = tr!("assembly-add-title", steps = d.label(&steps));
    if !a
        .form(
            &title,
            &tr!("assembly-add-said"),
            Some(fields.upcast_ref()),
            &tr!("assembly-add-do"),
            true,
        )
        .await
    {
        return;
    }
    let map = match last.filter(|_| to_last.is_some_and(|c| c.is_active())) {
        Some(t) => t,
        None => {
            let Some(folder) = a.pick_folder(&tr!("assembly-to-new")).await else {
                return;
            };
            let made = a
                .call(
                    "newProject",
                    json!({ "folder": folder, "name": name.text().trim() }),
                )
                .await;
            let Some(map) = made
                .map(|m| text(&m, "map").to_owned())
                .filter(|m| !m.is_empty())
            else {
                return;
            };
            map
        }
    };
    let (mut added, mut warnings) = (Vec::new(), Vec::new());
    for step in &steps {
        let Some(reply) = a
            .call(
                "addToProject",
                json!({ "map": map, "repo": current.name, "step": step }),
            )
            .await
        else {
            return;
        };
        let id = text(&reply, "id").to_owned();
        for c in reply["conflicts"].as_array().into_iter().flatten() {
            warnings.push(tr!(
                "assembly-same-file",
                id = id.as_str(),
                with = text(c, "with"),
                file = text(c, "file")
            ));
        }
        if !text(&reply, "language").is_empty() {
            warnings.push(tr!(
                "assembly-step-warning",
                id = id.as_str(),
                said = text(&reply, "language")
            ));
        }
        added.push(id);
    }
    a.choices.borrow_mut().assembly = Some(map.clone());
    a.save_window();
    read_tray();
    let project = App::folder_name(&map, None);
    if warnings.is_empty() {
        a.message(
            &tr!("assembly-added", project = project, steps = joined(&added)),
            false,
        );
    } else {
        let warnings = warnings.join(&tr!("assembly-warning-sep"));
        a.message(
            &tr!(
                "assembly-added-warn",
                project = project,
                steps = joined(&added),
                warnings = warnings
            ),
            true,
        );
    }
}

/// What a step needs with it, read from its repository.
pub async fn take_along(repo: Option<&str>, step: &str) -> Option<TakePreviewState> {
    let a = app();
    let now = TakePreviewState::take(
        a.host
            .call("takePreview", json!({ "repo": repo, "step": step }))
            .await
            .ok()?,
    );
    if now.state != "reading" || repo.is_none() {
        return Some(now);
    }
    let (tell, told) = async_channel::bounded(1);
    here(|h| {
        h.waiting
            .push((format!("{}|{step}", repo.unwrap_or("")), tell))
    });
    glib::future_with_timeout(Duration::from_secs(120), told.recv())
        .await
        .ok()?
        .ok()
}

/// How a step taken from another project is to be used in this one.
pub async fn edit_plan(id: String) {
    let a = app();
    let (Some(d), Some(map)) = (a.data(), a.map()) else {
        return;
    };
    let Some(step) = d.step(&id) else { return };
    let Some(from) = step.from.clone() else {
        return;
    };
    let plan = step.plan.clone().unwrap_or_default();
    let how = Rc::new(RefCell::new(if plan.how.is_empty() {
        "as_is".to_owned()
    } else {
        plan.how.clone()
    }));
    let hows = [
        ("as_is", "how-as-is"),
        ("rework", "how-rework"),
        ("reference", "how-reference"),
    ]
    .map(|(k, v)| (k.to_owned(), tr!(v)));
    let pick = kit::choice(&hows, &how.borrow(), {
        let how = how.clone();
        move |v| *how.borrow_mut() = v
    });
    let (add, remove) = (
        kit::Area::new(&plan.add, "", 64, 160),
        kit::Area::new(&plan.remove, "", 64, 160),
    );
    let dropped: HashSet<String> = plan.drop.unwrap_or_default().into_iter().collect();
    let functions = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let said = kit::hint(&tr!("assembly-reading"));
    let ticks: Rc<RefCell<Vec<(String, gtk::CheckButton)>>> = Default::default();
    let commit: String = from.commit.chars().take(10).collect();
    let labelled = |id: &str, area: &kit::Area| {
        area.view
            .update_property(&[gtk::accessible::Property::Label(&tr!(id))]);
        col![4; kit::hint(&tr!(id)), area]
    };
    let fields = col![10; kit::field(&tr!("assembly-how"), &pick), labelled("assembly-add", &add), labelled("assembly-remove", &remove),
        kit::strong(&tr!("assembly-functions")), &said, &functions];
    let s = kit::scroll(&fields);
    s.set_propagate_natural_height(true);
    s.set_max_content_height(420);
    go({
        let (ticks, dropped, from) = (ticks.clone(), dropped.clone(), from.clone());
        async move {
            let took = take_along(Some(&from.source), &from.step).await;
            let Some(took) = took.clone().filter(|t| t.state == "ready") else {
                said.set_text(
                    &took
                        .and_then(|t| t.problem)
                        .unwrap_or_else(|| tr!("assembly-cannot")),
                );
                return;
            };
            said.set_text(&took_words(&took));
            for f in took.functions {
                let key = format!("{}:{}", f.file, f.name);
                let words = tr!(
                    "assembly-function",
                    file = f.file,
                    name = f.name.as_str(),
                    from = f.line,
                    to = f.end_line
                );
                let c = gtk::CheckButton::with_label(&words);
                c.set_active(!dropped.contains(&key));
                kit::tip(&c, &tr!("assembly-keep", name = f.name));
                functions.append(&c);
                ticks.borrow_mut().push((key, c));
            }
        }
    });
    let title = tr!(
        "assembly-plan-title",
        id = id.as_str(),
        title = step.title.as_str()
    );
    let origin = tr!(
        "assembly-from",
        source = from.source,
        step = from.step,
        commit = commit
    );
    if !a
        .form(
            &title,
            &origin,
            Some(s.upcast_ref()),
            &tr!("assembly-save"),
            true,
        )
        .await
    {
        return;
    }
    let drop: Vec<String> = if ticks.borrow().is_empty() {
        dropped.into_iter().collect()
    } else {
        ticks
            .borrow()
            .iter()
            .filter(|t| !t.1.is_active())
            .map(|t| t.0.clone())
            .collect()
    };
    let how = how.borrow().clone();
    a.ask("setPlan", json!({ "map": map, "step": id, "how": how, "add": add.text(), "remove": remove.text(), "drop": drop })).await;
    read_tray();
}
pub fn took_words(took: &TakePreviewState) -> String {
    let needs = if took.needs.is_empty() {
        String::new()
    } else {
        tr!("assembly-took-needs", steps = joined(&took.needs))
    };
    tr!("assembly-took", files = took.files, lines = took.lines)
        + &needs
        + &tr!("assembly-took-end")
}
async fn copy_order() {
    let a = app();
    let Some(map) = a.map() else { return };
    here(|h| h.order_asked = true);
    if a.ask("assemblyOrder", json!({ "map": map })).await {
        a.message(&tr!("assembly-writing"), false);
    } else {
        here(|h| h.order_asked = false);
    }
}

// ---------------------------------------------------------------- how far that project is, under every page

pub fn tray_shown() -> bool {
    here(|h| h.tray.is_some())
}
/// Reads it again; the page is told when something about it changed.
pub fn read_tray() {
    go(async {
        let a = app();
        let mine = here(|h| {
            h.asked += 1;
            h.asked
        });
        let now = match target() {
            Some(map) if a.host.connected() => a
                .host
                .call("assemblyProgress", json!({ "map": map }))
                .await
                .ok(),
            _ => None,
        };
        let changed =
            here(|h| h.asked == mine && std::mem::replace(&mut h.tray, now.clone()) != now);
        if changed {
            a.refresh();
        }
    });
}
pub fn undo_tray(undo: bool) {
    go(async move {
        let a = app();
        if let Some(r) = a
            .call(
                if undo { "assemblyUndo" } else { "assemblyRedo" },
                Value::Null,
            )
            .await
        {
            let what = text(&r, if undo { "undone" } else { "redone" }).to_owned();
            a.message(
                &tr!(
                    if undo { "tray-undone" } else { "tray-redone" },
                    what = what
                ),
                false,
            );
        }
        read_tray();
    });
}
pub fn show_tray(place: &adw::Bin) {
    let a = app();
    let map = a.choices.borrow().assembly.clone();
    let reading = format!(
        "{map:?} {:?} {:?} {}",
        a.map(),
        a.data().map(|d| d.serial),
        a.host.connected()
    );
    if here(|h| h.tray_for != reading) {
        here(|h| h.tray_for = reading);
        read_tray();
    }
    let (Some(p), Some(map)) = (here(|h| h.tray.clone()), map) else {
        place.set_child(None::<&gtk::Widget>);
        place.set_visible(false);
        return;
    };
    let is_here = a.map().is_some_and(|m| same_path(&m, &map));
    let next =
        Some(text(&p, "next").to_owned()).filter(|n| is_here && a.data().is_some_and(|d| d.has(n)));
    let key = version!(p, map, is_here, next);
    if place.widget_name() == key && place.child().is_some() {
        return;
    }
    place.set_widget_name(&key);
    let project = Some(text(&p, "project").to_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| App::folder_name(&map, None));
    let steps = p["steps"].as_i64().unwrap_or(0);
    let said = kit::hint(&if steps == 0 {
        tr!("tray-empty")
    } else {
        tr!(
            "tray-count",
            steps = steps,
            landed = p["landed"].as_i64().unwrap_or(0)
        )
    });
    let go_on = if !is_here {
        let map = map.clone();
        Some(tipped(
            kit::ghost("document-open-symbolic", &tr!("tray-open"), move || {
                let map = map.clone();
                go(async move { app().open_map(&map, None, false).await })
            }),
            "tray-open-tip",
        ))
    } else {
        next.map(|id| {
            let words = tr!("tray-next", id = id.as_str());
            tipped(
                kit::ghost("go-next-symbolic", &words, move || {
                    let a = app();
                    a.select(vec![id.clone()], None);
                    a.reveal(&id, None);
                }),
                "tray-next-tip",
            )
        })
    };
    let undo = tipped(
        kit::ghost("edit-undo-symbolic", &tr!("tray-undo"), || undo_tray(true)),
        "tray-undo-tip",
    );
    undo.set_sensitive(p["canUndo"] == true);
    let redo = tipped(
        kit::ghost("edit-redo-symbolic", &tr!("tray-redo"), || undo_tray(false)),
        "tray-redo-tip",
    );
    redo.set_sensitive(p["canRedo"] == true);
    let copy = tipped(
        kit::secondary_slow("edit-copy-symbolic", &tr!("tray-copy"), move || {
            let map = map.clone();
            async move {
                let a = app();
                if !is_here {
                    a.open_map(&map, None, false).await;
                }
                copy_order().await;
                true
            }
        }),
        "tray-copy-tip",
    );
    copy.set_sensitive(steps > 0);
    let bar = wrap![
        kit::icon("package-x-generic-symbolic"),
        kit::strong(&tr!("tray-project", name = project)),
        said,
        go_on,
        undo,
        redo,
        copy
    ];
    let card = kit::card(&bar);
    kit::margins(&card, 4, 8, 8);
    card.update_property(&[gtk::accessible::Property::Label(&tr!("tray-name"))]);
    place.set_child(Some(&card));
    place.set_visible(true);
}
