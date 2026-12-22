# Coevon native desktop preview

This is a CI/development preview, not the one-line CLI installer or a stable release.
The native window, its matching host and the pinned code reader are in the same archive.

### Choose the archive and record where it came from

1. In the repository's [Actions runs](https://github.com/rockpunkgod/coevon/actions),
   open **Native desktop preview** for the exact commit under review. Confirm the
   branch, full commit SHA and platform job; record the run link and artifact name.
   Select the unexpired `native-preview-…` artifact for that platform job.
   A runner suffix names the Actions download, not the package target. Keep
   downloads from different jobs in separate directories.
   A `confinement-diagnostic-failure-…` contains only a report, not an app.
   If the matching package is absent, stop: an older green run, the local
   Feature Map build and a tagged CLI archive are not that candidate.
2. Match the label to the target OS and CPU before downloading. On a Mac, use a
   native terminal: `uname -m` should be `arm64` on Apple Silicon or `x86_64` on
   Intel; the labels are `macos-arm64` and `macos-x86_64`. On Linux,
   `aarch64` is labelled `arm64`.
3. Keep the tarball and its `.sha256` from the same artifact together. Run
   the offline archive check below before extracting. Record the verified JSON's
   `sha256`: it identifies the tarball, not the Actions download ZIP, and does not
   identify its publisher. Then extract it with `tar -xzf <archive>` into a fresh
   test directory.

### Open it in a disposable checkout

- **macOS:** Check `sw_vers -productVersion` and `sw_vers -buildVersion` and
  record both with the CPU and the tarball's SHA-256. The preview baseline is
  macOS 15.0; check the archive's `macos_declared_minimum` below for the actual
  declared floor. Open the extracted `Coevon.app` normally from Finder. The
  preview is not Developer ID signed or notarized. If macOS blocks opening,
  record the warning and stop rather than changing system security settings.
- **Linux:** Use `/usr/bin/python3` with its GTK 3 introspection bindings
  (on Debian/Ubuntu, `python3-gi` and `gir1.2-gtk-3.0`). From a working Wayland
  or X11 session, run `./coevon-desktop` in the extracted directory. Optional:
  `./coevon-desktop --map "/path/to/map.json" --repo "/path/to/repo"`.

Git is needed for project and worktree operations. Do not remove the files beside the
launcher or inside the macOS bundle. No system-wide install is performed. Automated
stage execution remains disabled on both platforms until Unix confinement is verified.

### Offline archive check

From a checkout of the run's exact commit, Python 3.11 or later can check a
preview tarball and its adjacent checksum without extracting it or running the
desktop, host, or reader:

    python3 -B packaging/unix/package_desktop.py --label linux-x86_64 --verify /path/to/Coevon-DesktopPreview-1.1.0-linux-x86_64.tar.gz

Use the archive's label (`linux-x86_64`, `linux-arm64`, `macos-x86_64` or
`macos-arm64`); the verifier does not need a machine of that architecture.
It checks the archive name, exact file manifest and permissions, package
layout, native entry point CPU headers, and the pinned code reader digest.
For macOS, the Finder version must match the workspace version's numeric
major.minor.patch. Prerelease suffixes stay in the archive name.
The declared floor must cover the macOS 15 preview baseline and
the actual Mach-O minimum versions for the app, host, and pinned reader.
The JSON reports those versions, not runtime or Gatekeeper compatibility.

The native preview CI extracts the archives into a fresh directory and runs
the actual entries. On macOS, the preview matrix uses macOS 15 on Intel and
Apple Silicon. Read the OS version and build in the matching job rather than
inferring coverage from the declared floor. The jobs run the extracted
executable and drive the same package with XCUITest in an isolated repository;
this is not a first download test under Gatekeeper. The separate **macOS 26
isolation comparison (preview only)** runs only the disposable isolation
fixture. It does not open a packaged app or upload a preview, and is not
macOS 26 desktop acceptance.

Linux tests start the packaged launcher with a clean home and GTK dependencies
under Xvfb, then exercise the bundled client and host.
That covers an X11 window, not every Linux distribution or Wayland compositor.
Neither test changes the preview's signing, installation, or automatic
execution support.

### Linux CI cohorts

The native preview keeps Ubuntu 24.04 GTK compatibility separate from the Ubuntu
26.04 strict-fixture jobs, on both x86_64 and ARM64. Each job builds and opens
its own extracted package. A 24.04 package may have an `unsupported` fixture
receipt; its GTK result does not certify confinement. A CI artifact ending in
`-ubuntu-26.04-strict` requires **both** the packaged GTK workflow and the
unchanged disposable read-only and workspace-write checks to pass on the same
runner. If the strict fixture is unsupported or fails, no package is uploaded
from that job; its sanitized diagnostic may still be available.

The suffix names the CI artifact, not a new package target. Check the run's
exact commit and architecture. This does not establish production provider
safety, process lifecycle coverage for that commit, or a result for QEMU guests.
