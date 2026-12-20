"""Offline structure tests; the production writer creates the synthetic tarballs."""
import contextlib
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import plistlib
import struct
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "packaging/unix"))
import package_desktop as preview
sys.path.pop(0)


LABELS = {
    "linux-x86_64": ("x86_64-unknown-linux-musl", 62),
    "linux-arm64": ("aarch64-unknown-linux-musl", 183),
    "macos-x86_64": ("x86_64-apple-darwin", 0x01000007),
    "macos-arm64": ("aarch64-apple-darwin", 0x0100000C),
}
MAC_UI = "Coevon.app/Contents/MacOS/Coevon"
MAC_HOST = "Coevon.app/Contents/Helpers/coevon-host"
MAC_INFO = "Coevon.app/Contents/Info.plist"
LINUX_UI = "coevon-desktop"
LINUX_HOST = "libexec/coevon-host"
LINUX_CLIENT = "libexec/coevon_desktop.py"
LICENSE = b"Fixture-only license text\n"
INFO = {"CFBundlePackageType": "APPL", "CFBundleExecutable": "Coevon",
        "CFBundleIdentifier": "io.github.rockpunkgod.Coevon", "LSMinimumSystemVersion": "15.0",
        "CFBundleShortVersionString": preview.preview_version().split("-", 1)[0]}


def packed_version(version):
    major, minor, patch_number = version
    return (major << 16) | (minor << 8) | patch_number


def macos_build_version(version=(15, 0, 0), *, platform=1, tool_count=1, tools=True):
    command = struct.pack("<6I", 0x32, 32 if tools else 24, platform, packed_version(version), 0, tool_count)
    return command + (struct.pack("<II", 3, packed_version((15, 0, 0))) if tools else b"")


def macos_legacy_version(version, command=0x24):
    return struct.pack("<4I", command, 16, packed_version(version), 0)


def macos_binary(label, commands, *, count=None, table_bytes=None, file_type=2):
    contents = b"".join(commands)
    return struct.pack("<8I", 0xFEEDFACF, LABELS[label][1], 0, file_type,
                       len(commands) if count is None else count,
                       len(contents) if table_bytes is None else table_bytes, 0, 0) + contents


def native_header(label, *, host=False):
    cpu = LABELS[label][1]
    if label.startswith("macos-"):
        # A real command for each form, and an unrelated, well-sized native command.
        part = (macos_legacy_version((11, 0, 0) if cpu == 0x0100000C else (10, 12, 0))
                if host else macos_build_version())
        return macos_binary(label, [struct.pack("<II16s", 0x1B, 24, bytes(16)), part])
    return b"\x7fELF\x02\x01" + bytes(12) + cpu.to_bytes(2, "little") + bytes(44)


def reader_bytes(label):
    part = (macos_binary(label, [macos_build_version((14, 0, 0) if label.endswith("arm64") else (15, 0, 0))])
            if label.startswith("macos-") else native_header(label))
    return part + f"fixture reader for {label}".encode("ascii")


