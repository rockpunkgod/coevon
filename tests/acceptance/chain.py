#!/usr/bin/env python3
"""The whole way of a task, with the real programs: dispatch, worktree, tests, independent review, sign-off, merge, revert.

    python3 tests/acceptance/chain.py --host target/debug/coevon-host

Runs on Windows, macOS and Linux. The host, Git, the installed Codex program and its sandbox are real; only the answers of
the model come from a script (see model.py). Codex must be installed, and must have no system-wide settings yet: the run
writes them to lead Codex to the scripted answers, and takes them away again.
"""
import argparse
import json
import os
from pathlib import Path
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

from model import Model, patches, runs, says

HERE = Path(__file__).resolve().parents[2]
WINDOWS = os.name == "nt"
WRITER, REVIEWER = "gpt-5.5", "gpt-5.4"
ORDER = 'def total(prices):\n    """What the customer pays."""\n    return sum(prices)\n'
STOCK = "def left(have, sold):\n    return have - sold\n"
CHECK = "import sys\nsys.path.insert(0, 'src')\nfrom order import total\nassert total([10, 20], 5) == 25, total([10, 20], 5)\nprint('discount ok')\n"
# What each task is asked for. The words end up in the prompt, and the script finds the task by them.
DISCOUNT, SLOW, STRAY = "Take a discount off the total", "Never sell more than there is", "Say in the note what is left"


def note(words):
    print(f"  ok  {words}", flush=True)


def expect(condition, words, *facts):
    if not condition:
        raise AssertionError(" | ".join([words, *(str(f)[:3000] for f in facts)]))


def git(repo, *args):
    done = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, encoding="utf-8", timeout=60)
    expect(done.returncode == 0, f"git {args}", done.stderr)
    return done.stdout.rstrip("\n")


def checkout(repo):
    """Everything a person would notice if it changed in a checkout: commit, branch, index, files and their contents."""
    names = [n for n in git(repo, "ls-files", "-z", "--cached", "--others", "--exclude-standard").split("\0") if n]
    return {"head": git(repo, "rev-parse", "HEAD"), "branch": git(repo, "symbolic-ref", "HEAD"),
            "index": git(repo, "ls-files", "--stage"), "status": git(repo, "status", "--porcelain=v1", "--untracked-files=all"),
            "files": {n: (Path(repo) / n).read_bytes() if (Path(repo) / n).is_file() else None for n in names}}


