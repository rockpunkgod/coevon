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
   On macOS, open the extracted `Coevon.app` on its matching architecture.
   This preview is not Developer ID signed or notarized.

Git is needed for project and worktree operations. Do not remove the files beside the
launcher or inside the macOS bundle. No system-wide install is performed. Automated
stage execution remains disabled on both platforms until Unix confinement is verified.
