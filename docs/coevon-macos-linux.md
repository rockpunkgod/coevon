# Coevon 适配 macOS 和 Linux

> 这是 2026-12-14 的规划，讲命令行、网页和安装，原文保留。当时说“不装桌面窗口”，后来改了：macOS 和 Linux 现在各有自己的窗口，见[各系统的桌面版](coevon-native-desktop.md)。

2026-12-14 定稿。分支 `claude/coevon-macos-linux-3acff9`（从 main 的 ab28f3e 开）。

职务：规划和验收由 Claude Code（claude-opus-5-5）负责；实施也由 Claude Code 做（多代理流程，每块独立复核）。用户原话：“你自己来吧，codex没额度了”。

## 0. 为谁做

在 macOS 和 Linux 上用 Claude Code、Codex 或 Cursor 改真实项目的开发者（发布方案里原本的“观众”，HN 和 X 上的多数人）。他们不装桌面窗口，只用命令行、浏览器和自己的 Agent。

## 1. 用户原话和要达到的

> 接下来我希望把coevon适配下macos和linux系统，做到一行命令装 coevon，3 秒扫任意仓库直接生成可下钻交互 HTML 并在浏览器打开，同时直接 coevon mcp-config 接入 Claude Code / Codex / Cursor

三件事，每件都有能验的标准：

1. **一行命令装。**
   - macOS、Linux：`curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh`
   - Windows：`irm https://rockpunkgod.github.io/coevon/install.ps1 | iex`
   - 不要 sudo、不要 Rust、不要 Python；下载的每个文件都核对 SHA-256；重复运行不出错；能卸载。
2. **扫任意仓库，出可下钻的网页并打开。**
   - `coevon map .`（也可以直接 `coevon .` 或 `coevon ~/code/repo`）。
   - 浏览器在 1 秒内打开（先显示“正在画”），几百个文件的仓库在 macOS/Linux 上 3 秒左右出完整的图（CI 上实测，写进 README 的数字以实测为准）。
   - 网页能一路下钻：全图 → 段 → 步骤 → 这一步的函数（文件和行号）→ 谁调用它、它调用谁，再往下点。离线、单个文件、不连网。
   - 不往仓库里写任何东西。
   - 特别大的仓库（超过 8,000 个源文件）自动改出目录总览图，并提示对子目录再画；没有 Git 的普通文件夹也能画；不画主目录和根目录。
3. **`coevon mcp-config` 直接接入 Claude Code、Codex、Cursor。**
   - 在终端里运行：找出装了哪几个，列出要改哪里，确认后写进它们的用户级配置；先备份，重复运行不改东西，只动 `coevon` 这一项。
   - 接好以后，在任何仓库里打开这几个 Agent，Coevon 的 MCP 都能用：有地图用地图，没有就在第一次调用时现画（只读工具）。

## 2. 定下来的取舍

| 事 | 定法 | 原因 |
|---|---|---|
| 平台 | macOS arm64、macOS x86_64、Linux x86_64、Linux arm64；Windows x64 照旧 | CBM 0.9.0 这四种都有官方版本 |
| Linux 链接 | 静态 musl，CBM 用官方 `-portable`（静态）包 | 不挑发行版和 glibc 版本；CBM 普通包要 glibc 2.38+ |
| macOS | 两个架构各一个包，最低 macOS 11；coevon 做 ad-hoc 签名；CBM 一个字节都不改 | curl 下载不带隔离标记，不触发门禁；CBM 按字节锁定 |
| 代码读取器 | 各平台都用 CBM 0.9.0，按平台锁定二进制的 SHA-256 | 和 Windows 同一个版本，出图一致；升级 CBM 另做 |
| 安装位置 | `~/.local/bin/coevon`（真文件，不是链接），读取器在 `~/.local/share/coevon/tools/cbm-0.9.0/`；`COEVON_PREFIX` 可改 | 不要 sudo；升级时路径不变，Agent 配置不失效 |
| 用户数据 | macOS：`~/Library/Application Support/Coevon`（设置、保存的地图、记录）和 `~/Library/Caches/Coevon`（缓存）。Linux：`${XDG_STATE_HOME:-~/.local/state}/coevon` 和 `${XDG_CACHE_HOME:-~/.cache}/coevon`。`COEVON_HOME` 设了就全放在它下面 | 不再落到共享的 /tmp 或主目录下的 `arch-map`、`ArchMap` |
| 生成的地图放哪 | macOS：`~/Library/Application Support/Coevon/maps/<项目>-<8位>/`；Linux：`~/Coevon/maps/<项目>-<8位>/`；`COEVON_MAPS` 可改 | Ubuntu 默认的 snap 版 Firefox/Chromium 读不了主目录下的隐藏文件夹；这里就是桌面版“保存的地图”同一个位置，MCP 也从这里找 |
| 命令 | `coevon map [路径]`，以及 `coevon <路径>` 的简写；和子命令同名的文件夹写 `./check` | 一个词，好记 |
| 已有地图 | 仓库里有 `docs/arch-map.json` 就用它，不重画；保存的地图有记录或被人改过就保留，`--refresh` 才重画 | 步骤编号不能悄悄变 |
| 网页语言 | 新命令跟系统语言（`--lang` > `ARCHMAP_LANGUAGE` > `LC_ALL`/`LC_MESSAGES`/`LANG` > Windows 界面语言 > 英文），六种语言；`first-map` 命令和 MCP 的 `first_map` 工具照旧用中文 | 海外用户看英文；给 Agent 的保持现状（有测试） |
| 网页下钻 | 网页里带函数表和调用关系（列存储），函数多时只带每步的函数和各 24 个上下游；`build --html --drill` 也能带 | 和窗口里的下钻同一套规则 |
| MCP 绑定仓库 | `--repo` > `ARCHMAP_TASK_REPO` > `CLAUDE_PROJECT_DIR` > `WORKSPACE_FOLDER_PATHS`（只有一个时）> 当前目录；拒绝主目录、根目录；启动时不画图 | 三家启动方式不同；Codex 启动超时默认 10 秒 |
| 写客户端配置 | Claude Code 用它自己的 `claude mcp add-json`；Codex 用 toml_edit 改 `$CODEX_HOME/config.toml`；Cursor 合并 `~/.cursor/mcp.json`；都先备份 | 不直接改 Claude 的运行状态文件；保留 Codex 配置里的注释 |
| 安装脚本放哪 | GitHub Pages 根目录（短地址），每个发布也附一份 | 短；发布里的副本可固定版本 |
| 发布 | 四个 tar.gz + Windows ZIP 全部齐了才发 | `latest` 永远什么平台都有 |
| 暂缓 | Homebrew、苹果公证、CBM 升到 0.12、Windows 上的读取器校验缓存 | 先把一行安装跑通 |

