use super::*;
use archmap_infra::activity::Assignment;
use std::fs;

fn folder() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(tmp.path()).unwrap();
    (tmp, root)
}

#[test]
fn the_home_folder_the_folders_above_it_and_roots_are_too_broad() {
    let (_tmp, root) = folder();
    let home = root.join("users/ana");
    let project = home.join("code/shop");
    fs::create_dir_all(&project).unwrap();
    for broad in [&home, &root.join("users"), &root] {
        assert!(too_broad(broad, Some(&home)), "{}", broad.display());
    }
    for fine in [&project, &home.join("code"), &root.join("users/bo")] {
        assert!(!too_broad(fine, Some(&home)), "{}", fine.display());
    }
    assert!(!too_broad(&project, None));
    let top = root.ancestors().last().unwrap();
    assert!(too_broad(top, None), "the root of the file system or drive");
}

#[test]
fn the_waiting_page_reloads_itself_and_the_last_word_does_not() {
    let waiting = note_page("ar", "Drawing <the> \"map\" & more…", "soon", true);
    assert!(waiting.starts_with("<!DOCTYPE html>\n<html lang=\"ar\" dir=\"rtl\">"));
    assert!(waiting.contains("<meta http-equiv=\"refresh\" content=\"1\">"));
    assert!(waiting.contains("Drawing &lt;the&gt; &quot;map&quot; &amp; more…"));
    assert!(
        !waiting.contains("<script"),
        "a page of its own, with nothing to run"
    );
    let stopped = note_page("en", "Stopped", "Run it again", false);
    assert!(!stopped.contains("http-equiv"));
    assert!(stopped.contains("<html lang=\"en\" dir=\"ltr\">"));
}

/// The files in a folder, without the waiting page's temporary files: there must be none left.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn the_waiting_page_is_replaced_once_by_the_map_or_by_why_there_is_none() {
    let (_tmp, root) = folder();
    let path = root.join("maps/shop/arch-map.html");
    let read = || fs::read_to_string(&path).unwrap();

    let page = Page::new(path.clone(), "shop", "en");
    page.placeholder().unwrap();
    assert!(read().contains("Drawing the map of shop") && read().contains("http-equiv"));
    assert!(page.finish("<html>the map</html>").unwrap());
    assert_eq!(read(), "<html>the map</html>");
    page.stopped();
    page.failed("too late");
    assert_eq!(read(), "<html>the map</html>", "the map is the last word");
    assert_eq!(names(path.parent().unwrap()), ["arch-map.html"]);

    let page = Page::new(path.clone(), "shop", "fr");
    page.placeholder().unwrap();
    page.stopped();
    assert!(read().contains("a été arrêté") && !read().contains("http-equiv"));
    assert!(!page.finish("<html>late</html>").unwrap(), "stopped first");
    assert!(!read().contains("late"));

    let page = Page::new(path.clone(), "shop", "en");
    page.placeholder().unwrap();
    page.failed("The code couldn't be read <in full>.");
    assert!(read().contains("couldn't be drawn") && read().contains("&lt;in full&gt;"));

    // Without a waiting page (--no-open), the map is written and nothing else ever is.
    let page = Page::new(path.clone(), "shop", "en");
    page.stopped();
    assert!(
        read().contains("couldn't be drawn"),
        "an earlier page is left alone"
    );
    assert!(page.finish("<html>new</html>").unwrap());
    assert_eq!(read(), "<html>new</html>");
    assert_eq!(names(path.parent().unwrap()), ["arch-map.html"]);
}

fn workspace(root: &Path) -> Workspace {
    let repo = root.join("shop");
    fs::create_dir_all(&repo).unwrap();
    Workspace {
        source: repo.clone(),
        repo,
    }
}

const DRAFT: &str = r#"{"schema": 2, "project": "shop", "stages": [{"id": "A", "nodes": [{"id": "A1", "title": "run"}]}],
    "draft": {"by": "code", "unreviewed": ["A"]}, "history": []}"#;

fn place(root: &Path) -> Place {
    Place {
        map: root.join("maps/shop-1/arch-map.json"),
        page: root.join("maps/shop-1/arch-map.html"),
        activity: Some(root.join("activity")),
    }
}

