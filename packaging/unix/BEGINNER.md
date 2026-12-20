# Local Unix Feature Map preview

This development preview opens the native Feature Map on macOS (AppKit) or
Linux (GTK 3). It is not a signed release or proof of execution isolation.
Use a disposable project with a reviewed map. The preview does not include
external model clients or the optional code reader. Treat the impact list as
suggestions, not write permissions.

Build on the same operating system and architecture where you will run it.
Requirements: the repository's Rust toolchain, Git, and Python 3.11+. Linux
uses the distribution Python at `/usr/bin/python3` with PyGObject and GTK 3.
macOS needs the Xcode Command Line Tools. Fetch the locked dependencies once,
then build and stage in a directory that does not already exist:

```sh
cargo fetch --locked
cargo build --locked --offline --release -p archmap-cli -p archmap-host
python3 packaging/unix/beginner_preview.py --bin-dir target/release --out ./beginner-preview
```

Launch the staged native window, keeping its adjacent files together:

```sh
# macOS
./beginner-preview/Coevon.app/Contents/MacOS/coevon-desktop --repo "/path/to/repo" --map "/path/to/map.json"
# Linux
./beginner-preview/coevon-desktop --repo "/path/to/repo" --map "/path/to/map.json"
```

The separate Feature Map CI exercises the staged CLI/read-only MCP, the real
host startup protocol, and the packaged native UI on hosted runners. It does
not publish an installer, start a model, change a user checkout, or verify
sandbox enforcement. On the combined preview branch this lane is separate from
the existing native desktop and confinement checks.
