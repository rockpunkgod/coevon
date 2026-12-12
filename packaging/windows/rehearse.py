"""Exercise offline installation, update and rollback strictly in a fresh private root."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()


def main():
    p=argparse.ArgumentParser()
    p.add_argument("release_a",type=Path)
    p.add_argument("release_b",type=Path)
    p.add_argument("--scratch-parent",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--desktop-map", type=Path, help="Exercise the installed GUI using a private copy of this map")
    args=p.parse_args()
    args.scratch_parent.mkdir(exist_ok=True,parents=True)
    rows={}
    with tempfile.TemporaryDirectory(dir=args.scratch_parent,prefix="install-rehearsal-") as tmp:
        base=Path(tmp)
        root=base/"user-apps"/"ArchMap-Rust"
        untouched=base/"legacy-fixture"
        untouched.mkdir()
        marker=untouched/"retain.txt"
        marker.write_bytes(b"existing installation sentinel")
        def stem(payload):
            return "coevon" if (payload/"coevon.exe").is_file() else "archmap"
        def manager(folder):
            return folder/(stem(folder/"payload")+"-install.exe")
        for name,archive in (("a",args.release_a),("b",args.release_b)):
            expected=archive.with_suffix(".zip.sha256").read_text("ascii").split()[0]
            assert digest(archive)==expected
            with zipfile.ZipFile(archive) as z:
                z.extractall(base/name)
            rows[name]={"archive_sha256":expected,"manifest_sha256":digest(base/name/"payload/manifest.json")}
            payload = base/name/"payload"
            dependencies = json.loads((payload/"third-party/dependencies.json").read_text("utf8"))
            assert all(entry["notices"] and entry["checksum"] for entry in dependencies)
            for entry in dependencies:
                for notice in entry["notices"]:
                    path = payload/"third-party"/notice["file"]
                    assert digest(path) == path.stem
            program = stem(payload)
            rows[name].update({
                "cli_sha256": digest(payload/f"{program}.exe"),
                "desktop_sha256": digest(payload/f"{program}-desktop.exe"),
                "desktop_library_sha256": digest(payload/f"{program}-desktop.dll") if (payload/f"{program}-desktop.dll").is_file() else None,
                "host_sha256": digest(payload/f"{program}-host.exe") if (payload/f"{program}-host.exe").is_file() else None,
                "installer_sha256": digest(manager(base/name)),
                "cbm_sha256": digest(payload/"tools/cbm-0.9.0/codebase-memory-mcp.exe"),
                "cargo_dependencies_with_notices": len(dependencies),
            })
        def run(exe,root,*cmd,ok=True):
            r=subprocess.run([exe,"--root",root,*cmd],capture_output=True)
            if (r.returncode==0)!=ok:raise RuntimeError(f"Unexpected rc={r.returncode}: {r.stderr.decode(errors='replace')}")
            return r.stdout.decode("utf8")
        a=manager(base/"a")
        b=manager(base/"b")
        run(a,untouched,"install",ok=False)
        assert marker.read_bytes()==b"existing installation sentinel" and list(untouched.iterdir())==[marker]
        run(a,root,"install","--expected-manifest-sha256",rows["a"]["manifest_sha256"])
        mgr=root/("Coevon.exe" if (root/"Coevon.exe").is_file() else "ArchMap Rust.exe")
        def status():return json.loads(run(mgr,root,"status"))
        assert status()["current"]==rows["a"]["manifest_sha256"]
        run(mgr,root,"verify")
        # Exercise the installed CLI through the same version selector as users.
        rows["cli_a"]=run(mgr,root,"launch","--cli","--","--version").strip()
        run(b,root,"install")
        # A previously installed format-1 launcher must still open the upgraded CLI.
        if mgr.name == "ArchMap Rust.exe":
            assert run(mgr,root,"launch","--cli","--","--version").startswith("coevon ")
        mgr=root/"Coevon.exe"
        run(mgr,root,"verify")
        assert status()["current"]==rows["b"]["manifest_sha256"] and status()["previous"]==rows["a"]["manifest_sha256"]
        rows["cli_b"]=run(mgr,root,"launch","--cli","--","--version").strip()
        # Two candidates can report the same version, so the selected files must be each package's own.
        def selected():
            current=root/"releases"/status()["current"]
            return digest(current/(stem(current)+".exe"))
        assert selected() == rows["b"]["cli_sha256"] != rows["a"]["cli_sha256"]
        if args.desktop_map:
            fixture = base/"gui-fixture"/"docs"/"arch-map.json"
            fixture.parent.mkdir(parents=True)
            shutil.copyfile(args.desktop_map, fixture)
            env = os.environ.copy()
            # Outside the project: Coevon refuses to keep its activity inside the code it works on.
            env["ARCHMAP_DESKTOP_STATE"] = str(base/"gui-state"/"desktop-state.json")
            env["ARCHMAP_LEGACY_DATA_DIR"] = str(base/"gui-state"/"earlier-version")
            env["ARCHMAP_TASK_ROOT"] = str(base/"gui-state"/"tasks")
            env["ARCHMAP_ACTIVITY_ROOT"] = str(base/"gui-state"/"activity")
            start = ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                     str(Path(__file__).with_name("desktop-smoke.ps1").resolve()),
                     str(mgr), str(root/"releases"/rows["b"]["manifest_sha256"]/"coevon-desktop.exe"),
                     str(fixture)]
            result = subprocess.run(start, cwd=fixture.parent.parent, env=env, capture_output=True,
                                    text=True, encoding="utf8", errors="replace", timeout=40)
            if result.returncode:
                raise RuntimeError(result.stderr)
            rows["desktop"] = json.loads(result.stdout)
        run(mgr,root,"rollback")
        assert status()["current"]==rows["a"]["manifest_sha256"]
        run(mgr,root,"verify")
        assert run(mgr,root,"launch","--cli","--","--version").strip() == rows["cli_a"]
        assert selected() == rows["a"]["cli_sha256"]
        # Corrupt the inactive *fixture* candidate. A failed switch must preserve A.
        bad=root/"releases"/rows["b"]["manifest_sha256"]/"coevon.exe"
        bad.write_bytes(b"damaged test artifact")
        run(mgr,root,"rollback",ok=False)
        assert status()["current"]==rows["a"]["manifest_sha256"]
        rows.update({"old_install_sentinel_preserved":True,"upgrade_verified":True,"rollback_verified":True,
                     "corrupt_rollback_refused":True})
    args.report.write_text(json.dumps(rows,indent=2)+"\n","utf8")
    print(json.dumps(rows))


if __name__=="__main__":
    main()