#[test]
fn a_first_map_nobody_touched_is_drawn_again_and_anything_else_is_kept() {
    let (_tmp, root) = folder();
    let ws = workspace(&root);
    let place = place(&root);
    let activity = place.activity.as_deref();
    let draw = Ok(Plan::Draw { backup: false });
    assert_eq!(plan(&ws, &place, false), draw, "nothing kept yet");

    // Drawn here: marked, and drawn again while nobody changes it.
    write_atomically(&place.map, DRAFT.as_bytes()).unwrap();
    mark_drawn(&place.map, DRAFT.as_bytes(), &ws.repo, activity);
    assert_eq!(kept_state(&place.map, &ws.repo, activity), Kept::Untouched);
    assert_eq!(plan(&ws, &place, false), draw);
    assert_eq!(
        names(place.map.parent().unwrap()),
        [".arch-map.drawn", "arch-map.json"]
    );

    // An agent handed in an update for it: kept, until refreshed.
    let update = map_update::proposal_path(&place.map);
    fs::write(&update, DRAFT).unwrap();
    assert_eq!(plan(&ws, &place, false), Ok(Plan::Kept));
    assert_eq!(plan(&ws, &place, true), Ok(Plan::Draw { backup: true }));
    fs::remove_file(&update).unwrap();

    // Changed since it was drawn (a record, a review, words taken from an agent): kept.
    let recorded = DRAFT.replace(
        r#""history": []"#,
        r#""history": [{"at": "now", "ids": ["A1"]}]"#,
    );
    fs::write(&place.map, &recorded).unwrap();
    assert_eq!(kept_state(&place.map, &ws.repo, activity), Kept::Worked);
    assert_eq!(plan(&ws, &place, false), Ok(Plan::Kept));
    assert_eq!(plan(&ws, &place, true), Ok(Plan::Draw { backup: true }));

    // Kept by someone else (the window, an agent): no mark, so it may hold someone's work.
    fs::remove_file(mark_path(&place.map)).unwrap();
    fs::write(&place.map, DRAFT).unwrap();
    assert_eq!(kept_state(&place.map, &ws.repo, activity), Kept::Worked);

    // A map with no steps is drawn over, as the window does.
    fs::write(
        &place.map,
        r#"{"schema": 2, "project": "shop", "stages": []}"#,
    )
    .unwrap();
    assert_eq!(plan(&ws, &place, false), draw);

    fs::write(&place.map, "{not json").unwrap();
    assert_eq!(kept_state(&place.map, &ws.repo, activity), Kept::Unreadable);
    assert_eq!(
        plan(&ws, &place, false),
        Err(say(
            "oneshot-kept-unreadable",
            &[("path", &place.map.display())]
        ))
    );
    assert_eq!(plan(&ws, &place, true), Ok(Plan::Draw { backup: true }));

    // The repository's own map comes first, and is never drawn over.
    fs::create_dir_all(ws.source.join("docs")).unwrap();
    fs::write(ws.source.join("docs/arch-map.json"), DRAFT).unwrap();
    assert_eq!(
        plan(&ws, &place, true),
        Ok(Plan::Repository(ws.source.join("docs/arch-map.json")))
    );
}

#[test]
fn what_agents_reported_before_a_map_was_drawn_is_about_the_map_before_it() {
    let (_tmp, root) = folder();
    let ws = workspace(&root);
    let place = place(&root);
    let activity = place.activity.as_deref();
    let state = || kept_state(&place.map, &ws.repo, activity);
    write_atomically(&place.map, DRAFT.as_bytes()).unwrap();
    mark_drawn(&place.map, DRAFT.as_bytes(), &ws.repo, activity);
    assert_eq!(state(), Kept::Untouched);

    // An agent reports on the draft in its journal: kept, until refreshed.
    let report = || {
        Journal::open(&place.map, &ws.repo, activity)
            .unwrap()
            .tool(
                &Assignment::external("codex"),
                "claim",
                &json!({"steps": ["A1"]}),
                false,
            )
            .unwrap();
    };
    report();
    assert_eq!(state(), Kept::Worked);
    assert_eq!(plan(&ws, &place, false), Ok(Plan::Kept));
    assert_eq!(plan(&ws, &place, true), Ok(Plan::Draw { backup: true }));

    // Drawn again (--refresh): the report was about the map before, so the new draft is untouched until reported on.
    write_atomically(&place.map, DRAFT.as_bytes()).unwrap();
    mark_drawn(&place.map, DRAFT.as_bytes(), &ws.repo, activity);
    assert_eq!(state(), Kept::Untouched);
    assert_eq!(plan(&ws, &place, false), Ok(Plan::Draw { backup: false }));
    report();
    assert_eq!(state(), Kept::Worked);

    // The same for an update handed in before it was drawn; one handed in since is work on it.
    let update = map_update::proposal_path(&place.map);
    fs::write(&update, DRAFT).unwrap();
    mark_drawn(&place.map, DRAFT.as_bytes(), &ws.repo, activity);
    assert_eq!(state(), Kept::Untouched);
    fs::write(&update, DRAFT.replace("run", "go")).unwrap();
    assert_eq!(state(), Kept::Worked);

    // A mark from before marks said what lay beside the map: every report counts.
    fs::remove_file(&update).unwrap();
    assert_eq!(state(), Kept::Untouched);
    let digest = drawn_mark(&place.map).unwrap().digest;
    fs::write(mark_path(&place.map), json!({"digest": digest}).to_string()).unwrap();
    assert_eq!(state(), Kept::Worked);
}

