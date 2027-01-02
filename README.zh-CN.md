<div align="center">

# 🗺️ Coevon v1.3

[English](README.md) · **简体中文** · [Español](README.es.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

### 让普通人也能驾驭大型软件项目的开源共享模型交互（SMI）Harness

**让小白有掌控感，让工程师有透明度，让 AI 有边界。** 模型随时可换——Coevon 是模型之外的共享地图、边界护栏与证据验收层。它把任意代码库变成看得懂且点得开的地图，帮你划定哪里能改，再用白话告诉你 AI 做了什么。事实来自本机的静态分析，不靠模型猜。可以配合 **Claude Code、Codex、Cursor** 等工具，在 **Windows、macOS、Linux** 上使用。

[![CI](https://github.com/rockpunkgod/coevon/actions/workflows/ci.yml/badge.svg)](https://github.com/rockpunkgod/coevon/actions/workflows/ci.yml)
[![Release](https://img.shields.io/badge/Release-v1.4.1-2EA44F?style=flat-square)](https://github.com/rockpunkgod/coevon/releases/tag/v1.4.1)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6?style=flat-square)](https://github.com/rockpunkgod/coevon/blob/main/README.zh-CN.md#一行安装macoslinuxwindows)
[![Core](https://img.shields.io/badge/Core-Rust%20%2B%20WinUI%203%20%2B%20AppKit%20%2B%20GTK%204-DEA584?style=flat-square&logo=rust)](https://github.com/rockpunkgod/coevon)
[![Protocol](https://img.shields.io/badge/MCP-Cursor%20%7C%20Claude%20Code%20%7C%20Codex-6E40C9?style=flat-square)](https://modelcontextprotocol.io)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue?style=flat-square)](LICENSE)

[Coevon 宣言 (SMI)](docs/MANIFESTO.zh-CN.md) · [Linux 内核实测](#-真实实践证明linux-内核全量地图与上游补丁) · [60 秒快速体验](#-快速体验) · [在线/离线演示](#-演示与界面预览) · [核心亮点](#-核心亮点) · [实测性能](#-实测性能rust-核心--winui-3-原生窗口) · [MCP 接入](#-原生-mcp-接入cursor--claude-code--codex) · [参与贡献](CONTRIBUTING.zh-CN.md)

</div>

---

<a href="https://rockpunkgod.github.io/coevon/video/coevon-v1.3-zh.mp4"><img src="docs/demo/video/coevon-v1.3-zh.webp" alt="观看 Coevon v1.3 宣传片（96 秒，请开声音）" width="100%"/></a>

<p align="center"><a href="https://rockpunkgod.github.io/coevon/video/coevon-v1.3-zh.mp4">▶ 观看 Coevon v1.3 宣传片（96 秒，请开声音）</a></p>

> **60 秒快速体验：** [一行安装（macOS / Linux / Windows）](#一行安装macoslinuxwindows) · [下载 v1.4.1](https://github.com/rockpunkgod/coevon/releases/tag/v1.4.1) · [在线演示：Coevon](https://rockpunkgod.github.io/coevon/) · [在线演示：Linux 全量内核（9.6 万文件）](https://rockpunkgod.github.io/coevon/linux/) · [在线演示：Linux `net/ipv4`](https://rockpunkgod.github.io/coevon/linux-ipv4/)
>
> **Linux 内核实测战绩：** **1 个已进入 Linux 主线 `master`**（[`5a448d46a7cc`](https://github.com/torvalds/linux/commit/5a448d46a7ccedc553b3fc549eca75f12437d0a7)）· **1 个驱动修复已合入 `iio.git`（`fixes-togreg`）**（[`al3010`](https://lore.kernel.org/all/20270101141429.994-1-carsonwhite060@gmail.com/)，*尚未进入 Linus 主线*）· **1 组获 `arm64` 真机 `Tested-by`**（[`iio-rescale`](https://lore.kernel.org/all/20261231031421.614-1-carsonwhite060@gmail.com/)）· 跨 **7 个内核子系统** 持续审阅与推进中 — [查看完整战绩表](#-真实实践证明linux-内核全量地图与上游补丁)。

---

## 看得懂、改得稳、验得明

一行装好（含命令行、三端原生桌面版和代码索引器，自动核验 SHA-256），在任意 Git 仓库里直接试用——不需要配置文件，也不用先登录 AI 账号：

```sh
# macOS / Linux（不用 sudo，装在 ~/.local）
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh
```

```powershell
# Windows（PowerShell）
irm https://rockpunkgod.github.io/coevon/install.ps1 | iex
```

从这两条里任选一条开始——先看全图，或直接查 AI 刚才的改动：

```sh
coevon map .                                       # 画出项目，打开地图
coevon report --allow src/orders --test "npm test" # 说明改了什么、可能影响哪里、有没有越界
```

需要更进一步时：`coevon trace "订单 42 不存在"` 从报错或网址追到对应代码，`coevon entry` 只列出 AI 下一步要读的内容，`coevon blocked` 查看被护栏拦下的编辑及其地图关联。

![coevon report](docs/demo/video/report-zh.png)

| 你需要 | Coevon 怎么做 | 在哪里能用 |
| --- | --- | --- |
| **看得懂** | 地图上的每一步都连着真实代码。`coevon trace` 从报错或网址追到对应的代码行。在桌面版里，还可以按需让你选的小模型把功能讲成业务人话。 | 地图和定位：全平台。白话讲解：桌面版 |
| **改得稳** | 绿灯可改，红灯锁定。Codex 和 Claude Code 直接编辑范围外的文件会被拦下，用其他办法改的也提交不了。可以先在独立副本里试，合入后也能一键撤销。 | 编辑拦截和提交把关：全平台。试运行和撤销：桌面版 |
| **验得明** | 不管用什么工具改的，`coevon report` 都能给出白话验收单，Claude Code 和 Codex 还能在每次收工时自动出单：改了什么、哪些地方用到它、有没有越界、测试过没过、该亲手试什么。 | 全平台 |
| **用得省** | `entry`、`blast`、`slice` 默认每次只回 500 字节，AI 只读需要的几行，不用翻整个文件夹。索引只重读改过的文件，MCP 可选。 | 全平台 |
| **想多深就多深** | 默认界面简洁，点一下就能看到函数调用链、源码、Diff 和每个结论的依据。 | 全平台；源码和 Diff 在桌面版 |
| **上手快** | 一行安装，一条命令接入 AI 工具。重点支持 Web 全栈和 Python：接口、页面组件、请求和消息会互相连起来。 | 全平台 |

**让它自动把关。** 接入一次 AI 工具，之后 Claude Code 和 Codex 每次收工都会带上验收单，范围外的文件也进不了提交。可以放行的编号用 `coevon guide` 查看。

```sh
coevon init --agents --report --test "npm test"
coevon init --agents --allow file:src/orders.py --commits
```

**复核拦截。** 先运行 `coevon blocked`。如果 `src/tax.py` 出现在有关联的列表中，核对后可用 `coevon blocked --allow src/tax.py --reason "统一舍入规则"` 放行。理由可选。**改动**页和 `coevon report` 会显示放行时的关联、来源、可用的本机账户名和理由。清空拦截列表后，放行记录会保留到重新设置范围或解除保护为止。

**目前的边界。** 编辑拦截只管直接编辑。AI 用终端命令改的文件，会在验收单里和提交时被发现，但不能提前拦住。提交检查也可以被人主动跳过。运行时才决定的调用可能不在地图上。改动是否符合你的本意，仍要你自己判断。

**桌面版。** 三个系统各有一套自己的窗口：Windows 用 WinUI，macOS 用 AppKit，Linux 用 GTK 4。引擎是同一个，功能也一样。三个系统都是一行命令装好。Linux 上需要 GTK 4.14 和 libadwaita 1.5（Ubuntu 24.04、Debian 13、Fedora 40 或更新）。

**先用自己和 Linux 验证。** Coevon 的开发就用着[自己的地图](docs/arch-map.json)。96,080 个文件的 Linux 内核，用来检验它能撑起多大、多复杂的项目。

---

## 从功能开始看项目（桌面版）

新项目默认打开**功能地图**。点亮“订单接口”，就能看到结账页面、支付等可能需要一起检查的地方。其余功能保持锁定。点击**试运行**先看范围，确认后才创建副本。验收单会说明有无越界、哪些测试通过、还要手动检查什么。**查看详情**可追到原始代码和差异。

点**项目自检**，可以核对网页请求和接口、桌面请求的字段和能确定的类型，还能发现界面翻译里的语法错误、漏译和占位符差异。展开结果可查看源码位置。在 Coevon 自己的地图里搜索 `prepareTrial` 就能看到试运行的交接过程。

只在运行时出错？点**项目自检 → 定位报错**，粘贴报错中带文件名和行号的部分。Coevon 会在本机查找对应代码，列出哪些功能引用了这些文件。

在**连接 AI 工具**里添加项目指引，或用 `coevon init --agents --preview` 预览。先用 `coevon entry` 找入口，再用 `coevon blast <编号>` 查影响，最后用 `coevon slice 路径:15-35` 读相关行。改完用 `coevon index` 更新索引。[查看用法、编辑范围和精简 MCP 接入](docs/feature-map.md#连接编辑器)。

在全图打开**排障**，从调用栈、接口地址或按钮文案追到读写点，查看 Git 共变提示和运行时采样。按住 Shift 框选链路，点**边界测试**，即可在临时 Git 工作树里生成并运行用例。支持 Python、Node.js、C/C++ 和 Rust，可检查 Linux IIO 换算中的负数、符号翻转、整数溢出和除零。失败节点会显示输入、预期值和实际值，跑完自动清理，无需手写复现脚本。[查看排障示例](docs/signals.md)。

三个窗口怎样保证功能一致、各系统有哪些不同，见[各系统的桌面版](docs/coevon-native-desktop.md)。

## 🐧 真实实践证明：Linux 内核全量地图与上游补丁

Coevon 的目标不是替代内核 fuzzer（Syzkaller）或规则扫描器（Smatch、Coccinelle），而是验证零模型 C 语言成图（含 `#ifdef` 条件编译体还原与 C 回调/路由分发追踪）、边界实跑与划范围修复闭环能否扛住真实超大型系统——我们直接拿 **Linux 内核** 做实测（全部离线单文件 HTML，免安装直接打开下钻）：

| 在线交互地图（免安装直开） | 覆盖范围与结构 | 预览 |
| --- | --- | --- |
| **[打开 Linux 完整交互地图](https://rockpunkgod.github.io/coevon/linux/)** | **96,080 个文件 · 6,284 个目录 · 内嵌 18 张子系统地图**，按 Kbuild 构建规则连线，点击区块逐层下钻 | [<img src="docs/demo/linux/linux.png" alt="Linux 源码全景图" width="320"/>](https://rockpunkgod.github.io/coevon/linux/) |
| **[打开 Linux `net/ipv4` 交互地图](https://rockpunkgod.github.io/coevon/linux-ipv4/)** | **12 段 · 80 步**，从 `tcp_v4_rcv` 出发还原 `tcp_ipv4.c` / `tcp_input.c` 主路执行线与上下游影响面 | [<img src="docs/demo/linux/ipv4-full.png" alt="Linux net/ipv4 架构全图" width="320"/>](https://rockpunkgod.github.io/coevon/linux-ipv4/) |
| **[打开 Linux `iio-rescale` 模块图](https://rockpunkgod.github.io/coevon/linux-iio/)** | 对应下方 Linux 上游补丁涉及的 `drivers/iio/afe/iio-rescale.c` 模块调用链路 | [<img src="docs/demo/linux/iio.png" alt="Linux IIO Rescale 模块图" width="320"/>](https://rockpunkgod.github.io/coevon/linux-iio/) |

### Linux 上游补丁战绩（全量可核验）

*严格区分状态层级：**已进主线**（`torvalds/linux.git` `master`）、**已合入子系统树**（尚未进入 Linus 主线或正式发布内核）、**维护者已审/真机实测**（尚未合入）与**已提交待审**。均由 Coevon 追踪定位并协同 Codex 与本地 KUnit/QEMU 验证。*

| 状态 | 子系统与补丁 | 核实进展与公开链接 |
| --- | --- | --- |
| **✅ 已进主线（`master`）** | `net` / `docs` — `ethtool` C33 PSE 子状态列表修正 | 获 **`Reviewed-by: Köry Maincent`**，由 Jakub Kicinski 合入 `netdev/net.git` 并随 `v7.5-rc1` 网络拉取进入 **`torvalds/linux.git` `master`**，commit 明确记录 Coevon — [提交 `5a448d46a7cc`](https://github.com/torvalds/linux/commit/5a448d46a7ccedc553b3fc549eca75f12437d0a7) |
| **✅ 已合入子系统树（`iio.git` `fixes-togreg`）** | `iio`（`light`）— `al3010` 最低量程可写 scale 修正（`0.0186`） | 获 **`Reviewed-by: David Heidelberg`**，已由 Jonathan Cameron **合入 `iio.git` `fixes-togreg` 分支**（*尚未进入 Linus 主线或正式发布内核*）— [`lore.kernel.org`](https://lore.kernel.org/all/20270101141429.994-1-carsonwhite060@gmail.com/) |
| **🧪 真机 `Tested-by`（准备 v2）** | `iio`（`afe`）— `iio-rescale` `S32_MIN` 定点缩放处理（`[PATCH 0/2]`） | 获 **`Tested-by: Yu-Ti Kuo`**（`x86_64` UML `iio/testing` + **`arm64` 真机 Orange Pi 5 Plus / RK3588**，59/59 KUnit 通过），Jonathan 已审，准备 v2 — [`lore.kernel.org`](https://lore.kernel.org/all/20261231031421.614-1-carsonwhite060@gmail.com/) |
| **👀 维护者已细审（准备 v2）** | `iio`（`imu`）— `fxos8700` 保留采样率、待机校验与 mutex 串行化（`[PATCH 0/4]`） | Jonathan Cameron 已逐篇细审 `1/4`–`3/4`（仅宏命名、`devm_mutex_init` 与错误路径小修），准备 v2 — [`lore.kernel.org`](https://lore.kernel.org/all/20270101141356.66-1-carsonwhite060@gmail.com/) |
| **👀 维护者已细审（准备 v2）** | `iio`（`gyro`）— `fxas21002c` 12.5 Hz 分数采样率读写往返（`[PATCH]`） | Jonathan Cameron 已审（仅 1 行 `unsigned int` 循环变量小修），准备 v2 — [`lore.kernel.org`](https://lore.kernel.org/all/20270101141439.1713-1-carsonwhite060@gmail.com/) |
| **👀 维护者认同手册解读** | `iio`（`temperature`）— `max31856` 冷端偏移二次叠加修复（`[PATCH]`） | Jonathan Cameron 核对数据手册后认同判断，已抄送驱动贡献者 Andrea 复核 — [`lore.kernel.org`](https://lore.kernel.org/all/20270101121413.826-1-carsonwhite060@gmail.com/) |
| **🔧 真机联调中（`RFC`）** | `iio`（`adc`）— `twl6030-gpadc` Galaxy Tab 2 ALS 电压通道（`[RFC PATCH 0/3]`） | 与硬件维护者 Andreas Kemnade 在 TWL6032 真机实测迭代（shunt probe 与 `in_voltage4_input` 已通，正排查 `in_current0_raw` 回读）— [`lore.kernel.org`](https://lore.kernel.org/all/20261231031457.56-1-carsonwhite060@gmail.com/) |
| **💬 已达成拆包共识（`v4`）** | `iio`（`afe`）— `iio-rescale` 负定点缩放偏移符号 Bug（`[PATCH v4 1/2 & 2/2]`） | QEMU `x86_64` / `i386` 62/62 KUnit 通过；已与 Jonathan Cameron、Andy Shevchenko 就拆包方案达成一致 — [`lore.kernel.org`](https://lore.kernel.org/all/20261213041557.180-1-carsonwhite060@gmail.com/) · [英文复盘](https://dev.to/carson_white_52bb94614a48/how-a-zero-llm-c-architecture-map-helped-trace-a-linux-kernel-bug-iio-rescale-coevon-v11-5cg) |
| **📤 其余子系统已提交待审** | `hwmon`（`ina3221`）、`rtc`（6 篇 `v2`）、`power: supply`（`0/2`）、`backlight`（`pwm_bl`）、`leds: rgb`（`0/2`） | [`ina3221`](https://lore.kernel.org/all/20261231063016.831-1-carsonwhite060@gmail.com/)（Sashiko 0 问题）· [`rtc` day-of-year `v2 0/4`](https://lore.kernel.org/all/20261219143909.1935-1-carsonwhite060@gmail.com/) + [`moxart`](https://lore.kernel.org/all/20261219143902.1921-1-carsonwhite060@gmail.com/) + [`optee`](https://lore.kernel.org/all/20261219143851.1907-1-carsonwhite060@gmail.com/)（Sashiko 0 问题）· [`power: supply 0/2`](https://lore.kernel.org/all/20261231062950.815-1-carsonwhite060@gmail.com/)（`axp20x_battery` + `core`）· [`pwm_bl`](https://lore.kernel.org/all/20270101080456.2304-1-carsonwhite060@gmail.com/) · [`leds: rgb 0/2`](https://lore.kernel.org/all/20261231063032.847-1-carsonwhite060@gmail.com/)（按 Sashiko 意见准备 v2） |

---

## 💡 为什么需要 Coevon？

不管你是 **Vibe Coding 写到一定规模、从玩具项目迈向真实大项目后理不清架构**，还是**专业程序员接手陌生代码库、日常写代码或审 PR 怕漏掉影响面**，都会撞上同一批工程痛点：

| 日常开发痛点 | 使用 Coevon v1.3 |
| --- | --- |
| 架构图画完就过时，文档和代码各说各话 | **Schema 2 代码锚点**：每个步骤/接口绑定真实符号与调用图，代码一变自动标出漂移 |
| 改一个函数或审大段 PR 怕漏掉波及范围，全靠人工 grep | **无限下钻 + 实时影响追踪（`impact`）**：从业务阶段双击钻到函数与源码，一键高亮上下游步骤、外设、数据库、接口与负责角色 |
| Agent 经常“顺手”改了范围外的文件，甚至自说自话宣布通过 | **带范围改动单 + 越界标红 + 可选严格验收**：未提交改动几秒亮回图上并区分「范围内 / 范围外」；严格模式支持独立 Worktree 与独立只读验收 |
| 多 Agent 改同一个工作区互相覆盖，限额中断后前功尽弃 | **单任务独立 Git Worktree + 断点续做/跨模型接力**：随时停下保留成果，支持换模型接续 |
| 担心 Agent 静默 commit / stash / rebase 搞坏主分支 | **零静默 Git 操作**：绝不偷偷提交或合入，全部 Diff、证据、测试核验后由人显式快进合入 |

> **Coevon 甚至用自己来开发自己**：本仓库内置 [`docs/arch-map.json`](docs/arch-map.json)，Coevon 自身的新功能、前端重构与回归验证，正是通过 Coevon 派发多 Agent 在隔离工作树中完成、验收并合入的。

### 🧭 产品哲学：共享认知式交互（Shared Model Interaction, SMI）

传统 GUI 的伟大之处在于让你**直接点选文件，而不是描述它**；而 AI Chat 把我们重新拉回了用大段自然语言反复描述项目、架构、范围与验收标准的时代。

**Coevon（科沃恩，源自 *Co-evolution*）** 是**共享模型交互（SMI）除了模型之外的整套 Harness**：`CLI (Command) → GUI (Object) → Chat (Prompt) → Agent (Goal) → SMI (Intent + Shared Model)`。编排器帮 AI 写得更快，代码图工具帮 AI 读得更省，Coevon 则把共享地图、可执行的文件边界和真实 diff/测试证据焊成一条由人掌控的闭环。围绕七条核心原则——**指向而非描述 · 意图而非指令 · 状态而非聊天记录 · 预览而非想象 · 决策而非微操 · 证据而非承诺 · 演进而非重置**——Coevon v1.3 先在软件工程场景中严格证明范式（第一阶段：*Coevon for Engineering*），再向更多复杂系统演进。
完整阅读八步协作闭环、七大引擎与三空间界面北极星（*World · Decisions · Evolution*）：**[Coevon 宣言与 SMI 范式](docs/MANIFESTO.zh-CN.md)**。

---

## 🚀 v1.3 核心亮点

- **🖥️ macOS 和 Linux 有了桌面版**：按系统各写了一套窗口，macOS 用 Swift 和 AppKit，Linux 用 GTK 4，功能和 Windows 一样。让 AI 在独立副本里干活、试运行、一键撤销、边界测试都能用。每次运行前，Coevon 会先核对这台电脑上的沙箱，核对不过就不启动。
- **🔎 `coevon trace`**（全平台）：贴上报错、网址或堆栈，地图直接打开到背后的代码，并附一段可以交给任意 AI 的简短说明。查找也更准了，桌面版和 MCP 同样受益：带 `/api/v1` 这类前缀的网址、运行时才填入名字和数字的消息、写在常量里的消息，现在都能找到。
- **✅ `coevon report`**（全平台）：任何改动都有白话验收单，不管是谁改的。用 `--allow` 划定范围，用 `--test` 运行你自己的测试，用 `--strict` 让脚本或 CI 在发现问题时报错。它还会列出被拦下的编辑，以及哪些文件与允许范围有关联。在桌面版的“改动”页，点一下就能把这样的文件加入范围。
- **📦 macOS、Linux、Windows 一行安装**：`curl … | sh` 或 `irm … | iex` 下载发行包，核对 SHA-256 后装到当前用户目录，不用 sudo、Rust 或 Python。macOS（Apple 芯片、Intel）、Linux（x86_64、arm64）和 Windows x64 都会装好桌面版、命令行和自带的代码索引器。
- **🗺️ `coevon map .`**：一条命令把任意文件夹画成地图并在浏览器打开，可下钻到函数和调用，页面支持六种语言。不往仓库里写任何文件。
- **🔌 `coevon mcp-config` 接入 Claude Code、Codex、Cursor**：先列出改动，确认并备份后再写入配置。仓库还没有地图时，`coevon mcp` 也能直接用。
- **🧭 功能地图（桌面版）**：从功能而不是文件开始。只解锁允许改的部分，核对范围后在独立副本里试改。
- **🩺 项目自检与排障**：找出对不上的请求、接口、字段和翻译。从调用栈、接口地址或按钮文案追到代码，并在图上标出 Git 共变提示。
- **🧪 自动生成边界测试（桌面版）**：框选一段链路，在临时工作树里测试 Python、Node.js、C/C++ 和 Rust 函数的边界值，失败的输入、预期值和实际值直接标在图上。

### 其他亮点

- **🪶 默认轻量核心 + 适配任何 Agent**：打开项目 → 几秒出图 → 下钻到函数 → 一键「**复制给 Agent**」，自动附带精确【范围】（只读/只改哪些文件与函数），交给任意 Agent（Claude Code、Codex、Cursor）。无论谁改了代码，未提交改动几秒内直接亮在全图与单个函数上，全新「**改动**」页自动区分**单子范围内 / 范围外**。需要高确定性时，在「更多 › 扩展」一键开启**严格流程**（独立工作树、冻结终审、逐条只读验收）。
- **🌐 多仓库系统图、跨仓库影响与模块库**：将多个仓库（本机目录或 Git 地址，可存为团队共享工作区文件）合入同一张**系统图**；从代码自动推断 **6 类跨仓库连接**（HTTP 路由与调用方、消息主题/队列、IPC 通道、`.proto`/共享头文件、包依赖、CAN/串口帧编号），支持**跨仓库影响追踪**与离线「**模块库**」搜索及并排对比。
- **🧩 多仓库模块组装与改造**：从多个已有仓库挑选现成模块放入**组装托盘**，逐项标记「原样用 / 改造（增删什么）/ 只参考」，生成只列必需代码范围的**组装单**，大幅减少 Agent 瞎读与人工审阅成本，并记录每个模块的来源提交。
- **🌍 界面多语言架构落地**：基于 Mozilla Fluent（Rust `fluent-bundle` + C# `Linguini` 共用同一份 `.ftl` 文字表，支持 CLDR 单复数），可在「更多 › 语言」里实时切换**中文、英文、法文、西班牙文、俄文和阿拉伯文**，不用重启。

- **⚡ 零模型几秒出首张好地图（`coevon first-map`）**：打开任意陌生代码库，**不调模型、不联网、零费用**，Rust 引擎基于真实代码索引、目录与调用图聚类以及配置导入，**2.8–8.2 秒**自动起草完整可下钻、通过 `coevon check` 的架构草图。
- **🔬 无限逐层下钻（全图 → 段 / 步骤 / 接口 → 函数 → 源码）**：双击全图上的任意段、步骤或接口直接进入函数调用层，并在函数之间无限追踪调用者与被调用者；顶部路径条随时返回（`Esc` / `Alt+←` 不丢选区和视野）。高频工具函数与测试自动折叠防图炸开；呼吸光环与绿框实时精确落到**正在被修改的单个函数**（不论来自 Coevon 任务还是外部 Agent）。
- **✍️ 「让 Agent 改好」逐条审阅地图更新**：点击草图上的「让 Agent 改好」，让任意 Agent 在副本 `arch-map.update.json` 中补全中文业务名与说明，回到窗口逐条接受或拒绝，每条自动过 `coevon check` 校验。
- **🧭 更顺手的人机协作体验**：逐条验收裁决、计划与实际改动步骤对照、「待你决定」统一收件箱、一键撤销合入、用量与限额监控，以及全界面去除机器哈希/内部编号的自然人话表达。

### 零模型首图实测基准（7 个真实代码库，不调模型）

| 仓库 | 语言 | 源文件 | 起草耗时 | 段 / 步 | 可下钻覆盖率 | `coevon check` |
| --- | --- | ---: | ---: | ---: | ---: | :---: |
| **rustls** | Rust 库 | 110 | **2.8 秒** | 10 / 86 | 82% | ✅ |
| **pip** | Python CLI | 405 | **5.0 秒** | 12 / 106 | 78% | ✅ |
| **tokio** | Rust 库 | 573 | **5.1 秒** | 10 / 90 | 58% | ✅ |
| **libjpeg-turbo** | C 库 | 231 | **5.5 秒** | 12 / 94 | 57% | ✅ |
| **networkx** | Python 库 | 580 | **6.8 秒** | 12 / 106 | 44% | ✅ |
| **mitmproxy** | Python 应用 | 255 | **8.2 秒** | 8 / 72 | 55% | ✅ |
| **Coevon 自身** | Rust / C# / Python | 267 | **4.8 秒** | 8 / 72 | 86% | ✅ |

> 下钻后台建索引：本仓库仅需 **2.0 秒**，**2,611 个文件**的大型 Rust 工作区仅需 **7.9 秒**；建好后进入任意一层即时渲染。

---

## ✨ 核心亮点

### 1. 🗺️ 锚定真实代码的架构导航，而不是画完就过时的图表
- **面向业务的语义布局**：主流程从左到右排成列，旁路/看护/定时/存储自然沉降，执行线（线程、中断、RTOS 任务、后台服务、插件宿主）与接口模块（外设、DMA、NVIC、数据库、外部 API、MCP 工具）一目了然。
- **真实代码事实驱动**：底层对接固定版本 **CBM 0.9.0** 代码图谱与 **clangd**（支持真实 `compile_commands.json` 与 ARM GCC 交叉编译驱动），对每个锚点精确判定 `verified` / `relocated` / `changed` / `ambiguous` / `missing`。
- **一键从项目配置自动导入**：支持 **STM32CubeMX `.ioc`**（外设/引脚/DMA/NVIC/FreeRTOS）、**VS Code `package.json`**、**浏览器/Obsidian/Figma `manifest.json`**、**Claude Code 插件**（skills/hooks/MCP）、**设备树 `.dts/.overlay`**、**`pyproject.toml`** 与 **Docker Compose**。
- **未归图函数治理**：Git 改了新函数却没进架构图？工作台直接列出未归图函数，支持一键归入对应步骤或显式标记为流程外，杜绝“架构腐化”。

### 2. 🎯 业务需求 → 终审冻结 → 多 Agent 协同闭环
- **说人话就能提需求**：在全图点击 **「+ 提业务需求」**（可先选定相关步骤，也可从空地图开始），用业务语言描述目标。右栏生成带**业务目标、使用流程、验收条件**的方案，技术分解默认折叠；支持多轮反馈迭代（旧版本自动折叠并禁用确认，保留版本差异）。
- **统一待办篮与派工终审单**：手工勾选的步骤与业务方案共用同一张**派工终审单**——确认前完整展示角色阵容、文件归属、模型与推理强度、依赖关系、数据发送边界及实时 Git/引擎/Guard 预检。**点确认即冻结**（任务 ID、地图版本、提示词、模型、范围全部锁定，执行期不静默漂移）。
- **多 Agent 自由编排，角色与模型解耦**：
  - 默认支持 **Codex**（工程/后端/固件/测试）、**Claude Code**（总设计/前端/架构地图/独立只读验收）、**Gemini 4 Neon**（通过 Antigravity CLI 按需调研、复核或接力）。
  - 角色模板按项目自由配置——不管是前后端分离、嵌入式固件还是内容/视频管线，人永远掌握指派权。
- **断点续做 & 跨模型接力**：中途手动停止或碰到模型限额？工作树和阶段检查点完整保留；可原配置从中断阶段续做，也可以把中断阶段**一键交给另一模型接力**，无缝衔接原方案与已有交付单。

### 3. 🛡️ 硬核工程护栏（不靠“提示词许愿”）
- **独立 Git Worktree 隔离**：每个任务从干净的 Git HEAD 开出独立工作树；单工作树同时只允许一名写入者，无冲突的独立任务支持多工作树并行，确认前自动做精确冲突检查。
- **文件越界实时拦截**：宿主对比每阶段真实 Git 改动（含增删改、重命名、未跟踪文件）与角色归属规则；任何越界改动直接标红拦截，交由验收裁决。
- **独立只读验收 & 真实证据绑定**：
  - 实施角色绝不能自动验收自己的交付；只读验收进程只能查询、不能写入，且核验工作区未被篡改。
  - 支持导入 **JUnit XML** 测试报告（绑定 `classname::name`）以及 **CAN / 串口 / 日志抓包** 作为接口证据；红灯、缺失或过期证据无法被口头“放行”。
- **Claude Proxy Guard & 环境强隔离**：在 Windows 上，启动 Claude Code 前强制校验本机代理监听与防火墙规则；三个系统都会自动清除外部 `ANTHROPIC_*` / `CLAUDE_CODE_USE_*` 环境变量且不读取被其他工具改写的配置，别名映射为官方精确型号并在收发两端双重核验。
- **Gemini CLI 零配置发现与哈希校验**（目前只支持 Windows）：自动定位本机 `agy.exe`（支持跨盘目录链接），调用时自动关闭其后台自更新并避免读列表阻塞；审阅前核对可执行文件 SHA-256，版本变动必须重新验证权限。
- **显式提交与快进合入**：绝不静默 `commit` / `stash` / `reset` / `rebase`。在宽屏任务中心审阅逐阶段 Diff（也支持一键 **用 VS Code 打开该任务 Worktree**），核对通过后由你填写提交说明并显式确认快进合入；外置地图单独确认并自动留存备份。

### 4. 🖥️ 三套原生窗口 × 一个 Rust 内核
桌面版由**窗口**、**Rust 宿主**和 **Rust CLI** 三个进程组成。窗口按系统各写一套：Windows 用 **WinUI 3 + Win2D**，macOS 用 **Swift 和 AppKit**，Linux 用 **GTK 4 和 libadwaita**。宿主和 CLI 三端共用。
- **功能一样，由测试把关**：macOS 或 Linux 的窗口少了 Windows 有的请求或文案，[对照测试](desktop/core/tests/parity.rs)就会失败。[各系统的不同之处](docs/coevon-native-desktop.md#what-differs)。
- **真·原生桌面体验**：Windows 11 的 Mica / Acrylic 材质，macOS 的菜单栏和表单弹窗，Linux 的标题栏和系统门户；深浅色自适应、三层按钮主次、**L0 摘要 / L1 折叠标签 / L2 详情**渐进披露、对话阅读区高达 **73%**、完整遵守系统「减少动效」与高 DPI 缩放。
- **零规则重复，单页异常不崩窗**：所有派工、任务状态机、SQLite 活动台账、凭据脱敏过滤全部收敛在 Rust 宿主（`coevon-host`）中；窗口只负责渲染与交互，单页错误会被安全捕获而不关闭窗口。
- **开箱即用，零环境负担**：Windows 独立发行包自带所需运行时，**用户无需预装 Python 或 .NET SDK**，附带 `coevon-install.exe` 支持独立目录试用、SHA-256 逐文件核验与一键 `rollback` 回退。

### 5. 🔌 原生 MCP 接入 & 离线可分享
- **一行命令接入主流 AI 客户端**：通过 `coevon mcp-config` 把项目架构图与影响追踪以标准 **MCP stdio** 协议暴露给 **Cursor、Claude Code、Codex**。Agent 可直接调用 `where`、`impact`、`owners`、`criteria` 查询架构语义，用 `claim` / `progress` / `question` / `proposal` 回报进度与地图提案（支持 `--read-only` 只读验收模式）。
- **一键导出离线网页**：`coevon build --html` 生成零依赖单文件 HTML 架构图，发给团队任何人用浏览器即可交互浏览与追踪影响。

---

## 🔄 从一句话需求到安全合入

```mermaid
flowchart LR
    A["🗺️ 全图选点 / 提业务需求"] --> B["📋 方案评审与多轮反馈"]
    B --> C["🔒 派工终审单\n冻结范围 · 角色 · 模型 · 预检"]
    C --> D["🌿 独立 Git Worktree\nCodex / Claude / Gemini 按分工实施"]
    D --> E["🔍 宿主核验 + 独立只读验收\nGit Diff · 越界检查 · JUnit/CAN 证据 · 锚点"]
    E -->|退回附改动单| D
    E -->|通过签发回执| F["✅ 人工审阅 & 显式快进合入"]
```

---

## 📸 演示与界面预览

- **免安装在线交互式演示（全平台）**：直接在浏览器打开 [rockpunkgod.github.io/coevon](https://rockpunkgod.github.io/coevon/)（macOS / Linux / Windows 免安装，已内置 Coevon 自身 14 段 62 步完整架构图，可直接展开阶段、查看步骤与追踪上下游影响范围）。
- **v1.3 宣传片**：见本页顶部。之前的 [Windows 桌面版演示](https://github.com/user-attachments/assets/5ba4b513-c6b1-456d-9cae-bb37ee72d171)仍可观看。

| 全图与实时运行状态 | 业务方案评审与对话 |
| :---: | :---: |
| ![全图运行状态](docs/assets/run-map-wide.png) | ![业务方案](docs/assets/plan.png) |
| **派工终审单（角色 · 范围 · 预检）** | **宽屏任务中心（深色模式）** |
| ![派工终审](docs/assets/review-checked.png) | ![任务中心-深色](docs/assets/accepted.png) |
| **越界拦截与证据核验** | **未归图函数归类 & 显式合入** |
| ![越界拦截](docs/assets/violation.png) | ![显式合入](docs/assets/merge-ready.png) |

---

## ⚡ 实测性能：Rust 核心 + WinUI 3 原生窗口

所有数据均来自 Windows 11 x64 同机实测（不虚报、不画饼，明确区分测量范围）：

### CLI 查询延迟（Rust Release vs 原 Python 实现）

| 测试数据集 | 命令 | 原 Python（中位数） | **Coevon v1.0 Rust（中位数）** | 提升 |
| --- | --- | ---: | ---: | ---: |
| 本仓库地图（19 节点 / 6 段） | `where` | 2,356.7 ms | **29.4 ms** | **~80×** |
| 本仓库地图（19 节点 / 6 段） | `impact` | 2,271.5 ms | **23.8 ms** | **~95×** |
| 合成大图（100 节点） | `impact` | 270.1 ms | **38.1 ms** | **~7.1×** |
| 合成超大图（1,000 节点 / 50 段） | `where` | 963.9 ms | **117.9 ms** | **~8.2×** |
| 合成超大图（1,000 节点 / 50 段） | `impact` | 609.5 ms | **48.6 ms** | **~12.5×** |

### 桌面画布帧时间与资源占用（真实窗口交替实测）

| 场景（节点数 / 显示器） | p95（新版 / 原版） | p99（新版 / 原版） | >25 ms 停顿次数（新版 / 原版） |
| --- | ---: | ---: | ---: |
| 19 节点（240 Hz 屏） | **8.33 ms** / 8.34 ms | **12.5 ms** / 16.7 ms | **0** / 0–2 |
| 100 节点（75 Hz 屏） | **8.35 ms** / 8.35 ms | **8.4 ms** / 12.5 ms | **0–2** / 0 |
| 1,000 节点（240 Hz 屏） | **8.33 ms** / 12.50 ms | **8.3 ms** / 20.8 ms | **0–2** / 14 |
| 1,000 节点（75 Hz 屏） | **8.34 ms** / 8.40 ms | **8.4 ms** / 16.7 ms | **0–1** / 14–16 |

- **千级节点同样丝滑**：支持 **15%–250%** 全幅缩放（118 个缩放级别逐像素核对且具备绘制异常自恢复），1,000 节点合成大图 p95/p99 稳定在 **8.3–8.4 ms**，停顿次数较原版下降一个量级。
- **后台 Git 零抢焦点**：应用外置地图时内部 Git 子进程全面采用 `CREATE_NO_WINDOW`，完成耗时从 **35.26 s 降至 2.40–2.49 s（~14× 提速）**，全程不再弹控制台抢夺窗口焦点。
- **极致空闲省电**：无干扰静止时，全图窗口自身线程 10 秒占用 **0 Mcycles、0 重绘**；Rust 宿主每 0.65 s 增量检查地图文件，仅占单核约 **0.04%**；运行态节点光环也已优化至单核 ~4%，切走页面或开启减少动效即刻停绘；关闭窗口 ~155 ms 退出并完整清理宿主进程。

---

## 🧩 适用哪些项目？

- **Web / 后端 / 微服务**：梳理 API 路由、消息队列、数据库表、外部服务与前后端分工。
- **桌面应用 / IDE & 浏览器插件**：自动识别 VS Code `package.json`、浏览器/Figma/Obsidian `manifest.json`、Claude Code 插件与 MCP 工具扩展点。
- **嵌入式固件（裸机 / RTOS / 嵌入式 Linux）**：导入 CubeMX `.ioc` 与设备树 `.dts/.overlay`，追踪引脚 → 外设 → DMA/中断 → 控制任务 → 总线输出（CAN/UART/SPI），并支持关联 `clangd` 真实交叉编译数据库与 CAN/串口抓包证据。

---

## 🏗️ 技术架构

```text
Coevon v1.3
├── coevon-desktop       # 窗口，每个系统一套
│   ├── win/             # Windows：WinUI 3 + Win2D，C#
│   ├── desktop/mac/     # macOS：AppKit，Swift
│   └── desktop/gnome/   # Linux：GTK 4 + libadwaita，Rust（配合 desktop/core/）
├── coevon-host          # Rust 宿主（JSONL stdio 通信、待办、终审、任务状态机、脱敏、持久化）
├── coevon               # Rust CLI + MCP stdio 服务器（地图解析、where/impact、锚点、facts）
└── crates/
    ├── archmap-core      # Schema 2 语义图、稳定 ID、锚点漂移、TeamRun 规则与文件归属
    ├── archmap-infra     # FactProvider (CBM 0.9.0 / clangd)、Git、SQLite 事件库、Agent 适配器
    ├── archmap-runtime   # RunCoordinator 任务编排、隔离工作树、验收回执与显式合入
    ├── archmap-cli       # 兼容原命令/JSON 错误/退出码 + MCP stdio
    ├── archmap-host      # 桌面宿主状态机与协议层
    └── archmap-install   # 独立目录安装器、SHA-256 核验与一键版本回滚
```

---

## 🚀 快速体验

### 一行安装（macOS、Linux、Windows）

每个安装包都包含桌面版、命令行和代码索引器。Mac 上从 `~/Applications` 打开 Coevon，Linux 和 Windows 上从应用菜单打开。

macOS 和 Linux（不用 sudo，装在 `~/.local`）：

```sh
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh
```

Windows，在 PowerShell 里：

```powershell
irm https://rockpunkgod.github.io/coevon/install.ps1 | iex
```

装好后，在任意仓库里：

```sh
coevon map .        # 画出这个仓库，在浏览器里打开可下钻的地图
coevon .            # 同上，简写
coevon trace "报错或网址"      # 在地图上打开问题背后的代码
coevon report       # 改完之后：改了什么、影响哪里、有没有越界
coevon mcp-config   # 接入 Claude Code、Codex、Cursor
```

安装脚本替换现有安装前会核对发布的 SHA-256 校验值。升级就是再运行一次同一行命令。卸载：

```sh
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh -s -- --uninstall
```

```powershell
& ([scriptblock]::Create((irm https://rockpunkgod.github.io/coevon/install.ps1))) -Uninstall
```

离线安装、文件放在哪、有哪些选项，见 [UNIX.md](packaging/unix/UNIX.md)（macOS、Linux）和 [OFFLINE.md](packaging/windows/OFFLINE.md)（Windows）。

也可以按你的环境选别的路径：

### 方式一：Windows 桌面版（零环境依赖，推荐）

[`Coevon-1.4.1-windows-x86_64.zip`](https://github.com/rockpunkgod/coevon/releases/download/v1.4.1/Coevon-1.4.1-windows-x86_64.zip) · [SHA-256](https://github.com/rockpunkgod/coevon/releases/download/v1.4.1/Coevon-1.4.1-windows-x86_64.zip.sha256) · [OFFLINE.md](packaging/windows/OFFLINE.md)

```powershell
# 1. 安装到独立目录（省略 --root 则使用默认独立目录）
.\coevon-install.exe --root D:\Program\Coevon install

# 2. 逐文件核验安装完整性
& 'D:\Program\Coevon\Coevon.exe' verify

# 3. 将路径换成项目目录，生成地图并打开桌面工作台
$project = 'D:/Projects/my-app'
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project first-map --out my-app.json
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project --map my-app.json open
```

> 想先拿 **Coevon 自身仓库** 体验？克隆本仓库后直接运行：
> ```powershell
> & 'D:\Program\Coevon\Coevon.exe' launch --cli -- --map .\docs\arch-map.json open
> ```
> 升级后想随时切回上一版？一行命令安全回退：
> ```powershell
> & 'D:\Program\Coevon\Coevon.exe' rollback
> ```

### 方式二　在 Windows x64 上编译 Rust CLI

发行包自带固定版本的 CBM 0.9.0 索引器。使用自行编译的 CLI 生成函数地图时，用 `COEVON_CBM` 指向解压后的索引器。请将示例中的路径改为实际的解压目录和项目目录。分析 Git 仓库需要安装 Git，分析普通源码目录可以离线运行。

```powershell
git clone https://github.com/rockpunkgod/coevon.git
cd coevon
cargo build --release --locked -p archmap-cli
$env:COEVON_CBM = 'D:/Downloads/Coevon/payload/tools/cbm-0.9.0/codebase-memory-mcp.exe'
$project = 'D:/Projects/my-app'
./target/release/coevon.exe --repo $project first-map --out my-app.json
./target/release/coevon.exe --repo $project --map my-app.json build --html
```

要在 macOS 或 Linux 上编译 CLI、宿主和窗口，见[从源码编译](docs/coevon-native-desktop.md#build-from-source)。

用任意浏览器打开生成的 `my-app.html` 即可交互体验——也可以直接打开在线部署的交互式演示站 [rockpunkgod.github.io/coevon](https://rockpunkgod.github.io/coevon/)。

#### 按子系统阅读 Linux

在独立输出目录中运行。以下命令假设 `coevon.exe` 已在 PATH 中。

```powershell
coevon --repo D:/src/linux first-map --out linux.json
coevon --repo D:/src/linux first-map --root net/ipv4 --out ipv4.json
coevon --map linux.json build --html --submap ipv4.json
```

打开 `linux.html` 即可从源码总览进入 IPv4 地图。路由转交会列出可能目标。地图的 `draft.coverage` 按源文件去重，分别列出直接定位、沿调用可达、未识别到函数和仍未到达的文件。

### 方式三：常用 CLI 速查

| 命令 | 作用 |
| --- | --- |
| `coevon first-map --root src --out docs/arch-map.json` | 零模型、几秒起草可通过 `check` 的完整架构图 |
| `coevon build --html` | 校验地图并导出零依赖的单文件交互式 HTML |
| `coevon where A1 usart3` | 查看指定步骤或接口模块的职责、代码位置、状态、时序与上下游 |
| `coevon impact A1 [--up]` | 追踪改这里会波及哪些步骤与接口（`--up` 查看上游依赖） |
| `coevon touched [--since BASE]` | 对比 Git 改动，列出受影响步骤及新增的未归图函数 |
| `coevon anchors status` | 通过 CBM 0.9.0 / clangd 核对全部 Schema 2 代码锚点状态 |
| `coevon mcp-config --agent Codex --read-only` | 一键打印 Cursor / Claude Code / Codex 可直接粘贴的 MCP 配置 |
| `coevon worktask board` | 查看当前项目的全部任务台账、阶段与验收状态 |
| `coevon import-junit --file results.xml` | 导入 JUnit 测试报告并绑定至对应步骤 |
| `coevon attach-evidence --module can1 --format CAN --file capture.log` | 为接口模块挂接硬件/协议实测证据 |

---

## 🔌 原生 MCP 接入（Cursor / Claude Code / Codex）

```json
{
  "mcpServers": {
    "coevon": {
      "command": "D:/Program/Coevon/Coevon.exe",
      "args": ["launch", "--cli", "--",
        "--map", "D:/Projects/my-app/docs/arch-map.json",
        "--repo", "D:/Projects/my-app",
        "mcp",
        "--agent", "Codex",
        "--read-only"
      ]
    }
  }
}
```

- **只读模式（`--read-only`）**：暴露 `where`、`impact`、`owners`、`criteria` 四个查询工具，适合独立评审与代码探索。
- **协作模式**：额外支持 `claim`、`progress`、`question`、`proposal`，所有事件带工作区与角色签名写入本地 SQLite 台账，并在桌面全图实时叠加显示。

---

## 🧪 质量验收与已知边界

我们坚持**用可复现的真实证据说话**，不虚报通过率，也明确列出当前版本的已知边界：

- **自动化与真实窗口验收**：
  - **14 项代码与旧版对照门禁全部通过**：Rust 工作区通过 `cargo fmt` / `clippy -D warnings` / **79 项**单元测试，原有 Python **50 项**契约测试全部通过，覆盖真实 Git 工作树、CBM 0.9.0 事实层、无 Git 源码定位、`agy.exe` 自动发现与校验及 Claude 断网隔离。
  - **27 组（240+ 项）真实 Windows 窗口 UI 自动化测试全部通过**：覆盖任务运行、越界拦截、显式合入、未归图函数归类、15%–250% 缩放、动效与减少动效、运行光环、Claude / Gemini 型号列表、空闲占用与宿主断连恢复。
  - **安装、升级与回退演练通过**：独立目录安装、逐文件校验、防损坏拒绝与一键回退均已实测通过。
- **当前版本已知边界**：
  - 推荐先在**独立目录**安装并在项目副本上试用；真实模型端到端（派工 → 实施 → 验收 → 合入）与 Claude 在线回复仍在持续联调完善中（Codex 真实业务需求方案已实测跑通）。
  - 界面动效默认跟随系统设置，可在窗口「更多 → 动效」中单独为 Coevon 开启或减少。
  - macOS 和 Linux 的窗口已用示例数据逐页检查过，还没用登录过的 AI 账号试过真实回复。
  - 对外分发的便携安装包尚未加代码签名，Mac 版也没有做苹果公证，暂未覆盖 Windows 高对比度主题与 100% 缩放以外的极端路径场景。

---

## 📚 延伸文档与社区

- **[Coevon 宣言与 SMI 范式（docs/MANIFESTO.zh-CN.md）](docs/MANIFESTO.zh-CN.md)** · [The Coevon Manifesto (EN)](MANIFESTO.md)
- **征集帮手，不用会写 Rust 或 Swift：**[在 Mac 或 Linux 上跑完一个真实任务，告诉我们结果](docs/real-run.zh-CN.md)。还缺哪些系统，见 [issue 10](https://github.com/rockpunkgod/coevon/issues/10)
- [中文贡献指南（CONTRIBUTING.zh-CN.md）](CONTRIBUTING.zh-CN.md) · [Contributing (EN)](CONTRIBUTING.md) · [安全策略（SECURITY.md）](SECURITY.md)
- [在线交互式演示站（Coevon 自身架构图）](https://rockpunkgod.github.io/coevon/)
- [架构地图数据格式与 Agent 技能说明（SKILL.md）](SKILL.md)
- [v1.4.1 更新内容](docs/releases/v1.4.1.md)
- [v1.0 Rust Edition 产品设计与架构规范](docs/v3.1-rust-edition.md)
- [Windows 并行安装、迁移与回退指南](migration/WINDOWS-MIGRATION.md)
- [Schema 2 代码锚点规范](docs/schema2-anchors.md) · [事实层规范](docs/fact-layer.md)
- [Claude Proxy Guard 安全代理配置](guard/README.md)

---

## 📄 开源协议

本项目基于 [Apache License 2.0](LICENSE) 开源，可自由使用、修改与分发。发行包中附带的第三方组件与运行时遵循其各自的开源或分发许可。

---

## ⭐ Star History

<a href="https://www.star-history.com/#rockpunkgod/coevon&Date">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date&theme=dark" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date" />
   <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date" />
 </picture>
</a>

---

<div align="center">

### ⭐ 觉得有意思？点个 Star 支持一下！

如果你也受够了 AI 编码时的“架构失忆”和“越界乱改”，欢迎 **Star** 关注 Coevon 的后续演进，也欢迎提交 Issue 分享你的项目类型（Web / 嵌入式 / 插件）和多 Agent 协作场景。

</div>