class PreviewArchives(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="coevon preview archive 验收 ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        real_pin = preview.pin
        self.custom_reader = {}

        def synthetic_pin(label, target):
            table, reader = real_pin(label, target)
            expected = self.custom_reader.get(label, reader_bytes(label))
            return table, reader | {"binary_sha256": hashlib.sha256(expected).hexdigest()}

        patcher = patch.object(preview, "pin", side_effect=synthetic_pin)
        patcher.start()
        self.addCleanup(patcher.stop)

    def update_outer(self, archive):
        archive.with_suffix(".gz.sha256").write_bytes(
            preview.manifest_bytes({archive.name: preview.sha(archive)})
        )

    def archive(self, label="linux-x86_64", *, edit=None, executables=None, keep_manifest=False):
        stage = Path(tempfile.mkdtemp(dir=self.root)) / 'stage'
        stage.mkdir()
        host = MAC_HOST if label.startswith("macos-") else LINUX_HOST
        reader = Path(host).parent / "tools/cbm-0.9.0/codebase-memory-mcp"
        def write(rel, data):
            path = stage / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        write(host, native_header(label, host=True))
        write(reader, self.custom_reader.get(label, reader_bytes(label)))
        for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
            write(reader.with_name(name), LICENSE)
        for item in ("LICENSE", "NOTICE", "DESKTOP-PREVIEW.md"):
            write(item, LICENSE)
        write("third-party/dependencies.json", b"[]\n")
        write("third-party/texts/" + hashlib.sha256(LICENSE).hexdigest() + ".txt", LICENSE)
        if label.startswith("macos-"):
            ui = MAC_UI
            write(MAC_UI, native_header(label))
            write(MAC_INFO, plistlib.dumps(INFO))
        else:
            ui = LINUX_UI
            write(LINUX_UI, (preview.ROOT / "packaging/unix/launch_desktop_linux.sh").read_bytes())
            write(LINUX_CLIENT, (preview.ROOT / "desktop/linux/coevon_desktop.py").read_bytes())

        def manifest():
            write("SHA256SUMS", preview.manifest_bytes({
                p.relative_to(stage).as_posix(): preview.sha(p)
                for p in stage.rglob("*") if p.is_file() and p.name != "SHA256SUMS"
            }))

        if keep_manifest:
            manifest()
        if edit:
            edit(stage)
        if not keep_manifest:
            manifest()
        top = f"Coevon-DesktopPreview-{preview.preview_version()}-{label}"
        path = stage.parent / f"{top}.tar.gz"
        preview.write_tar(stage, top, path, 1700000000,
                          {ui, host, reader.as_posix()} if executables is None else executables)
        self.update_outer(path)
        return path

    def test_four_labels_and_paths_without_launch(self):
        self.assertEqual({k: v[0] for k, v in preview.LABELS.items()}, {k: v[0] for k, v in LABELS.items()})
        for label in LABELS:
            with self.subTest(label=label):
                root = self.root
                archive = self.archive(label)
                before = sorted(root.rglob("*"))
                with patch.object(preview, "run", side_effect=AssertionError("archive must never run")):
                    checked = preview.verify_preview(archive, label)
                self.assertEqual(sorted(root.rglob("*")), before)
                self.assertEqual(checked["entry_point"], MAC_UI if label.startswith("macos-") else LINUX_UI)
                self.assertEqual(checked["host"], MAC_HOST if label.startswith("macos-") else LINUX_HOST)
                self.assertEqual(checked["reader"], (Path(checked["host"]).parent /
                                 "tools/cbm-0.9.0/codebase-memory-mcp").as_posix())
                self.assertEqual(checked["sha256"], preview.sha(archive))
                self.assertTrue(checked["archive_structure_verified"])
                if label.startswith("macos-"):
                    self.assertEqual(checked["macos_short_version"], INFO["CFBundleShortVersionString"])
                    native = label.endswith("arm64")
                    self.assertEqual(checked["macos_declared_minimum"], "15.0")
                    self.assertEqual(checked["macos_binary_minimums"], {
                        "app": "15.0", "host": "11.0" if native else "10.12",
                        "reader": "14.0" if native else "15.0",
                    })
                else:
                    self.assertNotIn("macos_short_version", checked)
                    self.assertNotIn("macos_declared_minimum", checked)
                    self.assertNotIn("macos_binary_minimums", checked)
                self.assertFalse(checked["gui_launched"])
                self.assertFalse(checked["provider_execution_verified"])

    def test_marketing_version_uses_numeric_workspace_components_only(self):
        for label in ("macos-arm64", "macos-x86_64"):
            with self.subTest(label=label), patch.object(preview, "preview_version", return_value="4.5.6-rc.2"):
                for value in ("4.5.6", None, 4, "0.1.0", "4.5", "4.5.6-rc.2"):
                    with self.subTest(value=value):
                        info = INFO.copy()
                        if value is None:
                            del info["CFBundleShortVersionString"]
                        else:
                            info["CFBundleShortVersionString"] = value
                        archive = self.archive(label, edit=lambda stage: (stage / MAC_INFO).write_bytes(plistlib.dumps(info)))
                        if value == "4.5.6":
                            checked = preview.verify_preview(archive, label)
                            self.assertEqual(checked["macos_short_version"], "4.5.6")
                            self.assertIn("4.5.6-rc.2", checked["archive"])
                        else:
                            with self.assertRaisesRegex(preview.PreviewError, "CFBundleShortVersionString"):
                                preview.verify_preview(archive, label)

    def test_cli_is_verify_only(self):
        archive = self.archive()
        output = io.StringIO()
        with patch.object(sys, "argv", ["package_desktop.py", "--label", "linux-x86_64", "--verify", str(archive)]), \
                patch.object(preview, "stage_desktop", side_effect=AssertionError("would build a package")), \
                contextlib.redirect_stdout(output):
            preview.main()
        self.assertTrue(json.loads(output.getvalue())["archive_structure_verified"])

    def test_wrong_label_outer_digest_and_missing_sidecar(self):
        archive = self.archive()
        with self.assertRaisesRegex(preview.PreviewError, "selected label"):
            preview.verify_preview(archive, "linux-arm64")
        sidecar = archive.with_suffix(".gz.sha256")
        sidecar.write_bytes(preview.manifest_bytes({archive.name: "0" * 64}))
        with self.assertRaisesRegex(preview.PreviewError, "does not match"):
            preview.verify_preview(archive, "linux-x86_64")
        sidecar.unlink()
        with self.assertRaisesRegex(preview.PreviewError, "matching .sha256"):
            preview.verify_preview(archive, "linux-x86_64")

    def test_manifest_must_cover_the_actual_payload_exactly(self):
        archive = self.archive(keep_manifest=True, edit=lambda stage: (stage / "NOTICE").write_bytes(b"changed\n"))
        with self.assertRaisesRegex(preview.PreviewError, "SHA256SUMS does not match exactly"):
            preview.verify_preview(archive, "linux-x86_64")
        archive = self.archive(keep_manifest=True,
                               edit=lambda stage: (stage / "SHA256SUMS").write_bytes(b"0" * 64 + b"  LICENSE\n"))
        with self.assertRaisesRegex(preview.PreviewError, "SHA256SUMS does not match exactly"):
            preview.verify_preview(archive, "linux-x86_64")

    def test_malformed_layout_denies_even_with_rebuilt_checksums(self):
        cases = (
            (lambda s: (s / "coevon").write_bytes(b"unexpected CLI file"), "Unexpected preview payload"),
            (lambda s: (s / LINUX_UI).unlink(), "Missing required preview"),
            (lambda s: (s / LINUX_UI).write_bytes(b"altered launcher"), "differs from this checkout"),
            (lambda s: (s / LINUX_CLIENT).write_bytes(b"altered GTK source"), "differs from this checkout"),
            (lambda s: (s / LINUX_HOST).write_bytes(native_header("linux-arm64")), "wrong platform or CPU"),
            (lambda s: (s / "libexec/tools/cbm-0.9.0/codebase-memory-mcp").write_bytes(b"other reader"),
             "not the selected label's pinned reader"),
        )
        for edit, message in cases:
            with self.subTest(message=message):
                archive = self.archive(edit=edit)
                with self.assertRaisesRegex(preview.PreviewError, message):
                    preview.verify_preview(archive, "linux-x86_64")
        archive = self.archive(executables=set())
        with self.assertRaisesRegex(preview.PreviewError, "Wrong preview file permissions"):
            preview.verify_preview(archive, "linux-x86_64")
        archive = self.archive("macos-arm64", edit=lambda stage: (stage / MAC_INFO).write_bytes(
            plistlib.dumps(INFO | {"CFBundleExecutable": "Wrong"})))
        with self.assertRaisesRegex(preview.PreviewError, "AppKit bundle metadata"):
            preview.verify_preview(archive, "macos-arm64")

    def test_macos_declaration_cannot_be_missing_ambiguous_or_below_preview_floor(self):
        label = "macos-arm64"
        missing = {key: value for key, value in INFO.items() if key != "LSMinimumSystemVersion"}
        cases = [
            plistlib.dumps(missing),
            plistlib.dumps(INFO | {"LSMinimumSystemVersionByArchitecture": {"arm64": "12.0"}}),
            plistlib.dumps(INFO).replace(b"</dict>", b"<key>LSMinimumSystemVersion</key><string>15.0</string></dict>"),
        ]
        cases.extend(plistlib.dumps(INFO | {"LSMinimumSystemVersion": value})
                     for value in (True, 15, 15.0, [], "15", "014.0", "15.0.0.0", "15.0beta", "15.256", "65536.0"))
        for body in cases:
            with self.subTest(body=body[-200:]):
                archive = self.archive(label, edit=lambda stage: (stage / MAC_INFO).write_bytes(body))
                with self.assertRaisesRegex(preview.PreviewError, "LSMinimumSystemVersion|Duplicate AppKit"):
                    preview.verify_preview(archive, label)

        # Lowering every synthetic executable does not lower the policy floor.
        lower = macos_binary(label, [macos_legacy_version((14, 0, 0))])
        self.custom_reader[label] = lower

        def set_lower(stage):
            for name in (MAC_UI, MAC_HOST):
                (stage / name).write_bytes(lower)
            (stage / MAC_INFO).write_bytes(plistlib.dumps(INFO | {"LSMinimumSystemVersion": "14.9.9"}))

        with self.assertRaisesRegex(preview.PreviewError, r"must cover the Mac preview floor 15\.0$"):
            preview.verify_preview(self.archive(label, edit=set_lower), label)

    def test_macos_floor_compares_all_three_binaries_and_patch_versions(self):
        label = "macos-x86_64"
        high = macos_binary(label, [macos_build_version((15, 2, 3), tool_count=0, tools=False)])
        for role, name in (("app", MAC_UI), ("host", MAC_HOST), ("reader", None)):
            with self.subTest(role=role):
                self.custom_reader.clear()
                if name is None:
                    self.custom_reader[label] = high

                def update(stage, declared="15.2"):
                    if name:
                        (stage / name).write_bytes(high)
                    (stage / MAC_INFO).write_bytes(plistlib.dumps(
                        INFO | {"LSMinimumSystemVersion": declared}, fmt=plistlib.FMT_BINARY))

                with self.assertRaisesRegex(preview.PreviewError, r"must cover the Mac preview floor 15\.2\.3$"):
                    preview.verify_preview(self.archive(label, edit=update), label)
                precise = preview.verify_preview(self.archive(label, edit=lambda stage: update(stage, "15.2.3")),
                                                 label)
                self.assertEqual(precise["macos_declared_minimum"], "15.2.3")
                self.assertEqual(precise["macos_binary_minimums"][role], "15.2.3")

    def test_macos_executable_command_tables_fail_closed_with_valid_manifest(self):
        label = "macos-arm64"
        good = macos_build_version()
        cases = (
            ("wrong CPU", macos_binary("macos-x86_64", [good]), "wrong platform or CPU"),
            ("fat magic", b"\xca\xfe\xba\xbe" + native_header(label)[4:], "wrong platform or CPU"),
            ("dylib", macos_binary(label, [good], file_type=6), "executable or load-command bounds"),
            ("empty table", macos_binary(label, []), "executable or load-command bounds"),
            ("unmatched bounded table", macos_binary(label, [good], table_bytes=1 << 20) + bytes((1 << 20) - len(good) + 8),
             "unmatched command-table bytes"),
            ("oversize table", macos_binary(label, [good], table_bytes=(1 << 20) + 8) + bytes(1 << 20),
             "executable or load-command bounds"),
            ("table beyond file", macos_binary(label, [good], table_bytes=len(good) + 8),
             "executable or load-command bounds"),
            ("count beyond table", macos_binary(label, [good], count=4097), "executable or load-command bounds"),
            ("truncated command", macos_binary(label, [good], count=2), "Incomplete Mach-O load command"),
            ("trailing table bytes", macos_binary(label, [good, bytes(8)], count=1), "unmatched command-table bytes"),
            ("bad alignment", macos_binary(label, [struct.pack("<II", 0x1B, 12) + bytes(4)]),
             "Invalid Mach-O load-command size"),
            ("zero command size", macos_binary(label, [struct.pack("<II", 0x1B, 0)]),
             "Invalid Mach-O load-command size"),
            ("unbounded command size", macos_binary(label, [struct.pack("<II", 0x1B, 0xFFFFFFF8)]),
             "Invalid Mach-O load-command size"),
            ("no minimum version", macos_binary(label, [struct.pack("<II16s", 0x1B, 24, bytes(16))]),
             "Missing Mach-O minimum"),
            ("empty version", macos_binary(label, [macos_legacy_version((0, 0, 0))]), "invalid Mach-O minimum"),
            ("duplicate modern", macos_binary(label, [good, good]), "Ambiguous or invalid"),
            ("mixed two minimums", macos_binary(label, [good, macos_legacy_version((15, 0, 0))]),
             "Ambiguous or invalid"),
            ("iOS", macos_binary(label, [macos_build_version(platform=2)]), "Expected a Mac build-version"),
            ("old iOS even with Mac version", macos_binary(label, [good, macos_legacy_version((15, 0, 0), 0x25)]),
             "non-Mac platform version command"),
            ("build tool count", macos_binary(label, [macos_build_version(tool_count=2)]), "valid tool records"),
            ("short build version", macos_binary(label, [struct.pack("<4I", 0x32, 16, 1, packed_version((15, 0, 0)))]),
             "Incomplete Mach-O build-version"),
            ("oversize legacy", macos_binary(label, [struct.pack("<6I", 0x24, 24, packed_version((15, 0, 0)), 0, 0, 0)]),
             "Invalid legacy Mac version command"),
        )
        for name, content, message in cases:
            with self.subTest(name=name):
                archive = self.archive(label, edit=lambda stage: (stage / MAC_UI).write_bytes(content))
                with self.assertRaisesRegex(preview.PreviewError, message):
                    preview.verify_preview(archive, label)

        self.custom_reader[label] = macos_binary("macos-x86_64", [good])
        with self.assertRaisesRegex(preview.PreviewError, "wrong platform or CPU"):
            preview.verify_preview(self.archive(label), label)

    @unittest.skipUnless(os.name == "posix", "captures arguments using POSIX test doubles")
    def test_macos_build_sets_same_floor_in_swift_target_and_plist(self):
        # Run the actual script with test doubles, not Apple's compiler or a GUI.
        tools = self.root / "tools"
        tools.mkdir()
        for name, script in {
            "uname": 'case $1 in -s) echo Darwin ;; -m) echo "$FIXTURE_ARCH" ;; *) exit 3 ;; esac\n',
            "xcrun": 'printf "%s\\n" "$@" > "$FIXTURE_ARGV"\n'
                     'while [ "$1" != "-o" ]; do shift || exit 4; done\n'
                     'printf synthetic > "$2"\n',
            "plutil": 'test "$1" = -lint && test -f "$2"\n',
        }.items():
            tool = tools / name
            tool.write_text("#!/bin/sh\nset -eu\n" + script, encoding="ascii")
            tool.chmod(0o755)
        host = self.root / "coevon-host"
        host.write_text("synthetic\n")
        host.chmod(0o755)
        capture = self.root / "compiler-arguments"
        env = os.environ | {"PATH": f"{tools}:{os.defpath}", "FIXTURE_ARGV": str(capture)}
        for machine in ("arm64", "x86_64"):
            with self.subTest(machine=machine):
                app = self.root / f"{machine} preview.app"
                result = subprocess.run(["sh", preview.ROOT / "desktop/macos/build.sh", host, app],
                                        env=env | {"FIXTURE_ARCH": machine}, capture_output=True, timeout=8)
                self.assertEqual(result.returncode, 0, result.stderr)
                args = capture.read_text().splitlines()
                info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
                self.assertEqual(info["LSMinimumSystemVersion"], "15.0")
                self.assertEqual(info["CFBundleShortVersionString"], INFO["CFBundleShortVersionString"])
                self.assertEqual(info["CFBundleVersion"], "1")
                self.assertEqual(args[:5], ["--sdk", "macosx", "swiftc", "-target",
                                           f"{machine}-apple-macosx{info['LSMinimumSystemVersion']}"])
                self.assertEqual(args[-2:], ["-o", str(app / "Contents/MacOS/Coevon")])
        bad = self.root / "unsupported.app"
        result = subprocess.run(["sh", preview.ROOT / "desktop/macos/build.sh", host, bad],
                                env=env | {"FIXTURE_ARCH": "i386"}, capture_output=True, timeout=8)
        self.assertEqual(result.returncode, 2)
        self.assertFalse(bad.exists())

    def test_duplicate_file_and_internal_symlink_are_refused(self):
        archive = self.archive()
        unpacked = gzip.decompress(archive.read_bytes())
        self.assertNotEqual(len(unpacked), 0)
        for duplicate in (True, False):
            tmp = archive.with_name("rebuild.tar.gz")
            with tarfile.open(archive, "r:gz") as source, tarfile.open(
                tmp, "w:gz", format=tarfile.USTAR_FORMAT
            ) as destination:
                for item in source:
                    destination.addfile(item, source.extractfile(item) if item.isreg() else None)
                member = tarfile.TarInfo(archive.name.removesuffix(".tar.gz") + "/LICENSE")
                if duplicate:
                    member.size = 1
                    destination.addfile(member, io.BytesIO(b"x"))
                else:
                    member.name = member.name.removesuffix("LICENSE") + "notice-link"
                    member.type = tarfile.SYMTYPE
                    member.linkname = "LICENSE"
                    destination.addfile(member)
            archive.write_bytes(tmp.read_bytes())
            self.update_outer(archive)
            with self.assertRaisesRegex(preview.PreviewError, "Duplicate" if duplicate else "file type"):
                preview.verify_preview(archive, "linux-x86_64")
            archive.write_bytes(gzip.compress(unpacked, mtime=0))

    def test_incomplete_archive_padding_and_compressed_budget(self):
        archive = self.archive()
        raw = gzip.decompress(archive.read_bytes())
        for changed in (raw[:-1], raw + b"extra data"):
            archive.write_bytes(gzip.compress(changed, mtime=0))
            self.update_outer(archive)
            with self.assertRaisesRegex(preview.PreviewError, "end padding or trailing payload"):
                preview.verify_preview(archive, "linux-x86_64")
        with patch.object(preview, "MAX_ARCHIVE", 1), self.assertRaisesRegex(preview.PreviewError, "supported size"):
            preview.verify_preview(archive, "linux-x86_64")


if __name__ == "__main__":
    unittest.main()
