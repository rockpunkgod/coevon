# Coevon native desktop preview

This is a CI/development preview, not the one-line CLI installer or a stable release.
The native window, its matching host and the pinned code reader are in the same archive.

1. Select the build for your operating system and `uname -m`. On Linux, `aarch64` is
   labelled `arm64`; on macOS the labels are `arm64` and `x86_64`.
2. Keep the archive and its `.sha256` file together. Verify it from that directory
   with `sha256sum -c <archive>.sha256` on Linux or `shasum -a 256 -c <archive>.sha256`
   on macOS. Extract with `tar -xzf <archive>`.
3. On Linux, use your distribution's Python 3 at `/usr/bin/python3` with its GTK 3
   introspection bindings (Debian/Ubuntu: `python3-gi` and `gir1.2-gtk-3.0`).
   From a working Wayland or X11 session, run `./coevon-desktop` in the extracted directory. Optional:
   `./coevon-desktop --map "/path/to/map.json" --repo "/path/to/repo"`.
   The AppKit desktop preview targets macOS 15.0 or later on its matching architecture.
   This is the package's declared floor, not certification for every Mac or a
   promise that an unsigned download opens through Gatekeeper. The preview is
   not Developer ID signed or notarized.

Git is needed for project and worktree operations. Do not remove the files beside the
launcher or inside the macOS bundle. No system-wide install is performed. Automated
stage execution remains disabled on both platforms until Unix confinement is verified.

### Offline archive check

From the checkout that built the preview, Python 3.11 or later can check a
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
A checksum alongside the archive is not a signing identity.

The [native preview CI](../../.github/workflows/desktop-native-preview.yml)
also extracts the archives into a fresh directory and runs the actual entries.
The macOS tests run the extracted executable in an isolated repository, then
drive the same packaged app with XCUITest; this is not a first download test
under Gatekeeper. Linux tests start the packaged launcher with a clean home
and GTK dependencies under Xvfb, then exercise the bundled client and host.
That covers an X11 window, not every Linux distribution or Wayland compositor.
Neither test changes the preview's signing, installation, or automatic
execution support.
