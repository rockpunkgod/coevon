"""Correlate a GTK first-map request with the local Host, without I/O or GTK."""
from dataclasses import dataclass
from pathlib import Path

from feature_map import Project


_TERMINAL = {"done", "empty", "failed", "cancelled"}
_WAIT = {"reading", "stopping"}

WAIT_MESSAGES = {
    "reply": "The local service has not given a usable request identifier.",
    "scan": "The local service has not reported a draft result yet.",
    "stop": "The local service has not confirmed the stop.",
    "binding": "The local service has not confirmed the matching opened map.",
}


def wire_path(value):
    if not isinstance(value, str) or not value.isprintable():
        return None
    path = Path(value)
    return path if path.is_absolute() and path.anchor == "/" and str(path) == value and ".." not in path.parts else None


def round_number(value):
    return value if type(value) is int and 0 < value < 2**64 else None


def map_flags(data):
    state = data.get("mapState") if isinstance(data, dict) else None
    if not isinstance(state, dict):
        return None, False
    empty, draft = state.get("empty"), state.get("draft")
    unreviewed = draft.get("unreviewed") if isinstance(draft, dict) else None
    return (empty if type(empty) is bool else None,
            isinstance(unreviewed, list) and bool(unreviewed))


def bound_project(data):
    if not isinstance(data, dict) or not wire_path(data.get("repo")) or not wire_path(data.get("map")):
        return None
    try:
        p = Project.parse(data)
    except ValueError:
        return None
    return p if p.revision.isprintable() else None


@dataclass(frozen=True)
class Outcome:
    kind: str
    message: str = ""
    project: Project | None = None
    data: dict | None = None


class FirstMapIntake:
    """A createMap reply identifies the attempt; only matching state can finish it."""

    def __init__(self, source, after_round):
        self.source = source
        self.after_round = after_round
        self.asked = self.repo = self.project_data = None
        self.reused = False
        self.frames = {}
        self.stop_requested = self.stop_sent = False
        self.binding_watch = False
        self.recovery = None
        self.stop_error = ""

    @property
    def params(self):
        # Select only the source; the Host owns the managed destination. Never
        # send a user-supplied map path or request an aside/hidden write.
        return {"repo": str(self.source), "aside": False}

    def acknowledge(self, result):
        if not isinstance(result, dict) or self.repo is not None:
            return False
        repo = wire_path(result.get("repo", str(self.source)))
        asked = round_number(result.get("asked"))
        reused = "asked" not in result and result.get("opened") is True
        reading = (asked is not None and asked > self.after_round
                   and ("opened" not in result or result["opened"] is False))
        if (repo is None or (repo != self.source and repo not in self.source.parents)
                or not (reused or reading)):
            return False
        self.repo, self.asked, self.reused = repo, asked, reused
        if self.recovery == "reply":
            self.recovery = None
        return True

    def observe(self, data):
        if not isinstance(data, dict):
            return
        asked, state = round_number(data.get("asked")), data.get("state")
        if (asked is None or asked <= self.after_round or (self.asked and asked != self.asked)
                or not isinstance(state, str) or state not in _WAIT | _TERMINAL):
            return
        prev = self.frames.get(asked, {}).get("state")
        if prev in _TERMINAL or (prev == "stopping" and state == "reading"):
            return
        if len(self.frames) == 4 and asked not in self.frames:
            self.frames.pop(min(self.frames))
        self.frames[asked] = data

    @property
    def frame(self):
        return self.frames.get(self.asked, {})

    @property
    def awaiting_project(self):
        frame = self.frame
        return self.reused or (frame.get("opened") is True
                               and frame.get("state") in {"done", "empty", "failed"})

    @property
    def can_stop(self):
        return (not self.stop_requested and not self.awaiting_project
                and self.frame.get("state") not in _TERMINAL and self.outcome().kind == "waiting")

    def take_stop(self):
        if (self.stop_requested and not self.stop_sent and self.asked is not None
                and self.frame.get("state") not in _TERMINAL):
            self.stop_sent = True
            return self.asked
        return None

    def watchdog(self, reason):
        if self.outcome().kind != "waiting":
            return False
        applicable = {
            "reply": self.repo is None and not self.stop_requested,
            "scan": not self.stop_requested and not self.awaiting_project,
            "stop": self.stop_requested and not self.awaiting_project,
            "binding": self.awaiting_project,
        }
        if not applicable[reason]:
            return False
        self.recovery = reason
        return True

    def outcome(self):
        waiting = Outcome("waiting")
        if not self.repo:
            return waiting
        project = bound_project(self.project_data)
        if self.reused:
            # The Host checked the retained map's exact source before returning
            # opened:true. Still require a fresh project notification from this call.
            if not project or project.repo != self.repo:
                return waiting
            if project.map == self.repo or self.repo in project.map.parents:
                return Outcome("closed", "The kept map was not in Coevon’s data location. Use Open map to inspect it.")
            empty, draft = map_flags(self.project_data)
            if empty is not False:
                return self.opened("readonly", project, "Opened the existing map for inspection only.")
            return self.opened("opened", project, "Opened the existing offline draft for this source folder."
                               if draft else "Opened the existing map for this source folder.")

        frame = self.frame
        state = frame.get("state")
        if state not in _TERMINAL:
            return waiting
        if state == "cancelled" and "opened" not in frame:
            return Outcome("closed", "Draft stopped by the local service. No new map was opened.")
        repo, source = wire_path(frame.get("repo")), wire_path(frame.get("source", frame.get("repo")))
        target = wire_path(frame.get("map"))
        if (repo != self.repo or source != self.source or target is None or target == repo
                or repo in target.parents or frame.get("aside") is not False):
            return Outcome("closed", "The draft result did not match the selected checkout and source. No map was adopted.")
        problem = frame.get("problem")
        problem = problem if isinstance(problem, str) and problem.strip() else ""
        if state == "failed" and frame.get("opened") is False:
            return Outcome("closed", problem or "The first map could not be made. Choose the source folder to try again.")
        if state == "cancelled" or frame.get("opened") is not True:
            return Outcome("closed", "The service did not confirm an opened map. No map was adopted.")
        if not project or project.repo != repo or project.map != target:
            return waiting
        if state == "failed":
            return self.opened("readonly", project,
                               "The source did not yield a new map. The existing map was retained for inspection."
                               + ("\n" + problem if problem else ""))
        if state == "empty":
            return self.opened("readonly", project, "No steps were found. The empty draft is read-only."
                               + ("\n" + problem if problem else ""))
        if map_flags(self.project_data)[0] is not False:
            return self.opened("readonly", project, "A first map opened, but its steps were not confirmed. Inspection only.")
        return self.opened("opened", project, "First map drafted locally. It has not been reviewed. All features start locked.")

    def opened(self, kind, project, message):
        if self.stop_requested:
            message = "The map opened before the service confirmed a stop. " + message
        return Outcome(kind, message, project, self.project_data)
