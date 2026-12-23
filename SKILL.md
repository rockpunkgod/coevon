---
name: arch-map
description: 架构地图：把任何程序翻译成可视化架构图——执行线、各段、编号步骤，以及外设、总线、引脚、DMA、中断、外部服务、数据库、宿主扩展点、消息通道等接口模块，每一处都对应真实的文件和函数，并能核对地图和代码是否还一致、追踪改动会波及哪里。用户在Coevon 桌面程序里选出要优化的环节、一段流程或一个接口，复制“改动单”或整张“改动清单”交给 Agent。适用于应用、服务、嵌入式固件（裸机、RTOS、嵌入式 Linux、CubeMX 工程）和各种插件（浏览器扩展、VS Code、Claude Code 插件与 MCP、Figma、Obsidian、WordPress、Electron）。用于：为项目建立或更新架构地图、把程序画成架构图；用户贴来以“【改动位置】”或“【改动清单】”开头的内容，或用编号（如 C10、B5–B7、模块 usart3）指位置；在有架构地图的项目里改完代码后报告动到了哪些步骤和接口并记到地图上。
---

# 架构地图

## 桌面与 CLI

三个系统各有自己的窗口，功能一样，引擎和 CLI 共用。Windows 上，在项目副本目录内运行解压包中的 `payload/coevon.exe open`，安装后可用版本目录中的 `coevon.exe` 启动同一桌面。macOS 和 Linux 上，从 v1.2.0 的下一版起，安装后直接打开 Coevon，见 [UNIX.md](packaging/unix/UNIX.md)。地图保存在项目的 `docs/arch-map.json`，事实查询、MCP 和任务台账都由 Rust CLI 提供。Windows 的安装方式、数据备份、旧 Python 符号指纹转换及回退步骤见 [Windows 迁移指南](migration/WINDOWS-MIGRATION.md)。

- 在全图选择步骤或接口，加入待办，在右栏填写业务目标或提出反馈。审阅选中的条目、文件、角色、模型和验收条件后，可确认派工。每个任务使用独立的 Git 工作树。
- 在任务中心读活动记录、核对差异和验收情况，也可以用 VS Code 打开该任务的工作树。合入时由用户填写提交说明并显式确认。
- 全图的画法：主路的段从左到右排成列，步骤在列里按顺序排在一条线上；主路之外的段放在各自那一列下面；每个接口模块挂在最常用它的那一段下面，板外设备挨着它走的总线；几乎每步都用的公共模块（如数据库）只画一次，不在每行上标。连线平时只画段之间的交接、回路和出口，悬停、选中或追踪时才画出步骤和接口之间的线。所以 `main`、`parallel`、`handoff`、`via`、`loops`、`exits` 写得准，图才清楚。
- Agent 读 `docs/arch-map.md`（`build` 生成），用命令行查、核对、追踪、记录。

下表中的 `coevon` 代表当前所选版本的 CLI。在同时保留两版的机器上，使用发行包里的 `coevon.exe` 完整路径即可指定 Rust 版。在项目目录外运行时可传 `--map` 指定地图。

### 原版行为对照

要复现旧安装的行为，在旧源码目录执行 `python scripts/archmap.py <命令>`。该版本的桌面入口为旧源码里的 WinUI 3，备用入口为 `app/` 中的 PyQt6 和离线网页。本目录 `win/` 是 v3.1 的窗口，需要和 `coevon-host.exe`、`coevon.exe` 成套使用，不能用旧命令单独编译安装。

### 命令

