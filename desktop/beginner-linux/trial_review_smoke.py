"""Drive the staged Feature Map GTK trial instead of a fake CLI or host.

This ends at discard of the host-confirmed review. No task is frozen or run.
"""
import argparse
import os
from pathlib import Path
import sys
import tempfile
import time
from types import SimpleNamespace

# -I ignores this test's directory. Import only the two checked-in fixture
# helpers by explicit paths, and the widget/host client from the staged build.
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "tests")]
from worktree_report_smoke import displayed, fixture_environment, require
import feature_map_smoke as fixture

GOAL = "Show only one confirmation for each order."


def verify_trial(preview, repo, map_path, baseline, unchanged):
    bundle = preview / "libexec"
    require(bundle.is_dir() and not bundle.is_symlink(), "Expected the staged GTK libexec directory")
    cli, host = bundle / "coevon", bundle / "coevon-host"
    for executable in (cli, host):
        require(executable.is_file() and not executable.is_symlink() and os.access(executable, os.X_OK),
                "Expected an executable staged sidecar")
    module_files = {name: bundle / f"{name}.py" for name in ("coevon_desktop", "feature_map", "first_map")}
    require(all(path.is_file() and not path.is_symlink() for path in module_files.values()),
            "The staged build is missing one of its GTK modules")
    sys.path.insert(0, str(bundle))
    from coevon_desktop import Desktop, GLib, Gtk, Host

    require(all(Path(sys.modules[name].__file__).resolve(strict=True) == path
                for name, path in module_files.items()), "A GTK module was imported from outside the staged build")
    require(Gtk.init_check(None)[0], "Run on an isolated GTK display")
    project_args = {"map": str(map_path), "repo": str(repo)}
    expected = [("openProject", project_args)]
    calls = []
    send = Host.send

    def record(self, request_id, method, params):
        call = (method, params)
        index = len(calls)
        calls.append(call)
        # Never forward an unexpected action, even if GTK logs the callback
        # exception and keeps running. The actual Rust host sends all replies.
        require(index < len(expected) and call == expected[index], "Unexpected trial UI request")
        return send(self, request_id, method, params)

    app = Desktop(SimpleNamespace(cli=cli, host=host, map=map_path, repo=repo))
    Host.send = record
    try:
        require(app.register() and not app.get_is_remote(), "Could not register a private GTK application")
        app.activate()
        w = app.window
        context = GLib.MainContext.default()

        def wait(condition, label):
            deadline = time.monotonic() + 20
            while time.monotonic() < deadline:
                while context.pending() and time.monotonic() < deadline:
                    context.iteration(False)
                if condition():
                    return
                time.sleep(0.015)
            raise AssertionError(f"{label}: {w.notice.get_text()[:300]}")

        wait(lambda: w.bound() and w.get_mapped()
             and (w.scopes.get("extensions") or {}).get("strict") is True, "Open the staged Feature Map")
        require(w.can_edit_map() and w.tabs.get_current_page() == 0
                and not w.chosen and not any(control.get_active() for control in w.toggles.values())
                and not w.try_button.get_sensitive(),
                "Expected a grantable but locked Feature Map before the user makes a choice")
        order_id = f"file:{fixture.ORDERS}"
        order_file = fixture.repo_file(fixture.ORDERS)
        indices = {group.id: i for i, group in enumerate(w.guide.groups)}
        orders = indices[order_id]
        help_index = indices[f"file:{fixture.HELP}"]
        require(not w.toggles[help_index].get_sensitive(), "A discovered file was incorrectly grantable")
        w.toggles[orders].set_active(True)
        require(w.chosen == {orders} and w.scope().files == (order_file,)
                and all(not w.toggles[indices[f"file:{file}"]].get_active()
                        for file in (fixture.CHECKOUT, fixture.PAY, fixture.REFUNDS)),
                "The selected grant affected another feature or file")
        shown_scope = w.scope_label.get_text().splitlines()
        require(order_file in shown_scope and "Possible impact · not granted:" in shown_scope,
                "The trial panel did not distinguish allowed files from possible impacts")
        require(not w.try_button.get_sensitive() and calls == expected,
                "An incomplete choice already accepted a review")
        w.goal.get_buffer().set_text(GOAL)
        require(w.try_button.get_sensitive(), "A valid scoped review could not be requested")

        # The source smoke checks the keyboard binding and shared ownership.
        # Here a real packaged Host must receive only the scope that remains,
        # even after the card itself is no longer present on the map.
        checkout_id = f"file:{fixture.CHECKOUT}"
        checkout = indices[checkout_id]
        w.toggles[checkout].set_active(True)
        require(w.chosen == {orders, checkout}, "The staged inspector fixture did not grant both distinct groups")
        query = "No matching feature in this fixture"
        w.search.set_text(query)
        wait(lambda: not w.toggles and w.scope_features.get_mapped(), "Filter cards without hiding the scope")
        rows = {item[2]: item.path for item in w.scope_features.get_model()}
        require(set(rows) == {order_id, checkout_id}, "Staged inspector lost the identities of the hidden grants")
        w.scope_features.set_cursor(rows[checkout_id])
        require(w.lock_scope_feature_button.get_sensitive() and w.chosen == {orders, checkout},
                "Inspecting a row must not alter the grant")
        w.lock_scope_feature_button.clicked()
        require(w.scope().ids == (order_id,) and w.scope().files == (order_file,)
                and w.search.get_text() == query and w.goal_text() == GOAL and calls == expected,
                "Narrowing the trial changed a draft, contacted the Host, or left an unwanted grant")

        require((w.project.map, w.project.repo) == (map_path, repo), "The host bound the wrong project")
        expected.append(("prepareTrial", {**project_args, "revision": w.project.revision,
                                         "groups": [order_id], "files": [order_file], "note": GOAL}))
        w.try_button.clicked()
        wait(lambda: w.owns_review() and w.tabs.get_current_page() == 1,
             "Wait for the exact async host review, not just its request acknowledgement")
        review = w.scopes["review"]
        require(review.get("trial") is True and review.get("mapRevision") == w.project.revision
                and review.get("trialGroups") == [order_id] and review.get("branch") == "main"
                and review.get("base") == baseline
                and {p for role in review["roles"] for p in role["files"]} == {order_file},
                "The actual review did not bind the fixture's exact trial")
        shown = displayed(w.review_text.get_buffer()).splitlines()
        require(f"Goal: {GOAL}" in shown and order_file in shown and f"Baseline: {baseline}" in shown
                and all(fixture.repo_file(file) not in shown for file in
                        (fixture.CHECKOUT, fixture.PAY, fixture.REFUNDS, fixture.HELP)),
                "The review did not display only the approved scope")
        require(w.close_review.get_sensitive() and unchanged(),
                "The preview could not be discarded or touched its disposable checkout")

        rows = {item[2]: item.path for item in w.scope_features.get_model()}
        w.scope_features.get_selection().select_path(rows[order_id])
        require(not w.lock_scope_feature_button.get_sensitive(), "A pending review still offered a relock")
        w.lock_scope_feature_button.clicked()  # A stale activation must not alter a Host-confirmed grant.
        require(w.owns_review() and w.chosen == {orders} and calls == expected,
                "A stale inspector action altered the confirmed trial")

        expected.append(("closeReview", {}))
        w.close_review.clicked()
        wait(lambda: w.operation is None and w.trial_review is None and w.scopes.get("review") is None
             and w.tabs.get_current_page() == 0, "Discard the matched review in the real host")
        require(w.bound() and not w.close_review.get_sensitive()
                and not (w.scopes.get("tasks") or {}).get("cards")
                and unchanged(), "Discard did not end at the original no-task state")
    finally:
        app.stop()
        if app.window and app.window.host:
            app.window.host.reap()
        Host.send = send
    require(app.window.host.child.returncode == 0 and calls == expected, "Unclean host exit or unexpected requests")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, required=True)
    args = parser.parse_args()
    preview = args.preview.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="coevon-gtk-trial-") as temp:
        root = Path(temp).resolve()
        tasks = root / "tasks"
        tasks.mkdir(mode=0o700)
        env = fixture_environment(root, os.environ)
        # Strict checks are explicitly on for this disposable session only.
        # No provider credentials, config, or user home enter the test.
        env.update(ARCHMAP_TASK_ROOT=str(tasks), ARCHMAP_EXTENSIONS="strict")
        os.environ.clear()
        os.environ.update(env)
        repo, map_path = fixture.create_fixture(root / "sample")
        # The projection test needs an untracked file; this workflow fixture
        # instead models a clean checkout where a person could request review.
        (repo / fixture.repo_file(fixture.UNTRACKED)).unlink()

        def checkpoint():
            return (fixture.snapshot(repo, map_path, env),
                    fixture.git(repo, env, "for-each-ref", "--format=%(refname)%00%(objectname)"),
                    (repo / ".git" / "index").read_bytes())

        original = checkpoint()
        require(not original[0][1], "Expected a clean synthetic checkout before reviewing")
        baseline = original[0][0].strip()

        def unchanged():
            return checkpoint() == original and not any(tasks.iterdir())

        try:
            verify_trial(preview, repo, map_path, baseline, unchanged)
        finally:
            require(unchanged(), "The review changed the map, checkout, Git refs/index or task root")
    print("GTK real host: exact one-file trial opened and discarded; checkout, map and task root unchanged.")


if __name__ == "__main__":
    main()
