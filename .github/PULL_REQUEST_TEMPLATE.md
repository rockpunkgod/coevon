## Summary

<!-- Briefly describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix
- [ ] New feature / importer / extractor
- [ ] Documentation / README / demo
- [ ] Translation (`assets/i18n/*.ftl`)
- [ ] CI / build / packaging

## Verification Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace --locked` passes
- [ ] `coevon --map docs/arch-map.json --repo . check` passes
- [ ] If `win/` was modified: `dotnet build win/ArchMap.csproj -c Release -r win-x64 --self-contained true` passes
- [ ] If `desktop/mac/` was modified: `swift build -c release --package-path desktop/mac` passes
- [ ] If `desktop/gnome/` was modified: `cargo build --release --manifest-path desktop/gnome/Cargo.toml` passes
- [ ] If any window or `assets/i18n` was modified: `cargo test --locked --manifest-path desktop/core/Cargo.toml` passes
- [ ] No silent Git mutations introduced
