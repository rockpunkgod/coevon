"""Download (or take a local copy of) the pinned code reader, CBM 0.9.0, and check every byte before it is used.

    python3 packaging/unix/fetch_cbm.py --label linux-x86_64 --dest "$RUNNER_TEMP/cbm"
    python3 packaging/unix/fetch_cbm.py --label darwin-arm64 --dest cbm --archive codebase-memory-mcp-darwin-arm64.tar.gz

--label takes a CBM label (darwin-arm64, linux-amd64-portable, ...) or a Coevon package label (macos-arm64,
linux-x86_64, ...). The archive digest and the digest of the program inside it come from packaging/cbm-0.9.0.json.
DEST receives only the program (mode 0755), LICENSE and THIRD_PARTY_NOTICES.md. Python 3.9+ standard library only.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import sys
import tarfile
import tempfile
import time
import urllib.request
import zipfile

PINS = Path(__file__).resolve().parents[1] / "cbm-0.9.0.json"


def fail(message):
    print(f"fetch_cbm: {message}", file=sys.stderr)
    sys.exit(1)


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def pinned(label):
    """The pin entry for a CBM or Coevon label, with the CBM label it was found under."""
    table = json.loads(PINS.read_text("utf8"))
    platforms = table["platforms"]
    if label in platforms:
        return table, label, platforms[label]
    for name, entry in platforms.items():
        if entry["coevon"] == label:
            return table, name, entry
    fail(f"unknown label {label!r}; expected one of {', '.join(sorted(platforms))}")


def download(url, target):
    if not url.startswith("https://"):
        fail(f"refusing a download that is not https: {url}")
    last = None
    for attempt in range(1, 4):
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "coevon-packaging"})
            with urllib.request.urlopen(request, timeout=60) as response, open(target, "wb") as out:
                # A redirect to plain http would defeat the point of fetching over https.
                if not response.geturl().startswith("https://"):
                    fail(f"download was redirected away from https: {response.geturl()}")
                shutil.copyfileobj(response, out, 1 << 20)
            return
        except OSError as error:
            last = error
            print(f"fetch_cbm: download attempt {attempt} failed: {error}", file=sys.stderr)
            if attempt < 3:
                time.sleep(2 * attempt)
    fail(f"could not download {url}: {last}")


def safe_name(name):
    """Archive member names must stay inside the extraction folder on every platform."""
    if not name or "\\" in name or "\x00" in name:
        return False
    path = PurePosixPath(name)
    # "." and "./" have no parts at all; the pinned archives have no such entry, so it is refused like any odd name.
    if not path.parts or path.is_absolute() or ":" in path.parts[0]:
        return False
    return all(part not in ("", "..") for part in path.parts)


def extract_tar(archive, into):
    with tarfile.open(archive, "r:gz") as tar:
        members = tar.getmembers()
        for member in members:
            if not safe_name(member.name):
                fail(f"unsafe name in archive: {member.name!r}")
            if not (member.isfile() or member.isdir()):
                fail(f"archive holds something other than files and folders: {member.name!r}")
        if hasattr(tarfile, "data_filter"):
            tar.extractall(into, members=members, filter="data")
        else:  # Python releases before the extraction filters; the checks above already refuse links and devices.
            tar.extractall(into, members=members)


def extract_zip(archive, into):
    with zipfile.ZipFile(archive) as zf:
        for info in zf.infolist():
            if not safe_name(info.filename.rstrip("/")):
                fail(f"unsafe name in archive: {info.filename!r}")
        zf.extractall(into)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--label", required=True)
    parser.add_argument("--dest", type=Path, required=True)
    parser.add_argument("--archive", type=Path, help="use this local archive instead of downloading")
    args = parser.parse_args()

    table, label, pin = pinned(args.label)
    name = pin["url"].rsplit("/", 1)[1]
    args.dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".cbm-", dir=args.dest) as tmp:
        work = Path(tmp)
        if args.archive:
            if not args.archive.is_file():
                fail(f"no archive at {args.archive}")
            archive = args.archive
        else:
            archive = work / name
            download(pin["url"], archive)
        actual = sha256(archive)
        if actual != pin["archive_sha256"]:
            fail(f"{archive.name} is not the pinned CBM {table['version']} {label} archive (sha256 {actual})")
        unpacked = work / "unpacked"
        unpacked.mkdir()
        if name.endswith(".zip"):
            extract_zip(archive, unpacked)
        else:
            extract_tar(archive, unpacked)

        binary = unpacked / pin["binary"]
        if not binary.is_file() or binary.is_symlink():
            fail(f"the archive has no {pin['binary']}")
        if not (unpacked / "LICENSE").is_file():
            fail("the archive has no LICENSE")
        actual = sha256(binary)
        if actual != pin["binary_sha256"]:
            fail(f"{pin['binary']} inside the archive is not the pinned program (sha256 {actual})")

        for file in [pin["binary"], *table["notices"]]:
            source = unpacked / file
            if not source.is_file():
                continue
            os.chmod(source, 0o755 if file == pin["binary"] else 0o644)
            os.replace(source, args.dest / file)
    print(f"Verified CBM {table['version']} ({label}) in {args.dest}")


if __name__ == "__main__":
    main()
