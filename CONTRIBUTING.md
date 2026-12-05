# Contributing to Coevon

**English** · [简体中文](CONTRIBUTING.zh-CN.md)

Thank you for your interest in contributing to **Coevon**! Whether you are fixing a bug, adding a new project config importer, improving translations, or sharpening the UI and Rust engine, your help is welcome.

---

## Development Setup

### Prerequisites
- **Rust** toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`rustfmt` and `clippy` components included).
- **.NET 10 SDK** (`10.0.x`) on **Windows 10/11 x64** (required only for building the WinUI 3 desktop client in `win/`).
- **Python 3.12+** (for legacy contract tests in `tests/` and Windows packaging scripts in `packaging/windows/`).
- **Git 2.38+**.

> **Working on the Rust CLI only?** You only need the Rust toolchain — `crates/archmap-core`, `crates/archmap-infra`, `crates/archmap-runtime`, and `crates/archmap-cli` build and test independently of WinUI 3.

### Common Commands

```powershell
# 1. Check formatting and lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 2. Run Rust unit & integration tests
cargo test --workspace --locked

# 3. Verify Coevon's own architecture map (dogfooding)
cargo run --locked -p archmap-cli -- --map docs/arch-map.json --repo . check

# 4. Build the WinUI 3 desktop app (Windows x64)
dotnet build win/ArchMap.csproj -c Release -r win-x64 --self-contained true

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
win/                # Native Windows 11 WinUI 3 + Win2D desktop client
assets/i18n/        # Shared Mozilla Fluent (.ftl) translation bundles (6 UN languages)
docs/               # Architecture map (docs/arch-map.json), specs, and interactive demo
packaging/windows/  # Self-contained release builder and verification scripts
tests/              # Contract and smoke tests
```

---

## High-Impact Ways to Contribute

1. **New Project Config Importers**: Help `archmap first-map` auto-detect more ecosystems (e.g., Kubernetes/Helm, Terraform, Bazel, Xcode, Android Gradle, ESP-IDF).
2. **UI Translations (`assets/i18n/*.ftl`)**: Coevon uses Mozilla Fluent bundles shared between Rust and WinUI 3. Improving `es.ftl`, `fr.ftl`, `ru.ftl`, `ar.ftl`, `en.ftl`, or `zh-CN.ftl` is a great first PR.
3. **Cross-Repo Link Extractors**: Extend cross-repo inference (gRPC, GraphQL, Kafka, NATS, MQTT, Redis streams).
4. **Bug Reports with Minimal Repros**: If `archmap first-map` or `archmap impact` misclassifies a repo, open an issue with the language, directory layout, and command output.

---

## Pull Request Guidelines

1. **Fork & branch** from `main` using a descriptive branch name (`fix/...`, `feat/...`, `docs/...`, `i18n/...`).
2. **Keep changes scoped**: One logical change per PR. Avoid mixing unrelated formatting edits with behavior changes.
3. **Update `docs/arch-map.json` when adding new modules or stages**: Run `archmap --map docs/arch-map.json --repo . check` to verify all code anchors remain valid.
4. **Pass all local checks** before opening your PR (`cargo fmt`, `cargo clippy`, `cargo test`, `archmap check`, and `dotnet build` if you touched `win/`).
5. **No silent Git mutations**: Any feature touching Git must preserve Coevon's core invariant — never run silent `commit`, `stash`, `reset`, or `rebase` on a user's workspace.

---

## Code of Conduct

Be respectful, constructive, and evidence-driven. Focus feedback on code, architecture, and user impact.