| 命令 | 作用 |
|---|---|
| `entry [编号或关键词]` | 先看起点和各阶段，再按编号找到具体代码位置 |
| `blast 编号或符号` | 查直接相邻的步骤和源码线索。重名用 `路径:符号`，`ref?` 只表明同名。没有范围标记不代表授权 |
| `slice 路径:15-35` | 仅读取相关行。三条短查询默认最多 500 个 UTF-8 字节，按提示追加 `--offset N` |
| `index` | 在本机更新索引。代码变动后刷新，再核对调用位置 |
| `init --agents --preview` | 预览本项目的工具指引。应用配置、可选编辑检查和两工具只读 MCP 见[接入说明](docs/feature-map.md#连接编辑器) |
| `init --project 名字 --root 代码目录` | 建一张空地图；`--root` 可以是绝对路径（地图不放在代码仓库里时） |
| `scan [--root 目录] [--all]` | 起草线索：入口、执行上下文（中断、任务、线程、定时器、帧循环）、交接物（队列、信号量、话题、IPC、扩展消息）谁建谁写谁读、宿主扩展点（命令、钩子、事件、MCP 工具、路由）、接口（外设、HAL 句柄、外部 HTTP、数据库、串口、进程、窗口、环境变量） |
| `import 配置文件或目录 [--merge]` | 从项目自己的配置导入接口模块：CubeMX `.ioc`（外设、引脚、DMA、NVIC、时钟、FreeRTOS 对象，并找出代码里的句柄和别名）、浏览器扩展 / Obsidian / Figma 的 `manifest.json`、VS Code 的 `package.json`、Claude Code 插件（`.claude-plugin`、skills、commands、agents、hooks、`.mcp.json`）、`package.json`、`pyproject.toml`、设备树 `.overlay/.dts`、compose 文件。`--merge` 写进地图，保留手写的 what、via 和额外的 match |
| `check [--repo 另一个工作树]` | 核对：每个代码位置的文件和函数还在、编号没重复、引用都存在、设置名在配置文件里 |
| `build [--html]` | 核对，连接步骤和接口模块，写 `arch-map.md`；`--html` 另出一份可分享的网页版 |
| `open [--select C6-C9]` | 在桌面程序里打开。地图放在仓库外时加 `--repo`；`--web` 用网页版。旧版 Python 命令的 `--qt` 只用于对照 |
| `install-app` | 在解压后的 Rust 发布包里运行，把整套程序装到独立目录，不覆盖旧版。源码目录里的旧 Python 命令只会说明安装方法 |
| `export [--out 文件]` | 输出解析好的整张地图（连线、每处的上下游、核对结果），桌面程序用 |
| `where C10 C6-C14 usart3 关键词` | 打印步骤或模块：做什么、代码、状态、时序、用到的接口、前后 |
| `impact C10 [--up]` | 改这里会波及哪些步骤和模块（`--up` 看它依赖什么） |
| `touched [--since 提交]` | 对比 git，列出这次改动动到的步骤和模块，以及改了但地图上没有的函数 |
| `record --ids C10,usart3 --note "做了什么" --by 你的名字` | 把改动记到地图上（程序里标“改过”），并重新生成 |
| `shortcut` | 在开始菜单放一个“架构地图” |
| `preview [编号 ...]` | 输出上下游、模块、文件、角色、代码调用依据和并行任务冲突。事实覆盖缺口随结果返回 |
| `map-diff --since BASE` | 输出该工作树变动的步骤、未核验锚点及新增的未归图函数 |
| `set-criteria`、`bind-tests` | 写入一个步骤的四类验收文字或完整测试标识列表 |
| `include-function`、`exclude-function` | 将源码根相对的 `文件:符号` 收进步骤或标为流程外 |
| `decision`、`answer --question ID --answer TEXT --expected REV` | 记录决策，或回答此工作区中的一条 MCP 问题 |
| `owners 编号 ...`、`criteria 编号 ...` | 查询角色、逐步标准与决策，返回 JSON |
| `mcp-config --agent Cursor [--read-only] [--compact]` | 输出绑定当前地图及工作区的 stdio 服务配置，`--compact` 仅保留两个只读工具 |
| `review-proposal --data JSON` | 按事件 ID 校验版本、审核人编辑后的差异，批准或驳回 |
| `import-junit --file 报告.xml`、`attach-evidence --module ID --format CAN --file 抓包.log` | 登记工作区相对路径的运行证据，可加 `--source` 署名 |
| `overlay` | 输出步骤状态、认领、待答问题、差异版本、阶段审计、步骤测试、接口证据和各任务工作树 |

## 在桌面程序派工

1. 把要改的步骤或接口加入待办，写清说明。也可以在「对话与方案」里生成计划或业务方案，再转到待办。
2. 在待办清单勾选条目，点「审阅并派工」。终审单会列出每个角色的步骤、文件、实施和验收模型、必需测试、先后顺序和发送内容。
3. 点「检查本机权限」，这一步不会请求模型。有问题时会写明原因，检查通过后才能冻结。
4. 点「确认冻结并创建工作树」。这时还不会启动 Agent。
5. 在任务中心启动实施。窗口会显示动作、文件、来源和用时，也可以停止并保留改动。
6. 核对红线、差异、交付单和测试，再验收。退回时要写明理由，然后新开一轮。
7. 全部验收通过并核验回执后，审阅合入内容、填写说明，再由用户确认合入。

只有 Codex 能实施，每次运行前 Coevon 都会在这台电脑上实测它的文件隔离，三个系统都一样。Claude Code 只审阅材料，在 Windows 上还需要 Proxy Guard；Gemini 只审阅材料，目前只支持 Windows。选择不能实施的 Agent 时，终审会立即说明并阻止。实施和验收不能使用同一个模型。谁改了范围外的文件，红线就会标成“越界”。

## 分工（所有项目通用）

用户 2026-11-26 定下、所有项目都这样分工，定义在 `assets/team.json`，只有这一份：

| 谁 | 负责 | 不做 |
|---|---|---|
| 后端（Codex） | 后端和实现：业务代码、测试、构建，验收通过后的部署和部署记录；每次交一份交付单 | 不改前端和地图结构；不替用户做产品取舍；严谨用在证明、修复、留记录上，不为“万一”加关卡 |
| 总设计、前端（Claude Code） | 整体结构和步骤划分（架构地图）、前端界面、给后端的交接文档；验收后端的每次交付，结果只有“通过”或“退回，附改动单” | 不直接改后端代码，发现问题写成改动单交给后端 |
| 用户 | 产品取舍、要花钱的测试、影响真实用户的开关 | — |

- 文件归谁按路径分：`ui/`、`frontend/`、`web/`、`static/`、`templates/` 下和 `.html/.css/.vue/.svelte/.tsx/.jsx` 归前端，`docs/arch-map.json` 和交接文档归总设计，其余都归后端。没有前端的项目（固件、命令行工具）就是后端做、总设计验收。
- 交接文档自动找：项目里有 `docs/*handoff*.md`、`docs/*交接*.md` 或 `HANDOFF.md` 时，后端按它写交付单、守它的红线，验收也按它的标准；没有就用通用的交付单格式和验收标准。项目自己的红线写在交接文档里，不改通用分工。
- `build` 在 `arch-map.md` 里写出“分工”一节，`where` 在每一步后面写“归 谁”，复制出去的改动单带【分工】一行，所以不管是助手执行还是用户手动贴给哪个 Agent，都知道这条该谁做。
- 收到改动单时，先看【分工】：不归你的文件不改，写成改动单交给对方；你是验收人就只读、只给“通过”或“退回”。
- 极少数项目的目录不合这套约定时，才在地图里写 `team`，只改某个角色的范围：`"team": {"roles": [{"id": "design", "owns": ["app/views/**"]}]}`。分工本身（谁、做什么、谁验收）不在地图里改。

## 收到改动单或改动清单时

```
【改动位置】C6–C9（项目 架构地图 · C 作答、核对）
【动作】优化选中的部分（保持它对外的作用，改进做法）
【目标】更准、更快
【要改的】……
【现在怎么做】【涉及接口】【代码】【前后】【状态】【时序】【会波及】【做法】
```

改动清单是多条改动单加一个总的【做法】，按顺序做。

1. 先 `coevon where <编号>`，`coevon impact <编号>` 看波及范围，再读【代码】里的函数。编号是固定名字，不代表位置；以地图和代码为准。
2. 按【动作】做：
   - 优化这一段：保持这一段交给下一段的东西不变（看【前后】、状态和【涉及接口】），改进内部做法。
   - 改做法、在前面或后面加一步、去掉：先说明会影响哪些相邻步骤和接口（`impact` 的结果），再动手。
   - 改接口配置：改外设参数、引脚、中断优先级、DMA、权限、外部服务参数等；嵌入式项目若有 `.ioc`，说明需要在 CubeMX 里同步改什么，或者直接改 `.ioc` 后重新生成。
   - 先问清楚：只解释，不改代码。
3. 【目标】是验收标准：动手前说怎么衡量，做完给改前改后的对比。【时序】里的周期、优先级、时限在改动后必须仍然成立。
4. 项目自己的规矩（AGENTS.md、CLAUDE.md、【做法】里的规则）优先于这里。
5. 改完：`coevon touched`，回复里写“动到的步骤和接口：C10、usart3”；流程或接口变了就改 json 再 `coevon build`（不通过不算完成）；`coevon record --ids … --note … --by …`。用户没让提交时，只记录不提交。

## 为一个项目建立地图

目标：用户看一眼就知道“一件事从进来到出去经过哪些环节、碰到哪些接口”，能指着任何一个环节或接口说“这里要优化”，并看清改了会波及哪里。

1. 读项目说明（README、AGENTS.md、CLAUDE.md、docs），运行 `coevon scan --root 代码目录` 和 `coevon import 项目目录`（先不加 `--merge` 看看认出了什么），再从入口读代码，跟着主数据走一遍。以代码为准，scan 和 import 只作线索。
2. 执行线（lanes）：谁在执行。主线程 / 线程池 / 后台服务 / 中断 / RTOS 任务 / 定时器 / 扩展后台页 / 内容脚本 / Webview / 钩子进程……最多六条，颜色按顺序分配；更多时把相近的归成一条。几个独立系统（多块板子、前后端、多个服务）用 `systems` 分组。
3. 段（stages）：在交接点切开（换执行线、状态变化、进队列、跨进程）。主路的段 `main: true`，按执行顺序；看护、监控、定时、配置、存储、接入层放旁路段。段里各步并行运行（多个传感器、多个独立消费者）时写 `parallel: true`，追踪时它们各自接上一段、交给下一段。段编号 A、B、C…
4. 步骤（nodes）：按执行顺序，一段 2 到 17 步；一步是用户会想单独改的一个环节。编号是段字母加数字。每步写：
   - `title`：用户的说法，十个字以内；`what`：现在做什么，一两句，写出条件和例外；
   - `code`：`文件:函数`、`文件:类.方法`（C++ 的 `类::方法` 写成 `类.方法`），3 到 9 个，按调用顺序；只写文件名也行；
   - 可选：`state`、`timing`（周期、时限、优先级）、`settings`（配了 `settings_source` 会核对）、`records`、`group`（小标题）、`modules`（`["usart3:读", "can1:写"]`，自动连接找不到时手写）。
5. 接口模块（modules）：程序和外界、硬件、宿主之间的每个接口都是一个模块。先 `import --merge`，再补板外设备、外部服务、数据库、窗口、宿主 API 这类导入不到的。每个模块写 `id`（小写加连字符）、`name`、`kind`、`group`（外设 / 板外设备 / 外部服务 / 数据 / 宿主扩展点 / 宿主 API / 消息 / 桌面 / 系统 / 中间件……）、`what`，可选 `config`、`pins`、`irq`、`dma`、`code`、`via`（经由哪个模块，如 IMU 经由 spi1）和 `match`。
   - `match` 是代码里认它的名字：句柄、实例名、别名、类名、API 前缀（`huart3`、`sbus_uart`、`chrome.storage`、`self.brain`）。`build` 在每一步的函数体里找这些名字，自动连上并判断关系：收、读、写、配置、用。名字要独特，太泛的（`data`、`self.store` 这类到处都有的）会把模块连到几乎所有步骤，必要时只在步骤里手写 `modules`。
   - 自动连接不看注释、文档字符串、import 行和日志文字里的名字；按名字取设备或服务（`FindOrExit`、`device_get_binding`）、构造封装对象、init 函数里的一切都算“配置”。所以“收数据”这类关系常常要手写：接收器件数据的步骤写 `"modules": ["dt7:收"]`，发出指令的写 `"can1:写"`。写完用 `impact <器件>` 看信号是否从器件经过主路一直走到输出，而不是漏进启动步骤。
   - `build` 会列出没连上任何步骤的模块；系统类模块（时钟、NVIC 表）没连上是正常的。
6. 主路之外的走向：`loops`（回路，什么时候走回去）、`exits`（出口）、`links`（任意两处之间的额外连接，带 `label`）。
7. `coevon build` 直到通过；用 `where` 和 `impact` 抽查几处，确认顺序、关系和波及范围说得通。
8. 在项目的 AGENTS.md 或 CLAUDE.md 加一行：这个项目有架构地图，用户会用编号指位置，改完要 `touched`、更新地图、`record`。
9. `coevon open` 给用户打开桌面程序；这台电脑还没装时，请用户用一行命令或发布包安装，见 README 的快速体验，不用装 .NET、Rust 或 Python。

## 嵌入式项目

固件的架构就是“谁在什么上下文里跑、靠什么交接、碰哪些外设”：

- 执行线按执行上下文分：启动、中断与驱动线程、各 RTOS 任务（多时按职责归组）、执行输出、看护与底座；嵌入式 Linux 再分内核和用户态。
- CubeMX 工程先 `import xxx.ioc --merge`：外设、引脚、DMA 流、NVIC 优先级、时钟、FreeRTOS 任务和队列都会成为模块，并自动找出代码里的句柄（`huart3`）和封装对象、硬件表别名（`usart3`、`sbus_uart`），所以用别名的框架（LibXR、XRobot 等）也能连上。
- 板外器件（IMU、电机、遥控接收机、上位机）各建一个模块，`via` 写它挂在哪条总线上；收它数据的步骤写 `modules: ["器件:收"]`，给它发指令的写 `"器件:写"`。这样追踪时信号能从器件一路走到控制和输出，全图上器件也会挨着总线挂在用它的那一段下面。
- 段之间的 `handoff` 写交接物（队列、信号量、话题、DMA 缓冲、带标志的全局量）；每步写 `timing`（中断优先级、任务优先级和周期、超时）。
- 代码位置可以写中断服务函数、启动文件汇编标号、宏、链接脚本或设备树里的名字；链接脚本、设备树、`.ioc` 这类文件只核对名字在不在，`touched` 里它们任何改动都算动到。
- 厂商代码（Drivers、Middlewares、CMSIS、SEGGER 等）默认不扫、不画，除非要改的就是它。
- 时间敏感的改动要说清怎么验证（示波器或逻辑分析仪看哪个脚、跑多久、看什么计数）；没有板子就说明只做了编译和静态检查。

## 插件和扩展

插件的架构是“宿主 ↔ 插件”：

- 执行线按插件运行的上下文分：浏览器扩展的后台、内容脚本、弹窗；VS Code 的扩展主进程、Webview、语言服务器；Claude Code 插件的 Agent 会话、钩子进程、MCP 服务进程；Electron 的主进程、渲染进程、预加载；Figma 的主线程和界面 iframe。
- 先 `import 插件目录`：清单里的命令、视图、钩子、权限、设置项、MCP 服务会成为模块（宿主扩展点、宿主 API）。权限模块带 `chrome.storage` 这类 match，用到它的步骤会自动连上。
- 交接物是宿主的消息通道：runtime / tabs 消息、port、storage、webview postMessage、IPC 通道、figma.ui 消息，`scan` 的“交接物”一节会列出谁写谁读。

## 维护规则

- 不手改 `arch-map.md`（和 `--html` 的网页），只改 json，再 `build`。
- 编号一旦给出就不改。新步骤取本段下一个没用过的数字，按执行顺序放进数组；删掉的步骤移到 `retired`，写上去向，编号不再用。模块 id 同理。
- `version` 写成“日期 · 分支 提交号”。
- 一份地图描述一个分支；要看另一个分支，`coevon check --repo 那个工作树`。

## json 结构

```json
{
  "schema": 2,
  "project": "项目名", "summary": "一句话", "repo": "E:\\path\\to\\repo", "root": "src/app",
  "version": "2026-11-26 · main d42e5d7", "rules": "动手前先读 AGENTS.md 第 0 节", "start": "B5",
  "systems": [{"id": "fw", "label": "云台固件"}],
  "lanes": [{"id": "isr", "label": "中断", "note": "要快、不能阻塞"}],
  "stages": [{
    "id": "B", "name": "传感与接收", "lane": "isr", "main": true, "parallel": true, "system": "fw",
    "where": "…", "states": "…", "handoff": "快照与话题", "handoff_note": "…", "tag": "…", "exit": "…",
    "nodes": [{"id": "B1", "title": "…", "what": "…", "code": ["Core/Src/stm32f4xx_it.c:USART3_IRQHandler"],
               "state": "…", "timing": "…", "settings": ["…"], "records": "…", "group": "…", "modules": ["usart3:收"]}]
  }],
  "modules": [{"id": "usart3", "name": "USART3", "kind": "串口", "group": "外设", "what": "…",
               "config": {"BaudRate": "100000"}, "pins": [{"pin": "PC11", "signal": "USART3_RX"}],
               "irq": [{"name": "USART3_IRQn", "priority": "5"}], "dma": [{"request": "USART3_RX", "stream": "DMA1_Stream1"}],
               "code": ["Core/Src/usart.c:MX_USART3_UART_Init"], "match": ["huart3", "usart3", "sbus_uart"], "via": []}],
  "links": [{"from": "B1", "to": "C1", "label": "遥控快照"}],
  "loops": [{"from": "D4", "to": "A", "label": "…"}],
  "exits": [{"from": "B", "label": "IGNORED", "note": "…"}],
  "settings_source": ["config.py"],
  "retired": {"C7": "并进 C9"},
  "excluded_functions": ["Core/Src/debug.c:print_frame"],
  "history": [{"kind":"decision","ids":["B1"],"agent":"Codex","question":"溢出如何处理？","options":["报告","忽略"],"answer":"报告","note":"溢出时报告"}]
}
```

schema 2 的步骤可增加 `"criteria":{"io":"输入输出","invariants":"不变量","budget":"性能预算","red_lines":"红线"}` 和 `"tests":["测试类::测试名"]`。上述字段和顶层 `excluded_functions` 都可省略。普通交付保留最近 60 条，历史决策持续保留。

写入前保存 `export` 的 `revision`。五个编辑命令都接受 `--expected REV --data JSON`。版本绑定地图路径和原始内容。以下为各自的 JSON 参数。

```json
{
  "set-criteria": {"step":"B1","criteria":{"budget":"单帧 5 ms 内处理"}},
  "bind-tests": {"step":"B1","tests":["receiver::test_frame"]},
  "include-function": {"step":"B1","code":"receiver.py:Receiver.consume"},
  "exclude-function": {"code":"debug.py:dump"},
  "decision": {"ids":["B1"],"agent":"Cursor","question":"保留原帧吗？","options":["是","否"],"answer":"是"}
}
```

## MCP、任务范围和运行证据

在 Cursor 的 MCP 配置中合并 `mcp-config --agent Cursor` 输出的 `mcpServers.coevon`。Claude Code 可以加载同一个配置。Codex 的 `mcp_servers.coevon` 使用其中的 `command` 和 `args`。查看他人的交付时用 `--read-only` 生成配置。Coevon 桌面派工会为每个角色传入专用配置。

Agent 用 `claim`、`progress`、`question` 或 `proposal` 提交带步骤编号的事件。问题可以有多个步骤和可选项；在该工作区继续独立工作，并把待答问题写进交付单。重新派工时用 `where` 查询人的回答。

差异提案包含 `proposal`（同一提案的名字）、`steps`（挂载的现有步骤）和 `items`。每项有稳定的 `key`，可用 `depends_on` 引用同一提案其他条目。支持以下操作。

| op | 字段 |
|---|---|
| `add_step` | `id, stage, title, what, code[]` |
| `add_module` | `id, name`，可带 `kind, group, what, code[]` |
| `flow` | `group=links/loops, from, to, label`，删除指定连接时传 `remove:true`；段交接用 `group=handoff, from=段编号, label` |
| `retire` | `id, destination`，退役编号及其去向 |

审核载荷含 `proposal, expected, action` 和可选的完整 `items`。其中 `expected` 是待审事件 ID，`action` 为 `approve` 或 `reject`。再次提交生成新版本；派工使用批准事件 ID 冻结差异。

`worktask.py create --repo REPO --map MAP --plan JSON` 接受 `steps, allowed_steps, files, approvals, business_version`。前三项和 approvals 是字符串列表；业务方案提供版本字符串。文件使用仓库相对路径，选中的步骤展开到其代码文件。`board --map MAP` 返回多任务状态；`conflicts --map MAP --data '{"steps":["B1"],"files":["worker.py"]}'` 返回交集。每次 checkpoint 的 `out_of_scope` 和角色越界可分别展示。

JUnit 标识是 `classname::name`，无 classname 时使用 name。每个绑定的用例都有当前快照的通过记录时，步骤为 green。失败为 red，跳过或缺失为 none，提交或源码快照已变化为 stale。接口证据保存导入时的文字，可通过模块的 module_evidence 查看原始署名、时间及提交。Agent 也可以用 MCP 的 `test_result` 和 `module_evidence` 提交文件。