#[test]
fn a_reason_in_the_code_readers_words_is_said_plainly() {
    let said = plain_problem("A1 · unverified · WORKSPACE_MISMATCH: expected Git checkout root");
    assert!(said.starts_with("A1 · unverified · "), "{said}");
    assert!(!said.contains("WORKSPACE_MISMATCH"), "{said}");
    assert_eq!(
        plain_problem("ENGINE_UNAVAILABLE: no reader"),
        say("code-facts-code-reading-component-installed", &[])
    );
    for kept in [
        "A2 · missing · orders.py:gone",
        "A1 · unverified · Anchor is outside the legacy code root",
        "the map has no steps",
    ] {
        assert_eq!(plain_problem(kept), kept);
    }
}

#[test]
fn a_refreshed_map_is_kept_beside_it_under_a_name_of_its_own() {
    let (_tmp, root) = folder();
    let map = root.join("arch-map.json");
    assert_eq!(keep_before_refresh(&map).unwrap(), None, "nothing to keep");
    fs::write(&map, DRAFT).unwrap();
    let first = keep_before_refresh(&map).unwrap().unwrap();
    let second = keep_before_refresh(&map).unwrap().unwrap();
    let name = |p: &Path| p.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name(&first).starts_with("arch-map.json.before-refresh-"));
    assert!(name(&first).ends_with('Z'), "{}", name(&first));
    assert_ne!(first, second);
    assert_eq!(fs::read_to_string(&second).unwrap(), DRAFT);
    assert_eq!(
        fs::read_to_string(&map).unwrap(),
        DRAFT,
        "the map stays until drawn over"
    );
}

#[test]
fn the_map_goes_outside_the_repository_or_where_out_says() {
    let (_tmp, root) = folder();
    let ws = workspace(&root);
    let kept = root.join("maps/shop-1/arch-map.json");
    assert_eq!(outside_repository(kept.clone(), &ws).unwrap(), kept);
    for inside in [
        ws.repo.join("maps/shop-1/arch-map.json"),
        root.join("arch-map.json"),
    ] {
        assert!(outside_repository(inside, &ws).is_err());
    }
    let out = root.join("elsewhere");
    let place = find_place(&ws, Some(&out)).unwrap();
    assert_eq!(place.map, out.join("arch-map.json"));
    assert_eq!(place.page, out.join("arch-map.html"));
    fs::write(root.join("file"), "x").unwrap();
    assert!(find_place(&ws, Some(&root.join("file"))).is_err());
    // --out never names a folder in the repository, there yet or not.
    for inside in [
        ws.repo.clone(),
        ws.repo.join("docs"),
        ws.repo.join("new").join("maps"),
    ] {
        assert_eq!(
            find_place(&ws, Some(&inside)).unwrap_err(),
            say("oneshot-out-in-repo", &[("path", &inside.display())])
        );
    }
    assert!(!ws.repo.join("new").exists());
}

#[test]
fn an_overview_suggests_its_largest_folder_and_a_map_counts_the_files_it_names() {
    let overview = json!({"overview": {"tree": {
        ".": ["README"], "docs": ["a", "b"], "src": ["main.c"], "src/core": ["x.c", "y.c", "z.c"],
    }}});
    assert_eq!(largest_folder(&overview).as_deref(), Some("src"));
    assert_eq!(
        largest_folder(&json!({"overview": {"tree": {".": ["a"]}}})),
        None
    );
    let doc: MapDocument = serde_json::from_value(json!({
        "project": "shop",
        "stages": [{"id": "A", "nodes": [
            {"id": "A1", "title": "run", "code": ["src/a.py:run", "src/a.py:stop", "src/b.py"]},
            {"id": "A2", "title": "go", "code": ["src/c.py:Main.go"]},
        ]}],
        "modules": [{"id": "db", "name": "db", "code": ["src/b.py:connect"]}],
    }))
    .unwrap();
    assert_eq!(named_files(&doc), 3);
}
