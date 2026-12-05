# 参与 Coevon 贡献

[English](CONTRIBUTING.md) · **简体中文**

欢迎参与 **Coevon** 的开源建设！无论是修复 Bug、补充新的项目配置导入器、完善多语言文案，还是优化 Rust 内核与 WinUI 3 桌面端，都非常欢迎提交 Issue 或 Pull Request。

---

## 本地开发环境

### 依赖准备
- **Rust 工具链**：版本固定在 [`rust-toolchain.toml`](rust-toolchain.toml)（需包含 `rustfmt` 与 `clippy`）。
- **.NET 10 SDK（`10.0.x`）**：仅在编译 `win/` 下的 Windows 原生 WinUI 3 桌面客户端时需要（Windows 10/11 x64）。
- **Python 3.12+**：用于运行 `tests/` 中的契约测试及 `packaging/windows/` 打包脚本。
- **Git 2.38+**。

> **只改 Rust CLI 或内核？** 只需要 Rust 工具链即可独立编译和测试 `archmap-core`、`archmap-infra`、`archmap-runtime` 与 `archmap-cli`，不依赖 WinUI 3。

### 常用开发与验证命令

```powershell
# 1. 检查代码格式与 Clippy 静态分析
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 2. 运行 Rust 单元测试与集成测试
cargo test --workspace --locked

# 3. 校验 Coevon 自身的架构地图（Dogfooding）
cargo run --locked -p archmap-cli -- --map docs/arch-map.json --repo . check

# 4. 编译 WinUI 3 原生桌面端（Windows x64）
dotnet build win/ArchMap.csproj -c Release -r win-x64 --self-contained true

# 5. 运行 Python 契约测试
python -m unittest discover -s tests -p "test_*.py" -v
```

---

## 最欢迎的贡献方向

1. **新增项目配置导入器**：扩展 `archmap first-map` 对更多生态的自动识别（如 Kubernetes/Helm、Gradle、ESP-IDF、Bazel、Xcode 等）。
2. **界面多语言翻译（`assets/i18n/*.ftl`）**：Coevon 使用 Mozilla Fluent（Rust 与 WinUI 3 共用同一份 `.ftl`），欢迎完善 `en.ftl`、`zh-CN.ftl`、`es.ftl`、`fr.ftl`、`ru.ftl`、`ar.ftl`。
3. **跨仓库连接推断器**：扩展 gRPC、GraphQL、Kafka、MQTT、NATS 等跨仓库调用/消息链识别。
4. **真实仓库的边界用例反馈**：如果 `archmap first-map` 或 `impact` 在某个公开仓库上识别不准，欢迎附语言与复现命令提 Issue。

---

## 提交 Pull Request 规范

1. 从 `main` 分支切出语义清晰的特性分支（`fix/...`、`feat/...`、`docs/...`、`i18n/...`）。
2. 保持改动边界清晰，单个 PR 聚焦一件事，不混入无关的格式改动。
3. 若新增了核心模块或阶段，请同步更新 [`docs/arch-map.json`](docs/arch-map.json) 并运行 `archmap check` 确保全部代码锚点有效。
4. 提交前确保本地通过 `cargo fmt`、`cargo clippy`、`cargo test` 与 `archmap check`（修改 `win/` 时同步验证 `dotnet build`）。
5. **坚守零静默 Git 原则**：任何涉及 Git 的改动都不得在未经用户显式确认的情况下静默执行 `commit`、`stash`、`reset` 或 `rebase`。
