# 参与 Coevon 贡献

[English](CONTRIBUTING.md) · **简体中文**

欢迎参与 **Coevon** 的开源建设！无论是修复 Bug、补充新的项目配置导入器、完善多语言文案，还是优化 Rust 内核与三个系统的桌面端，都非常欢迎提交 Issue 或 Pull Request。

---

## 本地开发环境

### 依赖准备
- **Rust 工具链**：版本固定在 [`rust-toolchain.toml`](rust-toolchain.toml)（需包含 `rustfmt` 与 `clippy`）。
- 编译桌面窗口时，只需要自己系统的那一套：
  - Windows（`win/`）：**.NET 10 SDK（`10.0.x`）**，Windows 10/11 x64。
  - macOS（`desktop/mac/`）：**Xcode** 或它的命令行工具，Swift 5.9 或更新。
  - Linux（`desktop/gnome/`）：**GTK 4.14** 和 **libadwaita 1.5** 及其开发包（Debian、Ubuntu 上是 `libgtk-4-dev libadwaita-1-dev`）。
- **Python 3.12+**：用于运行 `tests/` 中的契约测试及 `packaging/` 下的打包脚本。
- **Git 2.38+**。

> **只改 Rust CLI 或内核？** 只需要 Rust 工具链即可独立编译和测试 `archmap-core`、`archmap-infra`、`archmap-runtime` 与 `archmap-cli`，不依赖任何桌面窗口。

### 常用开发与验证命令

```powershell
# 1. 检查代码格式与 Clippy 静态分析
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 2. 运行 Rust 单元测试与集成测试
cargo test --workspace --locked

# 3. 校验 Coevon 自身的架构地图（Dogfooding）
cargo run --locked -p archmap-cli -- --map docs/arch-map.json --repo . check

# 4. 编译自己系统的桌面窗口
dotnet build win/ArchMap.csproj -c Release -r win-x64 --self-contained true   # Windows
swift build -c release --package-path desktop/mac                             # macOS
cargo build --release --manifest-path desktop/gnome/Cargo.toml                # Linux

# 4b. 核对三个窗口的功能仍然一样（任何系统都能跑）
cargo test --locked --manifest-path desktop/core/Cargo.toml

# 5. 运行 Python 契约测试
python -m unittest discover -s tests -p "test_*.py" -v
```

`desktop/macos`、`desktop/linux`、`desktop/beginner-linux` 是旧的预览版。等新窗口通过同样的全链路验收，再把它们删掉。

---

## 最欢迎的贡献方向

**从这里开始，不用会写 Rust 或 Swift：**还没有人在 macOS 或 Linux 上用登录过的 AI 账号跑完一个真实任务。[跑一次，告诉我们结果](docs/real-run.zh-CN.md)。

1. **新增项目配置导入器**：扩展 `coevon first-map` 对更多生态的自动识别（如 Kubernetes/Helm、Gradle、ESP-IDF、Bazel、Xcode 等）。
2. **界面多语言翻译（`assets/i18n/*.ftl`）**：Coevon 使用 Mozilla Fluent（引擎和三个窗口共用同一份 `.ftl`），欢迎完善 `en.ftl`、`zh-CN.ftl`、`es.ftl`、`fr.ftl`、`ru.ftl`、`ar.ftl`。
3. **跨仓库连接推断器**：扩展 gRPC、GraphQL、Kafka、MQTT、NATS 等跨仓库调用/消息链识别。
4. **真实仓库的边界用例反馈**：如果 `coevon first-map` 或 `impact` 在某个公开仓库上识别不准，欢迎附语言与复现命令提 Issue。

---

## 提交 Pull Request 规范

1. 从 `main` 分支切出语义清晰的特性分支（`fix/...`、`feat/...`、`docs/...`、`i18n/...`）。
2. 保持改动边界清晰，单个 PR 聚焦一件事，不混入无关的格式改动。
3. 若新增了核心模块或阶段，请同步更新 [`docs/arch-map.json`](docs/arch-map.json) 并运行 `coevon check` 确保全部代码锚点有效。
4. 提交前确保本地通过 `cargo fmt`、`cargo clippy`、`cargo test` 与 `coevon check`（改了哪个窗口，就编译哪个窗口）。`win/` 里新增的请求或文案，`desktop/mac` 和 `desktop/gnome` 也要有，否则 `desktop/core` 的测试会失败，见[各系统的桌面版](docs/coevon-native-desktop.md)。
5. **坚守零静默 Git 原则**：任何涉及 Git 的改动都不得在未经用户显式确认的情况下静默执行 `commit`、`stash`、`reset` 或 `rebase`。
