"""Offline structure tests; the production writer creates the synthetic tarballs."""
import contextlib
import gzip
import hashlib
import io
import json
from pathlib import Path
import plistlib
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
        "CFBundleIdentifier": "io.github.rockpunkgod.Coevon"}


def native_header(label):
    cpu = LABELS[label][1]
    if label.startswith("macos-"):
        return b"\xcf\xfa\xed\xfe" + cpu.to_bytes(4, "little") + bytes(24)
    return b"\x7fELF\x02\x01" + bytes(12) + cpu.to_bytes(2, "little") + bytes(44)


def reader_bytes(label):
    return native_header(label) + f"fixture reader for {label}".encode("ascii")


class PreviewArchives(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="coevon preview archive 验收 ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        real_pin = preview.pin

        def synthetic_pin(label, target):
            table, reader = real_pin(label, target)
            return table, reader | {"binary_sha256": hashlib.sha256(reader_bytes(label)).hexdigest()}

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
        write(host, native_header(label))
        write(reader, reader_bytes(label))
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
                self.assertFalse(checked["gui_launched"])
                self.assertFalse(checked["provider_execution_verified"])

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