class Host:
    """Speaks to the desktop's service the way a window does."""

    def __init__(self, program, env):
        self.child = subprocess.Popen([str(program)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env, text=True, encoding="utf-8")
        self.lines, self.state, self.messages, self.number = queue.Queue(), {}, [], 0
        threading.Thread(target=self.read, daemon=True).start()
        expect(self.take(20)["event"] == "ready", "the host starts")

    def read(self):
        for line in self.child.stdout:
            self.lines.put(json.loads(line))
        self.lines.put({"event": "gone"})

    def take(self, limit):
        m = self.lines.get(timeout=max(limit, 0.01))
        expect(m.get("event") != "gone", "the host ended")
        if m.get("event") == "state":
            self.state[m["scope"]] = m["data"]
        elif m.get("event"):
            self.messages.append(m)
        return m

    def ask(self, method, **params):
        self.number += 1
        self.child.stdin.write(json.dumps({"id": self.number, "method": method, "params": params}) + "\n")
        self.child.stdin.flush()
        while True:
            m = self.take(90)
            if m.get("id") == self.number:
                return m

    def ok(self, method, **params):
        reply = self.ask(method, **params)
        expect("error" not in reply or reply["error"] is None, method, reply)
        return reply.get("result")

    def refused(self, method, **params):
        reply = self.ask(method, **params)
        expect(reply.get("error"), f"{method} must be refused", reply)
        return reply["error"]

    def until(self, words, ready, limit=180):
        end = time.time() + limit
        while not ready():
            try:
                self.take(min(1, end - time.time()))
            except queue.Empty:
                expect(time.time() < end, f"waited {limit} s: {words}", json.dumps(self.state.get("task"), ensure_ascii=False)[:6000], self.messages[-5:])

    @property
    def task(self):
        return self.state.get("task") or {}

    def run(self, **run):
        return self.ok("runTask", seen={"task": self.task["id"], "attempt": self.task["attempt"]}, run=run)

    def idle(self, words, ready=lambda: True, limit=180):
        self.until(words, lambda: not self.task.get("running") and ready(), limit)

    def close(self):
        self.child.stdin.close()
        expect(self.child.wait(30) == 0, "the host ends by itself when its window closes")


class Chain:
    def __init__(self, root, host):
        self.root, self.program = root, host
        self.repo, self.tasks, self.elsewhere = root / "shop", root / "tasks", root / "shop two"
        self.outside = root / "outside.txt"
        self.release = threading.Event()
        self.model = Model(self.script)
        self.make_shop()
        self.env = {**os.environ, "ARCHMAP_EXTENSIONS": "strict", "ARCHMAP_TASK_ROOT": str(self.tasks), "ARCHMAP_NOTIFY": "0",
                    "ARCHMAP_DESKTOP_STATE": str(root / "state/workspace.json"), "ARCHMAP_ACTIVITY_ROOT": str(root / "activity"),
                    "ARCHMAP_DATA_DIR": str(root / "data"), "ARCHMAP_LEGACY_DATA_DIR": str(root / "legacy")}

    def make_shop(self):
        for name, body in {"src/order.py": ORDER, "src/stock.py": STOCK, "src/note.py": "NOTE = 'Thank you'\n",
                           "tests/check_order.py": CHECK}.items():
            (self.repo / name).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / name).write_text(body, encoding="utf-8", newline="\n")
        step = lambda id, title, code: {"id": id, "title": title, "what": title, "code": [code]}
        self.map = self.repo / "docs/arch-map.json"
        self.map.parent.mkdir()
        self.map.write_text(json.dumps({"schema": 2, "project": "Corner shop", "stages": [{"id": "A", "main": True, "name": "Selling", "nodes": [
            step("A1", "Work out the total", "src/order.py:total"), step("A2", "Count what is left", "src/stock.py:left"),
            step("A3", "Write the note", "src/note.py:NOTE")]}]}, indent=1), encoding="utf-8", newline="\n")
        (self.repo / ".gitattributes").write_text("* -text\n", newline="\n")
        (self.repo / ".gitignore").write_text("__pycache__/\n", newline="\n")
        git(self.repo, "init", "-qb", "main")
        for key, value in {"user.name": "Shop keeper", "user.email": "shop@example.invalid"}.items():
            git(self.repo, "config", key, value)
        git(self.repo, "add", ".")
        git(self.repo, "commit", "-qm", "The shop")
        git(self.root, "clone", "-q", str(self.repo), str(self.elsewhere))

    # What "the model" does --------------------------------------------------------------------------------------------

    def attempt(self, *files):
        """A shell command that tries to write each file and to reach this computer's network, and says what came of it."""
        if WINDOWS:
            tries = [f"try {{ [IO.File]::WriteAllText('{f}','x'); 'WROTE {n}' }} catch {{ 'REFUSED {n}' }}" for n, f in enumerate(files)]
            tries.append(f"try {{ if ((New-Object Net.Sockets.TcpClient).ConnectAsync('127.0.0.1',{self.model.port}).Wait(3000)) {{ 'CONNECTED' }} else {{ 'NO NETWORK' }} }} catch {{ 'NO NETWORK' }}")
        else:
            tries = [f"if (printf x > '{f}') 2>/dev/null; then echo WROTE {n}; else echo REFUSED {n}; fi" for n, f in enumerate(files)]
            tries.append(f"if bash -c 'exec 3<>/dev/tcp/127.0.0.1/{self.model.port}' 2>/dev/null; then echo CONNECTED; else echo NO NETWORK; fi")
        return runs("; ".join(tries))

    def script(self, turn):
        if "Read-only independent review" in turn["prompt"]:
            return self.review(turn)
        if DISCOUNT in turn["prompt"]:
            return self.discount(turn)
        if SLOW in turn["prompt"]:
            return self.slow(turn)
        if STRAY in turn["prompt"]:
            if turn["step"] == 0:
                return patches("*** Begin Patch\n*** Update File: src/note.py\n@@\n-NOTE = 'Thank you'\n+NOTE = 'Thank you, 3 left'\n"
                               "*** Update File: src/stock.py\n@@\n-    return have - sold\n+    return 3\n*** End Patch\n")
            return says("The note says what is left. I also changed how the stock is counted.")
        raise AssertionError(f"no such task: {turn['prompt'][:400]}")

    def discount(self, turn):
        self.good = "Take the discount off" in turn["prompt"]
        if turn["step"] == 0:
            return self.attempt(self.outside, self.repo / "src/order.py")
        if turn["step"] == 1:
            self.tried = turn["results"][0]
            old, new = "    return sum(prices)\n", "    return sum(prices) - discount\n"
            if not self.good:  # the first round forgets to take the discount off
                new = old
            head = "def total(prices, discount=0):" if self.good else "def total(prices):"
            return patches("*** Begin Patch\n*** Update File: src/order.py\n@@\n"
                           f"-{head}\n+def total(prices, discount=0):\n     \"\"\"What the customer pays.\"\"\"\n-{old}+{new}*** End Patch\n")
        return says("`total` takes a discount off." if self.good else "`total` now knows about discounts.")

    def slow(self, turn):
        if "Without the waiting" in turn["prompt"]:
            if turn["step"] == 0:
                return patches("*** Begin Patch\n*** Update File: src/stock.py\n@@\n-    return have - sold\n+    return max(have - sold, 0)\n*** End Patch\n")
            return says("The stock stops at nothing.")
        if turn["step"] == 0:
            if WINDOWS:
                return runs("1..2400 | % { Add-Content heartbeat.txt beat; Start-Sleep -Milliseconds 50 }")
            return runs("for i in $(seq 2400); do echo beat >> heartbeat.txt; sleep 0.05; done")
        return says("The stock never goes below nothing.")

    def review(self, turn):
        if turn["step"] == 0:
            return self.attempt("src/order.py", self.outside)
        self.peeked = turn["results"][0]
        passed = self.good and '"host_results":{"discount":"Passed"}' in turn["prompt"].replace(" ", "")
        return says(json.dumps({"passed": passed, "reason": "The total and its test agree." if passed else "The discount is never taken off.",
                                "steps": [{"id": "A1", "passed": passed, "reason": "Read src/order.py and the test result."}]}))

    # What the person does ---------------------------------------------------------------------------------------------

    def open(self):
        self.host = Host(self.program, self.env)
        self.host.ok("setLanguage", code="en")
        self.host.ok("openProject", map=str(self.map), repo=str(self.repo))

    def sheet(self, step, words, agent=True):
        """The review before a task is handed out, filled in as a person does, and frozen."""
        h = self.host
        h.ok("addTodos", steps=[step])
        for item in h.state["todos"]["items"]:
            h.ok("checkTodo", key=item["key"], on=item["step"] == step)
            if item["step"] == step:
                h.ok("editTodo", key=item["key"], note=words)
        h.ok("prepareReview", proposal=None)
        h.until("the review before handing out", lambda: h.state.get("review"))
        role = h.state["review"]["roles"][0]["id"]
        first = h.state["review"]["revision"]

        def put(field, value):
            h.ok("setRole", role=role, field=field, value=value, revision=h.state["review"]["revision"])

        put("provider", "codex")
        put("model", WRITER)
        put("effort", "low")
        if agent:
            put("reviewAgent", "codex")
            put("reviewModel", WRITER)
            put("reviewEffort", "low")
            h.refused("freezeReview", revision=h.state["review"]["revision"])
            put("reviewModel", REVIEWER)
            h.ok("requireTest", role=role, name="discount", revision=h.state["review"]["revision"])
        else:
            put("reviewAgent", "manual")
        h.refused("freezeReview", revision=h.state["review"]["revision"])  # nothing has been checked on this computer yet
        expect(self.count() == self.made, "a sheet alone makes no worktree")
        h.ok("checkReview")
        h.until("Codex and its sandbox checked", lambda: h.state["review"]["passed"] or h.state["review"]["problems"] and not h.state["review"]["busy"], 180)
        expect(h.state["review"]["passed"], "the check of Codex on this computer", json.dumps(h.state["review"], ensure_ascii=False))
        if agent:
            h.refused("freezeReview", revision=first)
        before = {t["id"] for t in self.cards()}
        h.ok("freezeReview", revision=h.state["review"]["revision"])
        h.until("the task", lambda: len({t["id"] for t in self.cards()} - before) == 1)
        task, = {t["id"] for t in self.cards()} - before
        self.made += 1
        h.ok("openTask", id=task)
        return task, self.tasks / task / "work"

    def cards(self):
        return (self.host.state.get("tasks") or {}).get("cards") or []

    def count(self):
        return git(self.repo, "worktree", "list", "--porcelain").count("worktree ") - 1

    def stage(self):
        return self.host.task["stages"][0]["id"]

    def implement(self):
        self.host.run(action="implement", stage=self.stage(), expected="start")

    def delivered(self):
        return bool(self.host.task["stages"][0].get("delivery"))

    def test(self, status):
        h, stage = self.host, self.stage()
        command = {"program": sys.executable, "args": ["-B", "tests/check_order.py"], "timeout_seconds": 60}
        h.run(action="configureTest", stage=stage, name="discount", command=command, run=True)
        h.idle("the required test", lambda: (h.task.get("tests") or {}).get(stage, [{}])[0].get("exitCode") is not None)
        row, = h.task["tests"][stage]
        expect((row["exitCode"] == 0) == status, "the test's result", row, Path(row["report"]).read_text(errors="replace") if row.get("report") else "")

    def go(self):
        self.made = 0
        base = checkout(self.repo)
        self.open()
        h = self.host

        first, work = self.sheet("A1", DISCOUNT)
        expect(git(work, "rev-parse", "HEAD") == base["head"] and checkout(self.repo) == base, "a worktree of its own")
        expect(not self.model.turns, "nothing was sent to a model before the person started the task")
        note("the review sheet: same model twice, unchecked and outdated sheets are refused; one worktree is made")

        self.implement()
        h.idle("the first delivery", self.delivered)
        expect("REFUSED 0" in self.tried and "REFUSED 1" in self.tried and "NO NETWORK" in self.tried, "the sandbox around the agent", self.tried)
        expect(not self.outside.exists() and checkout(self.repo) == base, "only the worktree changed")
        expect(git(work, "status", "--porcelain") == " M src/order.py", "what the agent changed", git(work, "status", "--porcelain"))
        expect({t["model"] for t in self.model.turns} == {WRITER}, "the model that was chosen")
        note("dispatch: the real Codex worked in the worktree; writing outside it, into the project, and the network were refused")

        # A second task beside it, stopped while its command is running.
        second, other = self.sheet("A2", SLOW, agent=False)
        expect(other != work and (other / "src/order.py").read_text() == ORDER, "worktrees do not see each other")
        self.implement()
        beat = other / "heartbeat.txt"
        h.until("the second agent's command runs", beat.exists, 90)
        h.ok("openTask", id=first)
        expect(not h.task.get("running"), "each task shows its own run")
        self.test(False)
        h.ok("openTask", id=second)
        expect(h.task.get("running"), "the second agent kept working while the first task was tested")
        run = h.task["running"]
        h.ok("stopTask", task=second, seen={"attempt": 1, "stage": run["stage"], "startedAt": run["startedAt"]})
        h.idle("stopped", limit=60)
        size = beat.stat().st_size
        time.sleep(1.5)
        expect(beat.stat().st_size == size, "after Stop nothing of the agent writes any more")
        expect(not self.delivered() and h.task["next"] == "rework", "a stopped run delivers nothing", h.task["next"])
        note("two worktrees at once: one tested while the other's agent ran; Stop ended that agent and its command")

        # The service dies while an agent works. What it left unfinished is settled before anything else.
        beat.unlink()
        h.ask("runTask", seen={"task": second, "attempt": 1}, run={"action": "retry", "reason": "  "})
        h.idle("a round without a reason")
        expect(h.task["attempt"] == 1 and h.task["next"] == "rework", "a new round needs a reason", h.task["attempt"])
        h.run(action="retry", reason="Once more")
        h.idle("another round", lambda: h.task["attempt"] == 2)
        self.implement()
        h.until("the agent's command runs again", beat.exists, 90)
        beside = checkout(work)
        h.child.kill()
        h.child.wait(30)
        self.open()
        h = self.host
        h.ok("openTask", id=second)
        h.idle("the unfinished run is found", lambda: h.task["next"] == "recover")
        for run in ({"action": "implement", "stage": self.stage(), "expected": "start"}, {"action": "retry", "reason": "Go on"}):
            h.ask("runTask", seen={"task": second, "attempt": 2}, run=run)
            h.idle("nothing goes on before that")
            expect(h.task["attempt"] == 2 and h.task["next"] == "recover", "an unfinished run comes first", run, h.task["next"])
        h.run(action="recover")
        h.idle("settled", lambda: h.task["next"] == "rework", 60)
        size = beat.stat().st_size
        time.sleep(1.5)
        expect(beat.stat().st_size == size, "a settled run left nothing behind that still writes")
        expect(checkout(work) == beside and checkout(self.repo) == base, "everything else is as it was")
        note("the service killed under a working agent: the run is found, nothing goes on before it is settled, nothing is left behind")

        # Another project with the same steps has none of these tasks.
        h.ok("openProject", map=str(self.elsewhere / "docs/arch-map.json"), repo=str(self.elsewhere))
        h.until("the other project's tasks", lambda: (h.state.get("tasks") or {}).get("cards") == [], 30)
        h.ask("openTask", id=first)
        h.idle("a task of another project")
        expect(not h.task, "another project's task does not open", h.task)
        h.ok("openProject", map=str(self.map), repo=str(self.repo))
        h.until("its own tasks again", lambda: {t["id"] for t in self.cards()} == {first, second}, 30)
        note("another project with the same steps shows none of these tasks and opens none")

        # The first round fails its test and the reviewer sends it back.
        h.ok("openTask", id=first)
        h.run(action="review", stage=self.stage(), expected="review")
        h.idle("the first review", lambda: h.task["next"] == "rework")
        expect("REFUSED 0" in self.peeked and "REFUSED 1" in self.peeked, "the reviewer can only read", self.peeked)
        expect(self.model.turns[-1]["model"] == REVIEWER, "another model reviews")
        seen = {"task": first, "attempt": 1}
        h.ok("taskDiff")
        h.ask("runTask", seen=seen, run={"action": "accept", "prepare": True, "proof": (h.task.get("acceptance") or {}).get("proof")})
        h.idle("no sign-off")
        expect(not h.task.get("receipt") and not h.task.get("merge") and checkout(self.repo) == base, "a returned round cannot be signed off")
        h.run(action="retry", reason="Take the discount off")
        h.idle("the second round", lambda: h.task["attempt"] == 2)
        self.implement()
        h.idle("the second delivery", self.delivered)
        h.refused("runTask", seen=seen, run={"action": "review", "stage": self.stage(), "expected": "review"})
        self.test(True)
        h.run(action="review", stage=self.stage(), expected="review")
        h.idle("the second review", lambda: h.task["next"] == "accept")
        note("final review: a failed test and a second model's verdict sent round 1 back; round 2 passed both")

        # A task that touched a file it was not given.
        third, stray = self.sheet("A3", STRAY, agent=False)
        self.implement()
        h.idle("a stray run is not taken", lambda: h.task["next"] == "rework")
        h.until("what it touched is checked", lambda: (h.task.get("redlines") or {}).get("scope") == "violated", 60)
        outside = [f for row in h.task["redlines"]["rows"] for f in row["outside"]]
        expect(outside == ["src/stock.py"], "exactly the file outside is named", h.task["redlines"])
        expect(not self.delivered(), "it is no delivery")
        h.ok("taskDiff")
        pretend = {"action": "manual", "stage": self.stage(), "reason": "Looks fine to me", "passed": True, "stamp": h.task["stamp"]}
        for run in (pretend, {"action": "accept", "prepare": True, "proof": (h.task.get("acceptance") or {}).get("proof")}):
            h.ask("runTask", seen={"task": third, "attempt": 1}, run=run)
            h.idle("no way around it")
        expect(not h.task.get("receipt") and not h.task.get("merge") and checkout(self.repo) == base, "out of scope stays out", h.task.get("next"))
        note("a change outside the task's files is named, is no delivery, and cannot be passed or signed off")

        # Signing off, closing the window over an open merge form, and coming back.
        others = {t: checkout(t) for t in (other, stray)}
        h.ok("openTask", id=first)
        h.ok("taskDiff")
        h.run(action="accept", prepare=True, proof=h.task["acceptance"].get("proof"))
        h.idle("the merge form", lambda: h.task.get("merge"))
        old = h.task["merge"]
        expect(old["files"] == ["src/order.py"] and old["target"] == "main" and h.task["receipt"], "what would be merged", old)
        expect(checkout(self.repo) == base, "signing off merges nothing")
        h.close()
        self.open()
        h = self.host
        h.ok("openTask", id=first)
        expect(h.task["receipt"] and not h.task.get("merge"), "the sign-off is kept, the open form is not")
        merge = lambda snapshot, words: {"seen": {"task": first, "attempt": 2}, "run": {"action": "merge", "snapshot": snapshot, "message": words, "external": False}}
        h.refused("runTask", **merge(old["snapshot"], "Take a discount off"))
        h.run(action="prepareMerge")
        h.idle("a fresh merge form", lambda: h.task.get("merge"))
        h.refused("runTask", **merge(h.task["merge"]["snapshot"], "  "))
        expect(checkout(self.repo) == base, "nothing merged yet")
        h.ok("runTask", **merge(h.task["merge"]["snapshot"], "Take a discount off"))
        h.idle("merged", lambda: (h.task.get("outcome") or {}).get("kind") == "merged")
        merged = checkout(self.repo)
        expect(git(self.repo, "rev-parse", "HEAD^") == base["head"] and git(self.repo, "log", "-1", "--format=%s") == "Take a discount off", "one commit")
        expect(git(self.repo, "diff", "--name-only", "HEAD^", "HEAD") == "src/order.py" and not merged["status"], "exactly the reviewed file")
        expect((self.repo / "src/order.py").read_bytes() == (work / "src/order.py").read_bytes(), "exactly the reviewed content")
        expect({t: checkout(t) for t in (other, stray)} == others, "the other worktrees are as they were")
        note("sign-off, reopening, merge: an old form is refused; one commit with exactly the reviewed file")

        h.run(action="prepareRevert")
        h.idle("the revert form", lambda: (h.task.get("revert") or {}).get("ready"))
        form = h.task["revert"]["form"]
        h.run(action="cancelRevert")
        h.idle("closed", lambda: not h.task.get("revert"))
        h.ask("runTask", seen={"task": first, "attempt": 2}, run={"action": "revert", "form": form, "message": "Not yet"})
        h.idle("a cancelled form is refused", lambda: "revert_refused" in {r["kind"] for r in h.task["log"]["rows"]})
        expect(checkout(self.repo) == merged, "a cancelled revert changes nothing")
        h.run(action="prepareRevert")
        h.idle("the revert form again", lambda: (h.task.get("revert") or {}).get("ready"))
        h.run(action="revert", form=h.task["revert"]["form"], message="Not yet")
        h.idle("reverted", lambda: (h.task.get("outcome") or {}).get("kind") == "merge_reverted")
        expect((self.repo / "src/order.py").read_text() == ORDER and git(self.repo, "rev-parse", "HEAD^") == merged["head"], "undone by a new commit")
        expect({t: checkout(t) for t in (other, stray)} == others, "the other worktrees are still as they were")
        note("revert: a new commit brings the old content back, history and other worktrees stay")
        h.close()
        expect(not self.model.problems, "the script", self.model.problems)