## 3. 分批

每批由一个实施代理在独立工作树里做，另一个代理独立复核，我验收后合进分支。

| 批 | 内容 | 依赖 |
|---|---|---|
| 1 平台底座 `unix-core` | 两处编译错误；`archmap_infra::paths`；各处用户目录改走它；CBM 按平台锁定和查找、校验值缓存、只把真崩溃算崩溃；Ctrl-C；`mcp__coevon__` 名字；Windows 专用命令在 unix 上隐藏；`coevon open` 在 unix 上走浏览器 | 无 |
| 2 打包发布 `packaging` | `install.sh`、`install.ps1`、unix 打包和核对脚本、CI 的 unix 任务、发布流程四个平台、Pages 放安装脚本、Windows 的 `bin\coevon.exe` | 无（CI 要等 1 才能过） |
| 3 网页下钻 `viewer` | 函数表导出、网页里的函数层和调用关系、网页多语言、`html_page` 和 `build --html --drill` | 无 |
| 4 一键出图 `one-shot` | `coevon map`、简写、先开“正在画”页、大仓库改总览、没有读取器时的退路、计时 | 1、3 |
| 5 MCP 随处可用 `mcp` | 没有地图也能跑的 `coevon mcp`、`mcp-config` 写三家配置 | 1 |
| 6 复核和实测 | 全部改动的对抗式复核；本机 Linux/macOS 编译检查；Windows 全套测试；推分支让 GitHub Actions 在 Linux、macOS 上编译、测试、安装、出图、接 MCP | 1–5 |

## 4. 现成模块

- 没有新的 Rust 包要下载：`toml_edit 0.22.27`、`nix 0.32`、`libc` 已在 Cargo.lock 里。
- CBM（DeusData/codebase-memory-mcp，MIT）0.9.0 的官方 macOS、Linux 包；归档的 SHA-256 来自它的发布记录，二进制的 SHA-256 本机解包算出。
- 安装脚本照 rustup、uv、cargo-dist 的通行做法（MIT/Apache）自己写：探测系统和架构、校验、原子替换、回执文件、`--no-modify-path`。不用 cargo-dist：CBM 是按字节锁定的附带程序，Windows 的打包也是自己的一套。

## 5. 验证

- 本机：Windows 上全套 CI（fmt、clippy、测试、窗口构建）；用下载的 Rust 标准库对四个 unix 目标做编译检查和 clippy（C 代码用替身编译器，只查 Rust）。
- GitHub Actions（用户 2026-12-14 同意推这个分支跑 CI，不合入 main、不发版、不开 PR）：ubuntu、macOS 上编译、测试（装上真的 CBM），打包，用 `install.sh --archive` 装进临时主目录，对小样例仓库和本仓库 `coevon map --no-open`，记下用时，`mcp-config --print`，按打印的命令起 MCP 发 `initialize` 和 `tools/list`，再卸载。
- 发版、合入 main、推送 main 要用户点头。
