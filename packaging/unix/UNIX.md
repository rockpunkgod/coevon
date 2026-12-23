# Coevon for macOS and Linux

This archive holds the Coevon window, the `coevon` command, the background service both share (`coevon-host`), the pinned code reader (CBM 0.9.0, MIT) and the license texts of everything inside. Builds exist for macOS (Apple silicon and Intel) and for Linux on x86_64 and arm64.

- The command and the service need macOS 11 or later, or any Linux distribution: the Linux builds are static.
- The window needs macOS 12 or later, or a Linux desktop with GTK 4.14 and libadwaita 1.5 (Ubuntu 24.04, Debian 13, Fedora 40 or later). On a Linux computer without them, the installer sets up everything else and says which packages are missing. Install those and run it again to add the window.

## Install

The usual way downloads the latest release, checks it and installs it for the current user. It needs no sudo, Rust or Python.

```sh
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh
```

To install from this archive without a network, keep the `.sha256` file from the release next to it and run the script that comes inside:

```sh
tar -xzf Coevon-<version>-<platform>.tar.gz
sh Coevon-<version>-<platform>/install.sh --archive Coevon-<version>-<platform>.tar.gz
```

Options: `--version X` installs a given release, `--prefix DIR` installs somewhere other than `~/.local`, and `--no-modify-path` leaves your shell's startup file alone (or set `COEVON_NO_MODIFY_PATH=1`). Where github.com is slow or blocked, set `COEVON_DOWNLOAD_BASE` to a mirror of the release downloads (files under `<base>/v<version>/`) and give `--version`. Run `install.sh --help` for the full list.

The installer checks the archive against its SHA-256 file and every file inside against `SHA256SUMS`, and tries the new `coevon` once. Only then does it replace anything; if it stops half way, it puts the previous installation back. If your shell does not find `coevon` yet, it adds one line marked `# added by Coevon installer` to `~/.zshrc`, `~/.bashrc`, fish's `conf.d/coevon.fish` or `~/.profile`. For bash on macOS it uses the first of `~/.bash_profile`, `~/.bash_login` and `~/.profile` that exists, the one bash reads, and creates `~/.bash_profile` only when there is none. Open a new terminal afterwards.

## The window

On a Mac, open Coevon from `~/Applications`. The app is signed ad hoc, not with an Apple developer account. The installer's copy opens normally. If you unpack the archive in a browser download instead, macOS asks you to allow it once under System Settings, Privacy & Security.

On Linux, open Coevon from the applications menu, or run `coevon-desktop`.

## Use

```sh
coevon map .          # draw the repository in this folder and open the map in your browser
coevon .              # the same
coevon map ~/code/app --no-open
coevon mcp-config     # connect Claude Code, Codex and Cursor
```

Git is needed to read Git checkouts. A plain folder works without it.

## Portable use

You can also run it straight from the extracted folder, with no installation. `coevon` finds `tools/cbm-0.9.0` next to itself:

```sh
./Coevon-<version>-<platform>/coevon map ~/code/app
```

## What goes where

| Path | Contents |
|---|---|
| `~/.local/bin/coevon` | the program, a real file, so agent settings that name it stay valid after upgrades |
| `~/.local/bin/coevon-host` | the background service of the window |
| macOS: `~/Applications/Coevon.app` | the window (with `--prefix`, it stays in `DIR/share/coevon/`) |
| Linux: `~/.local/bin/coevon-desktop` | the window, with its menu entry and picture in `~/.local/share/applications` and `~/.local/share/icons` |
| `~/.local/share/coevon/` | the code reader in `tools/cbm-0.9.0/`, licenses, this file, `install.sh` and the `receipt` that lists what was installed |
| macOS: `~/Library/Application Support/Coevon` | saved maps (`maps/`), settings and records |
| macOS: `~/Library/Caches/Coevon` | caches |
| Linux: `~/Coevon/maps` | saved maps; a visible folder, because browsers installed as snaps cannot open hidden ones |
| Linux: `${XDG_STATE_HOME:-~/.local/state}/coevon` | settings and records |
| Linux: `${XDG_CACHE_HOME:-~/.cache}/coevon` | caches |

`COEVON_PREFIX` (or `--prefix`) moves the rows above that are under `~/.local`. `COEVON_HOME` puts all of Coevon's data in one folder, and `COEVON_MAPS` moves the saved maps. Coevon writes nothing into the repositories it reads.

## Upgrade

Run the install command again. It replaces the program and the code reader in place. A running `coevon` keeps working, and agent settings do not change. If the installed release is already the latest, it says so and changes nothing.

## Uninstall

```sh
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh -s -- --uninstall
# or, without a network:
sh ~/.local/share/coevon/install.sh --uninstall
```

The uninstaller first removes the `coevon` entry from your coding agents' settings (`coevon mcp-config --remove`). It then removes only the files its receipt lists, plus the PATH line it added (and the startup file itself if the installer created it and nothing else is in it). Your saved maps, settings and caches stay unless you add `--purge`.
