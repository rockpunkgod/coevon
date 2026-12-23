# The desktop app on each system

Windows, macOS and Linux each have a window written for that system. They have the same features, because they share the
engine and because tests compare what each window can do.

## How it is put together

| | Windows | macOS | Linux |
|---|---|---|---|
| Window | [`win/`](../win), WinUI 3 in C# | [`desktop/mac`](../desktop/mac), AppKit in Swift | [`desktop/gnome`](../desktop/gnome), GTK 4 and libadwaita in Rust |
| Needs | Windows 11 x64 | macOS 12, Apple silicon or Intel | GTK 4.14 and libadwaita 1.5: Ubuntu 24.04, Debian 13, Fedora 40 or later; x86_64 or arm64 |
| Follows the system in | Mica, tray, toast notifications, Ctrl shortcuts | menu bar, sheets, sidebar and toolbar, Finder, ⌘ shortcuts | header bar, adaptive split views, portals, Files, Ctrl shortcuts |
| Comes in | the ZIP | `Coevon.app`, with the command | the archive, with the command |

- **Engine.** `coevon-host` owns tasks, rules, Git operations and every decision. Each window talks to it with the same messages
  over standard input and output. There is no local server and no web view.
- **Reading and drawing the map.** [`desktop/core`](../desktop/core) does it for Linux in Rust, and
  [`CoevonCore`](../desktop/mac/Sources/CoevonCore) for macOS in Swift: they read the map, lay out and draw the graph as shapes, and
  pick the words. Neither knows anything of GTK or AppKit.
- **Words.** All three read the same files in [`assets/i18n`](../assets/i18n), in six languages. An id that ends in `-unix`, `-finder` or
  `-files` replaces the Windows wording where the system differs.

## How they stay the same

[`desktop/core/tests/parity.rs`](../desktop/core/tests/parity.rs) reads the sources of all three windows and fails when

- the Windows window asks the engine for something that the macOS or Linux window never asks for, or
- it says something that the others never say, unless [`words-elsewhere.txt`](../desktop/core/tests/words-elsewhere.txt) gives the reason.

So a feature added on Windows alone does not pass. The macOS and Linux windows are also compared line by line: a
[Rust program](../desktop/core/examples/trace.rs) and a [Swift test](../desktop/mac/Tests/CoevonCoreTests/TraceTests.swift) write down
every sentence, position and shape they make of the same maps, and the [Mac window workflow](../.github/workflows/mac-window.yml) fails
when one line differs. The tests cannot tell whether a page looks right. For that,
[`desktop/mac/looks`](../desktop/mac/looks) goes through the window on a real Mac in GitHub Actions and takes pictures.

## What differs

- **Claude Proxy Guard** checks a proxy and firewall set up on Windows. It is for Windows only, and the other windows do not mention it.
- **Antigravity (`agy`)** as a reviewer is accepted for one verified Windows build only.
- **AI runs, tests and trial copies on macOS and Linux** start only after Coevon has checked, on that computer, that Codex's sandbox keeps
  writes inside the copy, that it keeps the network off, and that Stop ends every process. If a check fails, the window says which one
  and does not start the run. The checks themselves run in the [agent sandbox workflow](../.github/workflows/agent-sandbox.yml).
- **The Mac app is signed ad hoc**, without an Apple developer account, and is not notarized. The one-line installer's copy opens
  normally. A copy unpacked from a browser download has to be allowed once in System Settings.

## Build from source

```sh
cargo build --release -p archmap-cli -p archmap-host

# macOS
swift build -c release --package-path desktop/mac

# Linux (Debian and Ubuntu: libgtk-4-dev libadwaita-1-dev)
cargo build --release --manifest-path desktop/gnome/Cargo.toml
```

The window looks for `coevon` and `coevon-host` beside itself. From a build tree, name them:

```sh
ARCHMAP_CLI=$PWD/target/release/coevon ARCHMAP_HOST=$PWD/target/release/coevon-host \
  desktop/gnome/target/release/coevon-desktop --map docs/arch-map.json
```

On a Mac the program is `desktop/mac/.build/release/coevon-desktop`. Outside `Coevon.app` it also has to be told where its words and its
sample are: `ARCHMAP_WORDS=$PWD/assets/i18n ARCHMAP_SAMPLE=$PWD/desktop/core/sample`.

[UNIX.md](../packaging/unix/UNIX.md) covers installing, updating and removing the packages.
