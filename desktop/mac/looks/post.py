"""Leaves pictures in a check run of this repository: small JPEGs, in pieces, as its annotations. `post.py NAME FOLDER`"""
import base64, json, os, pathlib, subprocess, sys, urllib.request

name, folder = sys.argv[1], pathlib.Path(sys.argv[2])
base = f"https://api.github.com/repos/{os.environ['GITHUB_REPOSITORY']}/check-runs"

def ask(method, url, body):
    r = urllib.request.Request(url, json.dumps(body).encode(), method=method, headers={
        "Authorization": f"Bearer {os.environ['GH_TOKEN']}", "Accept": "application/vnd.github+json"})
    with urllib.request.urlopen(r) as f:
        return json.load(f)

notes = []
for p in sorted(folder.glob("*.png")):
    small = p.with_suffix(".jpg")
    subprocess.run(["sips", "-s", "format", "jpeg", "-s", "formatOptions", "60", "--resampleWidth", "1500", str(p), "--out", str(small)],
                   check=True, stdout=subprocess.DEVNULL)
    words = base64.b64encode(small.read_bytes()).decode()
    pieces = [words[i:i + 60000] for i in range(0, len(words), 60000)]
    for i, piece in enumerate(pieces):
        notes.append({"path": p.name, "start_line": i + 1, "end_line": i + 1, "annotation_level": "notice", "title": f"{i + 1}/{len(pieces)}", "message": piece})
for p in sorted(folder.glob("*.log")):
    words = base64.b64encode(p.read_bytes()[-40000:]).decode()
    notes.append({"path": p.name, "start_line": 1, "end_line": 1, "annotation_level": "notice", "title": "1/1", "message": words or "-"})
run = ask("POST", base, {"name": name, "head_sha": os.environ["HEAD"], "status": "in_progress"})
for i in range(0, max(len(notes), 1), 10):
    ask("PATCH", f"{base}/{run['id']}", {"output": {"title": f"{len(notes)} pieces", "summary": "Pictures of the window on a real Mac, for looking over.", "annotations": notes[i:i + 10]}})
ask("PATCH", f"{base}/{run['id']}", {"status": "completed", "conclusion": "neutral"})
print(run["id"], len(notes))
