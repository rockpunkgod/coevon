# Contributing to Coevon

**English** · [简体中文](CONTRIBUTING.zh-CN.md)

Thank you for your interest in contributing to **Coevon**! Whether you are fixing a bug, adding a new project config importer, improving translations, or sharpening the UI and Rust engine, your help is welcome.

---

## Development Setup

### Prerequisites
- **Rust** toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`rustfmt` and `clippy` components included).
- For a desktop window, only what your system needs:
  - Windows (`win/`): the **.NET 10 SDK** (`10.0.x`) on Windows 10/11 x64.
  - macOS (`desktop/mac/`): **Xcode** or its command-line tools, with Swift 5.9 or later.
  - Linux (`desktop/gnome/`): **GTK 4.14** and **libadwaita 1.5** with their headers (Debian and Ubuntu: `libgtk-4-dev libadwaita-1-dev`).
- **Python 3.12+** (for legacy contract tests in `tests/` and the packaging scripts in `packaging/`).
- **Git 2.38+**.

> **Working on the Rust CLI only?** You only need the Rust toolchain — `crates/archmap-core`, `crates/archmap-infra`, `crates/archmap-runtime`, and `crates/archmap-cli` build and test without any desktop window.

### Common Commands

```powershell
# 1. Check formatting and lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 2. Run Rust unit & integration tests
cargo test --workspace --locked

# 3. Verify Coevon's own architecture map (dogfooding)
cargo run --locked -p archmap-cli -- --map docs/arch-map.json --repo . check

# 4. Build the desktop window of your system
dotnet build win/ArchMap.csproj -c Release -r win-x64 --self-contained true   # Windows
swift build -c release --package-path desktop/mac                             # macOS
cargo build --release --manifest-path desktop/gnome/Cargo.toml                # Linux

# 4b. Check that the three windows still have the same features (any system)
cargo test --locked --manifest-path desktop/core/Cargo.toml

# 5. Run Python contract tests
python -m unittest discover -s tests -p "test_*.py" -v
```

---

## Repository Layout

```text
crates/
  archmap-core      # Schema 2 graph model, stable IDs, anchor drift, TeamRun & ownership
  archmap-infra     # Code facts (CBM 0.9.0 / clangd), Git, SQLite ledger, agent adapters
  archmap-runtime   # RunCoordinator orchestration, isolated worktrees, receipts & ff-merge
  archmap-cli       # CLI commands, JSON errors, exit codes & MCP stdio server
  archmap-host      # Desktop host protocol & state projection
  archmap-install   # Isolated-folder installer, SHA-256 verification & rollback
win/                # The Windows window: WinUI 3 + Win2D, C#
desktop/
  mac               # The macOS window: AppKit, Swift
  gnome             # The Linux window: GTK 4 + libadwaita, Rust
  core              # Map model, layout and drawing of the Linux window, and the test that compares all three
  (desktop/macos, desktop/linux and desktop/beginner-linux are the earlier previews. They stay until
   the new windows pass the same full-workflow acceptance.)
assets/i18n/        # Shared Mozilla Fluent (.ftl) translation bundles (6 UN languages)
docs/               # Architecture map (docs/arch-map.json), specs, and interactive demo
packaging/          # Release builders, install scripts and their checks, for each system
tests/              # Contract and smoke tests
```

---

## High-Impact Ways to Contribute

**Start here, no Rust or Swift needed:** nobody has yet run a real task on macOS or Linux with a signed-in AI account. [Run one and tell us how it went](docs/real-run.md).

1. **New Project Config Importers**: Help `coevon first-map` auto-detect more ecosystems (e.g., Kubernetes/Helm, Terraform, Bazel, Xcode, Android Gradle, ESP-IDF).
2. **UI Translations (`assets/i18n/*.ftl`)**: Coevon uses Mozilla Fluent bundles shared by the engine and all three windows. Improving `es.ftl`, `fr.ftl`, `ru.ftl`, `ar.ftl`, `en.ftl`, or `zh-CN.ftl` is a great first PR.
3. **Cross-Repo Link Extractors**: Extend cross-repo inference (gRPC, GraphQL, Kafka, NATS, MQTT, Redis streams).
4. **Bug Reports with Minimal Repros**: If `coevon first-map` or `coevon impact` misclassifies a repo, open an issue with the language, directory layout, and command output.

---

## Pull Request Guidelines

1. **Fork & branch** from `main` using a descriptive branch name (`fix/...`, `feat/...`, `docs/...`, `i18n/...`).
2. **Keep changes scoped**: One logical change per PR. Avoid mixing unrelated formatting edits with behavior changes.
3. **Update `docs/arch-map.json` when adding new modules or stages**: Run `coevon --map docs/arch-map.json --repo . check` to verify all code anchors remain valid.
4. **Pass all local checks** before opening your PR (`cargo fmt`, `cargo clippy`, `cargo test`, `coevon check`, and the build of any window you touched).
   A new request or wording in `win/` needs its counterpart in `desktop/mac` and `desktop/gnome`: the test in `desktop/core` fails without it. See [the desktop app on each system](docs/coevon-native-desktop.md).
5. **No silent Git mutations**: Any feature touching Git must preserve Coevon's core invariant — never run silent `commit`, `stash`, `reset`, or `rebase` on a user's workspace.

---

## Code of Conduct

Be respectful, constructive, and evidence-driven. Focus feedback on code, architecture, and user impact.
