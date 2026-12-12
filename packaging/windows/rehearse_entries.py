"""Run the public Windows installer commands against a private Start menu fixture."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("archive", type=Path)
    parser.add_argument("--scratch-parent", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--desktop-map", type=Path, help="Also exercise the native project lookup and desktop with System32-only PATH")
    a = parser.parse_args()
    a.scratch_parent.mkdir(exist_ok=True, parents=True)
    expected = a.archive.with_suffix(".zip.sha256").read_text("ascii").split()[0]
    assert sha(a.archive) == expected
    env = os.environ.copy()
    env["PATH"] = str(Path(os.environ["SystemRoot"])/"System32")
    env["PYTHONPATH"] = ""
    env["DOTNET_ROOT"] = ""
    rows = {"archive_sha256": expected, "path_set_to_system32_only": True}
    with tempfile.TemporaryDirectory(dir=a.scratch_parent, prefix="shortcut-rehearsal-") as tmp:
        area = Path(tmp)
        package = area/"release files"
        with zipfile.ZipFile(a.archive) as zip_file:
            zip_file.extractall(package)
        cli = package/"payload/coevon.exe"
        root = area/"App Programs"/"Coevon"
        menu = area/"Start Menu"/"Programs"
        menu.mkdir(parents=True)
        old = menu/"架构地图.lnk"
        old.write_bytes(b"legacy shortcut sentinel")
        def run(exe, *cmd, expected_success=True, environment=env):
            r = subprocess.run([exe, *cmd], cwd=area, env=environment, capture_output=True, timeout=45)
            if (r.returncode == 0) != expected_success:
                raise RuntimeError((r.stderr+r.stdout).decode("utf8",errors="replace"))
            return r.stdout.decode("utf8",errors="replace")
        release = json.loads((package/"payload/manifest.json").read_bytes())["release"]
        assert run(package/"coevon-install.exe", "--version").strip() == f"coevon-install {release}"
        opts = ["--install-root", root, "--programs-dir", menu]
        run(cli, "install-app", *opts, "--expected-manifest-sha256", sha(package/"payload/manifest.json"))
        manager = root/"Coevon.exe"
        link = menu/"Coevon.lnk"
        original = sha(link)
        run(manager, "launch", "--cli", "--", "shortcut", *opts)
        assert sha(link) == original
        assert old.read_bytes() == b"legacy shortcut sentinel"
        run(manager, "verify")
        selection = json.loads(run(manager, "status"))
        outcome = run(manager, "launch", "--cli", "--", "--version").strip()
        assert outcome == f"coevon {release}", outcome
        # An installed CLI must use its own reader, even on a build machine
        # with a developer override or a previous installation.
        clean = {**env, "LOCALAPPDATA": str(area/"profile")}
        for key in ("COEVON_CBM", "ARCHMAP_CBM"):
            clean.pop(key, None)
        source = area/"sample"
        source.mkdir()
        (source/"entry.c").write_text("int main(void) { return 0; }\n", "ascii")
        (source/"types.h").write_text("typedef int count_t;\n", "ascii")
        draft = area/"sample.json"
        run(manager, "launch", "--cli", "--", "--repo", source, "first-map", "--out", draft, environment=clean)
        run(manager, "launch", "--cli", "--", "--repo", source, "--map", draft, "check", environment=clean)
        coverage = json.loads(draft.read_bytes())["draft"]["coverage"]
        assert coverage["files"] == 2 and coverage["anchored"] == 1, coverage
        assert coverage["without_functions"] == ["types.h"], coverage
        rows["bundled_indexer"] = True
        assert {f.name for f in menu.iterdir()} == {old.name,link.name}
        # Re-read through Windows Script Host, an independent shell-link consumer.
        env["ARCHMAP_FIXTURE_LINK"] = str(link)
        shell = Path(os.environ["SystemRoot"])/"System32/WindowsPowerShell/v1.0/powershell.exe"
        actual = run(shell, "-NoProfile", "-NonInteractive", "-Command",
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:ARCHMAP_FIXTURE_LINK);"
            "[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);"
            "[Console]::WriteLine((@{target=$s.TargetPath;cwd=$s.WorkingDirectory;args=$s.Arguments;icon=$s.IconLocation}|ConvertTo-Json -Compress))")
        info = json.loads(actual)
        assert Path(info["target"]).samefile(manager)
        assert Path(info["cwd"]).samefile(root) and info["args"] == ""
        # The shortcut shows the selected release's own icon, kept beside the launcher.
        icon_path, _, icon_index = info["icon"].rpartition(",")
        assert Path(icon_path).samefile(root/"Coevon.ico") and icon_index == "0", info["icon"]
        assert sha(root/"Coevon.ico") == sha(root/"releases"/selection["current"]/"Assets"/"archmap.ico")
        if a.desktop_map:
            fixture = area/"workspace"/"docs"/"arch-map.json"
            fixture.parent.mkdir(parents=True)
            shutil.copyfile(a.desktop_map, fixture)
            graph = json.loads(fixture.read_text("utf-8-sig"))
            first = next(n["id"] for s in graph["stages"] for n in s["nodes"])
            output = run(manager, "launch", "--cli", "--", "--map", fixture, "criteria", first)
            assert first in output
            env["ARCHMAP_DESKTOP_STATE"] = str(area/"gui-state.json")
            env["ARCHMAP_LEGACY_DATA_DIR"] = str(area/"earlier-version")
            env["ARCHMAP_TASK_ROOT"] = str(area/"tasks")
            env["ARCHMAP_ACTIVITY_ROOT"] = str(area/"activity")
            desktop = root/"releases"/selection["current"]/"coevon-desktop.exe"
            probe = Path(__file__).with_name("desktop-smoke.ps1").resolve()
            rows["desktop"] = json.loads(run(shell, "-NoProfile", "-NonInteractive", "-File", probe, manager, desktop, fixture))
            rows["criteria_from_installed_cli"] = first
        link.write_bytes(b"unrelated user-owned shortcut")
        run(cli, "shortcut", *opts, expected_success=False)
        assert link.read_bytes() == b"unrelated user-owned shortcut" and old.read_bytes() == b"legacy shortcut sentinel"
        rows.update({"cli":outcome, "manifest_sha256":selection["current"], "install_app_exit":0,
                     "shortcut_exit":0, "independent_shell_link_target_and_workdir_verified":True,
                     "shortcut_icon_is_the_selected_release_icon":True,
                     "repeat_keeps_link":True, "legacy_shortcut_untouched":True, "conflict_preserved":True})
    a.report.write_text(json.dumps(rows, indent=2)+"\n","utf8")
    print(json.dumps(rows))


if __name__ == "__main__":
    main()