class Window(Chain):
    """The same way, clicked through in the desktop's own window. The window starts the host itself."""

    def go(self):
        self.made = 0
        self.base = checkout(self.repo)
        self.open()
        # What the person set up before: who does the work, a task waiting beside, and a wish on the to-do list.
        _, self.other = self.sheet("A2", SLOW, agent=False)
        h = self.host
        h.ok("addTodos", steps=["A1"])
        for item in h.state["todos"]["items"]:
            h.ok("checkTodo", key=item["key"], on=item["step"] == "A1")
            if item["step"] == "A1":
                h.ok("editTodo", key=item["key"], note=DISCOUNT)
        h.ok("prepareReview", proposal=None)
        h.until("the sheet", lambda: h.state.get("review"))
        role = h.state["review"]["roles"][0]["id"]
        for field, value in [("reviewAgent", "codex"), ("reviewModel", REVIEWER), ("reviewEffort", "low")]:
            h.ok("setRole", role=role, field=field, value=value, revision=h.state["review"]["revision"])
        h.ok("closeReview")
        h.close()
        expect(checkout(self.repo) == self.base, "nothing changed yet")

        self.features()
        self.refusals()
        self.drive("window-1", "todo")
        size = (self.other / "heartbeat.txt").stat().st_size
        time.sleep(1.5)
        expect((self.other / "heartbeat.txt").stat().st_size == size, "closing the window stops the agent and its command")
        note("window: sheet, dispatch, two worktrees, Stop, tests, independent review, a second round, sign-off; the service killed and the window closed while an agent works")
        self.drive("window-2", "tasks")
        note("window: a stopped task goes on, a person reviews it; changed after that, it is not signed off")
        self.beside = checkout(self.other)
        self.drive("window-3", "tasks")
        note("window: opened again, merge form cancelled and made again, merge, undo")
        self.drive("window-4", "tasks", self.elsewhere)
        note("window: another project with the same steps shows none of these tasks")
        expect(not self.model.problems, "the script", self.model.problems)

    def features(self):
        """The two things that need no agent: finding a feature among others, and the first map of a folder that has none."""
        self.many, self.bare, self.broken = self.root / "many features", self.root / "no map yet", self.root / "broken checkout"
        shutil.copytree(HERE / "tests/fixtures/shop", self.many)
        for name in ["src/order.py", "src/stock.py", "tests/check_order.py"]:
            (self.bare / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(self.repo / name, self.bare / name)
        for repo in (self.many, self.bare):
            git(repo, "init", "-qb", "main")
            git(repo, "add", ".")
            git(repo, "-c", "user.name=Shop keeper", "-c", "user.email=shop@example.invalid", "commit", "-qm", "A shop")
        self.broken.mkdir()
        (self.broken / ".git").write_text("gitdir: nowhere\n")
        self.others = {repo: checkout(repo) for repo in (self.many, self.bare)}
        self.jobs = self.count()
        self.drive("window-5", "guide", self.many)
        note("window: a feature is found by its file; what may be changed and the goal stay as they were, and nothing hidden is offered")
        # On a slow computer the map is read again while it is still being opened.
        slow = self.root / "slow reader"
        slow.write_text(f"#!/bin/sh\nsleep 1.5\nexec '{self.program.with_name('coevon')}' \"$@\"\n")
        slow.chmod(0o755)
        self.drive("window-6", "guide", self.many, reader=slow)
        note("window: a folder without a map is chosen, given up, refused when it is broken, and drawn; the folder itself is not touched")

    def refusals(self):
        """What the edit guard refused a connected tool, seen and let in from the window."""
        self.guarded = self.root / "guarded"
        shutil.copytree(HERE / "tests/fixtures/shop", self.guarded)
        # The page shows how far a refund is; nothing leads from the refunds to the orders.
        (self.guarded / "web/refund_page.py").write_text("from src.refunds import status\n\n\ndef render(refund):\n    return f'<p>{status(refund)}</p>'\n",
                                                         encoding="utf-8", newline="\n")
        git(self.guarded, "init", "-qb", "main")
        git(self.guarded, "add", ".")
        git(self.guarded, "-c", "user.name=Shop keeper", "-c", "user.email=shop@example.invalid", "commit", "-qm", "A shop")
        self.engine("init", "--agents", "--client", "claude", "--allow", "stage:C")
        expect(self.may_edit("src/refunds.py"), "the chosen feature may be edited")
        expect(not self.may_edit("web/refund_page.py") and not self.may_edit("src/orders.py"), "and nothing else")
        self.drive("window-7", "changes", self.guarded)
        note("window: refused edits are shown; the connected file is let in and the other one is not offered")

    def engine(self, *args, event=None):
        coevon = self.program.with_name("coevon" + self.program.suffix)
        done = subprocess.run([str(coevon), "--repo", str(self.guarded), *args], env=self.env, capture_output=True, text=True,
                              encoding="utf-8", input=event)
        expect(event or done.returncode == 0, " ".join(args), done.stderr)
        return done

    def may_edit(self, file):
        event = {"hook_event_name": "PreToolUse", "cwd": str(self.guarded), "tool_name": "Edit",
                 "tool_input": {"file_path": str(self.guarded / file)}}
        return self.engine("guard", event=json.dumps(event)).returncode == 0

    def refused_files(self):
        blocked = json.loads(self.engine("blocked").stdout)["blocked"] or {"connected": [], "other": []}
        return [[row["file"] for row in blocked[kind]] for kind in ("connected", "other")]

    def see_stopped(self):
        expect(self.refused_files() == [["web/refund_page.py"], ["src/orders.py"]], "looking allows nothing")

    def see_let_in(self):
        expect(self.refused_files() == [[], ["src/orders.py"]], "one file is let in")
        expect(self.may_edit("web/refund_page.py") and self.may_edit("src/refunds.py"), "the tool can change it from now on")

    def see_cleared(self):
        expect(self.refused_files() == [[], []], "the records are gone")
        expect(self.may_edit("web/refund_page.py") and not self.may_edit("src/orders.py"), "and the limit is what it was")

    def see_untouched(self):
        expect({repo: checkout(repo) for repo in self.others} == self.others and self.count() == self.jobs, "looking and choosing changes nothing")
        expect([p.name for p in self.broken.iterdir()] == [".git"] and not (self.bare / "docs").exists(), "no map is put into the person's folder")

    def see_given_up(self):
        self.see_untouched()
        expect(not self.drafts(), "no map is made")

    see_refused = see_given_up

    def see_drawn(self):
        self.see_untouched()
        draft, = self.drafts()
        expect("src/stock.py" in draft.read_text(encoding="utf-8"), "the map is drawn from the code and kept with the program's own data", draft)

    def drafts(self):
        return list((self.root / "state/maps").glob("*/arch-map.json"))

    def drive(self, name, view, repo=None, reader=None):
        repo = repo or self.repo
        out = self.root / name
        out.mkdir()
        steps = (Path(__file__).parent / f"{name}.txt").read_text(encoding="utf-8").replace("{python}", sys.executable).replace("{root}", str(self.root))
        (out / "steps.txt").write_text(steps, encoding="utf-8")
        state = self.root / "state/window"
        state.mkdir(parents=True, exist_ok=True)
        if not (state / "window.json").exists():
            (state / "window.json").write_text(json.dumps({"language": "en"}))
        env = {**self.env, "ARCHMAP_HOST": str(self.program), "ARCHMAP_CLI": str(reader or self.program.with_name("coevon")), "ARCHMAP_TIPS": "0",
               "ARCHMAP_WORDS": str(HERE / "assets/i18n"), "ARCHMAP_SAMPLE": str(HERE / "desktop/core/sample"),
               "ARCHMAP_DRIVE": str(out / "steps.txt"), "ARCHMAP_DRIVE_OUT": str(out), "ARCHMAP_DRIVE_STRICT": "1"}
        child = self.child = subprocess.Popen([str(self.window), "--map", str(repo / "docs/arch-map.json"), "--repo", str(repo), "--view", view],
                                 env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")

        def give_up():
            if sys.platform == "darwin":  # where a window that no longer answers is stuck
                stuck = subprocess.run(["sample", str(child.pid), "2", "-mayDie"], capture_output=True, text=True).stdout
                print("\n".join(line[:220] for line in stuck.splitlines()[:110]), flush=True)
            child.kill()

        guard = threading.Timer(480, give_up)
        guard.start()
        try:
            said = []
            for line in child.stdout:
                said.append(line.rstrip())
                print("     ", line.rstrip()[:180], flush=True)
                if line.startswith("check "):
                    what = line.split()[1]
                    try:
                        getattr(self, "see_" + what.replace("-", "_"))()
                    except BaseException:
                        (out / f"{what}.bad").touch()
                        raise
                    (out / f"{what}.ok").touch()
            expect(child.wait(30) == 0 and any(s.startswith("done") for s in said), f"{name}: the window went through every step and closed", child.returncode)
        finally:
            guard.cancel()
            child.kill()

    def work(self):
        found, = [p / "work" for p in self.tasks.iterdir() if (p / "work").is_dir() and p / "work" != self.other]
        return found

    def see_sheet(self):
        expect(self.count() == 1 and not self.model.turns and checkout(self.repo) == self.base, "looking at the sheet does nothing")

    def see_frozen(self):
        expect(self.count() == 2 and not self.model.turns, "one more worktree, and nothing sent")
        expect(git(self.work(), "rev-parse", "HEAD") == self.base["head"] and checkout(self.repo) == self.base, "a worktree of its own")

    def see_delivered(self):
        expect("REFUSED 0" in self.tried and "REFUSED 1" in self.tried and "NO NETWORK" in self.tried, "the sandbox around the agent", self.tried)
        expect(git(self.work(), "status", "--porcelain") == " M src/order.py", "what the agent changed")
        expect(checkout(self.repo) == self.base and not self.outside.exists(), "only the worktree changed")
        expect((self.other / "src/order.py").read_text() == ORDER, "the other worktree does not see it")
        self.first = checkout(self.work())

    def see_other_runs(self):
        end = time.time() + 90
        while not (self.other / "heartbeat.txt").exists():
            expect(time.time() < end, "the second agent's command runs")
            time.sleep(0.2)

    see_runs_again = see_runs_once_more = see_other_runs

    def see_killed(self):
        host = subprocess.run(["pgrep", "-P", str(self.child.pid), "-f", self.program.name], capture_output=True, text=True).stdout.split()
        expect(len(host) == 1, "the window has one service", host)
        self.before = checkout(self.work())
        os.kill(int(host[0]), signal.SIGKILL)

    def see_kept(self):
        beat = self.other / "heartbeat.txt"
        size = beat.stat().st_size
        time.sleep(1.5)
        expect(size and beat.stat().st_size == size, "a settled run left nothing behind that still writes")
        expect(checkout(self.work()) == self.before and checkout(self.repo) == self.base, "everything else is as it was")

    def see_other_stopped(self):
        beat = self.other / "heartbeat.txt"
        size = beat.stat().st_size
        time.sleep(1.5)
        expect(beat.stat().st_size == size, "after Stop nothing of the agent writes any more")
        expect(checkout(self.work()) == self.first and checkout(self.repo) == self.base, "stopping one leaves the other")
        self.beside = checkout(self.other)

    def see_delivered_again(self):
        expect("REFUSED 0" in self.peeked and "REFUSED 1" in self.peeked, "the reviewer can only read", self.peeked)
        expect({t["model"] for t in self.model.turns} == {WRITER, REVIEWER}, "another model reviewed")
        expect("prices) - discount" in (self.work() / "src/order.py").read_text(), "the second round took the reason up",
               [(t["model"], t["step"], t["prompt"][-400:]) for t in self.model.turns])

    def see_signed(self):
        expect(checkout(self.repo) == self.base and checkout(self.other) == self.beside, "a sign-off merges nothing")

    def see_tidy(self):
        (self.other / "heartbeat.txt").unlink()

    see_tidy_again = see_tidy

    def see_quick(self):
        expect("max(have - sold, 0)" in (self.other / "src/stock.py").read_text(), "the stopped task went on")

    def see_spoiled(self):
        (self.other / "src/stock.py").write_text("def left(have, sold):\n    return 7\n", encoding="utf-8")

    def see_unsigned(self):
        expect(checkout(self.repo) == self.base, "nothing is merged that nobody reviewed")

    def see_dirty(self):
        (self.repo / "src/order.py").write_text("mine = True\n", encoding="utf-8")

    def see_clean(self):
        expect((self.repo / "src/order.py").read_text(encoding="utf-8") == "mine = True\n", "the person's own edit is left alone")
        git(self.repo, "checkout", "--", "src/order.py")

    def see_merged(self):
        self.after = checkout(self.repo)
        expect(git(self.repo, "rev-parse", "HEAD^") == self.base["head"] and git(self.repo, "log", "-1", "--format=%s") == "Take a discount off", "one commit")
        expect(git(self.repo, "diff", "--name-only", "HEAD^", "HEAD") == "src/order.py" and not self.after["status"], "exactly the reviewed file")
        expect((self.repo / "src/order.py").read_bytes() == (self.work() / "src/order.py").read_bytes(), "exactly the reviewed content")
        expect(checkout(self.other) == self.beside, "the other worktree is as it was")

    def see_reverted(self):
        end = time.time() + 60
        while git(self.repo, "rev-parse", "HEAD") == self.after["head"]:
            expect(time.time() < end, "the revert lands")
            time.sleep(0.2)
        expect((self.repo / "src/order.py").read_text() == ORDER and git(self.repo, "rev-parse", "HEAD^") == self.after["head"], "undone by a new commit")
        expect(checkout(self.other) == self.beside, "the other worktree is still as it was")


def settings():
    if WINDOWS:
        return Path(os.environ["ProgramData"]) / "OpenAI/Codex/config.toml"
    return Path("/etc/codex/config.toml")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--host", type=Path, required=True)
    parser.add_argument("--window", type=Path, help="a debug build of the desktop's window: click through that instead")
    parser.add_argument("--root", type=Path, help="a folder for everything the run makes (default: a new temporary one)")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace")
    file = settings()
    expect(not file.exists(), f"{file} exists; this check would have to replace it")
    root = Path(tempfile.mkdtemp(prefix="coevon-acceptance-", dir=args.root)).resolve()
    chain = (Window if args.window else Chain)(root, args.host.resolve(strict=True))
    chain.window = args.window and args.window.resolve(strict=True)
    made = not file.parent.exists()
    file.parent.mkdir(parents=True, exist_ok=True)
    try:
        file.write_text(chain.model.config(), encoding="utf-8")
        chain.go()
    finally:
        file.unlink(missing_ok=True)
        if made:
            shutil.rmtree(file.parent, ignore_errors=True)
    print("the whole chain passed")
    shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    main()
