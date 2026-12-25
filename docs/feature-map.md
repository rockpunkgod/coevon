# 用功能地图试改一个项目

桌面版提供：Windows 从 v1.2 起，macOS 和 Linux 从 v1.3 起。首次打开项目会显示**功能地图**，已有的项目保留上次停留的页面。随时可以从左侧切回功能地图。没有地图的仓库先用桌面端起草第一张地图。

## macOS 和 Linux

三个系统各有自己的窗口，功能一样：Windows 用 WinUI 3，macOS 用 AppKit，Linux 用 GTK 4。下文说的都适用于三个系统，不同之处见[各系统的桌面版](coevon-native-desktop.md)。

## 例子：下单后只显示一次确认提示

1. 搜索“订单”，看看哪些页面会用到它。**查看详情**进入原有代码图，可继续看函数的调用者、被调用者和源码位置。卡片上的**查看依据**列出发现关系的文件和行号。要查看 C 的条件编译分支，沿原图下钻到对应函数。
2. 要先弄懂某个功能，保持锁定，点**让 AI 讲明白**。在对话里检查提问和材料，点发送按钮旁的模型名，可以选用已配置的小模型和推理强度。主动发送才会调用模型，可能产生费用。原有提问草稿和附件会保留。
3. 确认要改的功能后，点它的红色**已锁定**，变成绿色**可改**。比如只点“订单接口”，右侧提示“可能影响结账页面、支付”，这两项仍锁定。展开允许改动的文件，核对具体范围。
4. 写下预期效果，点**试运行**。首次使用会询问是否开启任务检查。若当前工具没通过文件隔离检查，可以为这次任务切换到 Codex，再等本机检查通过。切换不会启动模型或改变默认设置。确认时再看一遍允许的文件，创建副本，然后在任务中心启动执行者。原来的待办清单不参与本次选择。
5. 先看**验收单**。越界时先看差异，把任务退回，要求还原未授权的改动。执行者说明来自交付单，测试结果以宿主核对的记录为准。没有自动测试时，按建议在测试环境下单一次，确认只出现一次提示，刷新后不重复显示。满意后再按提示审查、确认合入。
6. 合入前可以停止执行，保留副本而不合入。已经通过 Coevon 合入的任务可从首页点**一键撤销**。如有多条记录，先选要撤回的那一条。检查冲突、填写原因并确认后，Git 用新提交还原改动，历史仍可追溯。

## 项目自检

在**功能地图**上点**项目自检**，无需选中功能。先看红色的不匹配，再看需要确认的提示。展开一条结果可跳到发出请求、定义字段和处理请求的代码。可以按请求名、字段或文件过滤。改完源码点**重新检查**，搜索词会保留。地图版本或功能范围变动时，旧的文件选择失效。

| 想排查什么 | Coevon 能提供的依据 |
| --- | --- |
| 点了试运行，宿主却拒绝请求 | 打开 Coevon 自己的地图，搜 `prepareTrial`。从 `StartTrial` 看发送位置，再看 Rust 里的 `Call::PrepareTrial`、`Trial` 和处理分支。拼错请求名、漏发必填的 `note`、多发禁止的字段会分别列出。 |
| 字段名对了，请求还是失败 | 例如接收端要求 `note` 是文字，发送端却写了 `note = false`。展开结果可以看到字段名、预期类型和实际类型，不会显示发送内容。 |
| 点了按钮后窗口一直在等 | 看发送端是否仍把请求名和参数写到 `method` 和 `params`。如果窗口按 `id` 等待回复，请求却缺少编号或写死了编号，自检会给出发送和读取回复的两处位置。 |
| 换了语言，按钮上只剩文案编号 | 查看 Fluent 语言文件的语法错误、重复定义、缺失文案和占位符差异。先修语法，重新检查后再对照不同语言，避免把无法解析的整段当成漏译。 |
| 网页点下单后没有反应 | 核对前端请求的方法和路径。如果前端发 `POST`，只找到同路径的 `GET`，会列出候选接口。没有找到、找到多个、依赖运行时值也会分别标明。 |
| 页面与组件之间断了 | 检查“找不到所引用的本地组件或函数”，查看引用行、导出名和导入路径。 |
| 想清理看起来没人用的接口 | 点**未见桌面调用**，查看接收端位置。仍需核对测试、动态调用和外部客户端。此项不计入错误。 |
| 窗口底部显示“地图核对未完成” | 点开看原因。读取代码失败时，地图上的位置会保留为“未验证”，不会派出补图任务。处理提示后点**重新核对**。项目自检里的**重新检查**只更新请求、引用和翻译等检查结果。 |
| 初次画图漏掉了哪些文件 | 点**首图未覆盖**。区分当时没能读取的文件、没有识别到函数的文件、从已选步骤没追到的文件。改完代码要重新起草才能比较首图覆盖范围。 |

自检只读源码，不运行项目、不调用模型、不改变文件权限。它只比对能从源码确定的内容，例如直接写出的数字或文字与接收端声明的类型。变量的运行时值、动态路由、页面表现和业务逻辑还需要测试。没有找到可检查的请求时，窗口会明确提示。

### 只有运行后才报错

要查接口、文案、Git 共变或实际输入输出，打开**排障**。[查看排障叠层和隔离探针用法](signals.md)。

点**项目自检 → 定位报错**，粘贴带文件名和行号的部分，点**查找位置**。例如在 Coevon 自己的仓库里粘贴下面两行，可以看到窗口和项目自检两个相关位置。

```text
at MainWindow.ShowDialog() in win/MainWindow.Host.cs:line 580
win/Views/GuideView.Diagnostics.cs:219
```

这两个行号来自一次旧版本的启动故障。当时小项目会在窗口准备好之前打开弹窗。核对历史报错时，请先确认代码版本。列表按报错顺序排列，同一行只列一次。点位置可查看代码。旁边的名称表示哪些地图步骤引用了这个文件，具体出错原因还需要复现和判断。

查找支持常见的 .NET、Python、JavaScript 和 Rust 调用栈。请先删除敏感内容。窗口通过本机标准输入传递文本，不把原文写入地图或命令行，不会运行粘贴的命令。匹配完成后会清空输入框。点**返回自检**可以继续使用原来的筛选。

### 用 Coevon 检查自己

从 Coevon 仓库打开自检可以使用 `coevon-desktop --repo . --map docs/arch-map.json --view diagnose`。在搜索框输入 `prepareTrial`，展开后可核对发送位置、接收定义、字段和处理位置。未见桌面调用和首图覆盖缺口各自单列，便于区分真实错误与需要人工解释的现象。

要核对函数级关系，在**全图**进入 **H6 → mod.rs → layout**，打开右侧的**调用依据**。其中 `order::Order::new` 由子模块声明和实现定位到 `order.rs`。`sid.clone()` 和克隆 Git 仓库的同名函数只有名字相同，不能据此扩大影响范围。点相应位置可查看源码。测试调用在图上单独折叠。

## 颜色代表什么

- 看到灰色**仅查看**时，源码里有这项功能，初始地图还没标出它。点卡片上的 **+** 或在**查看详情**中选择**加入地图**，核对文件、名称和地图位置。确认后只给这一个文件建立定位，原本的选择会重新上锁，目标文字保留。再点一次**已锁定**才会把这个文件加入试改范围。
- **加入地图**会更新地图文件。若地图跟源代码一起保存在仓库里，地图的改动需要和其他项目改动一样处理。Coevon 不会自动提交。
- 绿灯限定的是**本次任务允许交付的文件**，同一文件里的其他函数也在这个文件范围内。共享文件只有在相关功能都获准时才可改。缺少地图定位的文件只能查看。标记为仅提供依据的文件不能加入地图。
- Coevon 在 Git 工作树中安排试改，并在验收、合入时检查越界。红灯不会改变系统的文件权限。外部工具仍可能在副本里写入锁定文件。不要把不受信任的代码当作安全程序运行。
- 箭头基于已有地图关系、组件引用、显式函数调用或请求匹配。影响提示只用于安排复查。未识别的动态路径、外部服务和未覆盖代码都可能遗漏。改完代码可用**重新读取**刷新。
- 验收单的**查看详情**保留工作树路径、基线、交付说明、检查项和差异预览。大改动可以**导出完整 Git 差异**到任务目录。导出只对所查看的那一轮有效。

## Command line and MCP

For an existing map, run the native executable from a terminal. Use the actual path to your map if it lives outside the project.

```powershell
coevon --repo . --map docs/arch-map.json guide
coevon --repo . --map docs/arch-map.json diagnose
coevon --repo . --map docs/arch-map.json diagnose --strict
'win/Views/GuideView.Diagnostics.cs:219' | coevon --repo . --map docs/arch-map.json locate-error
coevon --repo . --map docs/arch-map.json connect
coevon --repo . --map docs/arch-map.json mcp-config --agent Cursor --read-only
```

The desktop, `guide` and the read-only MCP tool `feature_map` use the same Rust projection. Each link points to zero-based group indices. `file` and `targetFile` are relative to the repository. Positive line numbers start at 1. A map-only edge may lack a source location. Check `coverage` before relying on an impact list. Selecting a group does not grant access to affected groups.

`diagnose` and the read-only MCP tool of the same name return the checks without the graph. They accept the bound project and map. MCP takes no additional arguments. `errors` counts incompatible desktop requests and malformed or duplicate Fluent messages. `review` counts uncertain cases. `entries` lists problems first.

- `passed` counts matched desktop calls, including literal branches. `typeMismatch` compares explicit C# values with supported Rust field types by JSON kind. The check skips type comparisons for variables, custom deserializers and unknown types. It does not check numeric ranges, array elements or runtime values.
- A Rust receiver with no recognized C# sender yields `noSender` in a scanned mixed project. If a likely sender omits `method` or `params`, `requestEnvelope` points to the serializer and receiver. `replyId` asks for review when a sender assigns a pending request to `[id]`, the same class reads an `id` property and the outgoing ID is missing or a literal. These findings require confirmation. They do not prove a runtime hang.
- `matchedHttp` counts uniquely matched web requests. Check `receiverMethods`, `observedMethods`, `unobserved` and `coverage` before interpreting a zero count. Absence of a desktop caller is informational. A match cannot validate permissions, runtime dispatch or business behaviour.
- `translationFiles` and `translationMessages` count scanned Fluent files and distinct messages per file. The scan allows 1 MiB per file and 16 MiB in total. Peers such as `en.ftl` and `fr.ftl`, or `en/app.ftl` and `fr/app.ftl`, contribute to a common list of keys. The largest clean file containing each key supplies its comparison variables. Missing messages and variable differences require review. Resources with syntax errors or duplicate messages are excluded from this comparison until fixed.

By default findings are data. `--strict` prints the same JSON and exits with status 1 for errors, review items, incomplete impact lists or a limited scan or report. A project with no supported requests can have zero findings. The check does not execute project code or include request bodies or URL query strings.

`locate-error` accepts up to 256 KiB of UTF-8 trace text on standard input. The read-only MCP tool `locate_error` takes one string argument, `trace`. Remove sensitive data before sharing traces with any MCP client. Only paths listed in the map, its draft sources or Git's index under the source root can match. Use absolute paths for this checkout, or paths relative to the repository or source root. Ambiguous paths and files from other checkouts are skipped. Source reads are limited to 1 MiB per file and 8 MiB in total. The first 64 distinct locations include the line, current availability and up to 12 referencing step or module IDs. Only `found` locations can be opened. An old trace may still point to a different statement on a valid line.

To reproduce the desktop example in the Coevon checkout, build the local CLI and run the following commands. The test edits temporary copies of the actual caller and receiver files. It shows that the map structure check can still pass with a misspelled request, a missing field, a rejected field or an incompatible literal. It also changes the outer request and the reply ID. Diagnostics catch these changes and pass when the input is restored.

```powershell
cargo test --locked -p archmap-cli --test mcp_code self_check_reproduces
coevon --repo . --map docs/arch-map.json diagnose --strict
coevon --repo . --map docs/arch-map.json preview G5 --summary
coevon --repo . --map docs/arch-map.json facts impact --file crates/archmap-infra/src/first_map/mod.rs --symbol layout --direction down --depth 1
coevon --repo . --map docs/arch-map.json facts impact --file crates/archmap-infra/src/first_map/order.rs --symbol new --direction up --depth 1
```

`preview --summary` keeps the impact perimeter, conflicts, file ownership and per-function coverage. `fact_coverage` counts queries that reached the symbol limit, encountered unresolved definitions or included unverified calls. Each function can contribute to more than one count. Run without `--summary` for the complete returned graphs. Cross-language name matches without a verified bridge stay visible as unverified candidates. They do not extend the call traversal.

An extra tracked file with `readOnlyFile` has no grantable scope yet. **Add to map** records one file anchor after confirmation and resets the current selection. The user must then explicitly allow the new feature. Reviewed Web drafts retain file-level grouping via `guideGrouping`. The read-only MCP tool cannot add anchors or authorize changes.

A first map can retain up to 2,000 paths from the original scan in `guideSources.files`. These include untracked or non-Git sources omitted from sampled steps and Fluent resources that have no functions to map. A maintained map can also list files needed for checks in an exported source folder without Git. These paths provide read-only evidence. They grant no trial permissions, and an `evidenceOnly` group cannot be pinned. Newly created untracked files are outside this list.

The report's `draftGapCount` and `draftGaps` describe code coverage at draft time. Translation checks do not change this count. Rechecking refreshes the live results only.

**Try it** opens a review before creating a Git worktree. The **Change report** shows scope violations, the implementer's statement, recorded tests and a manual check. **Details** keeps the underlying paths and diff accessible. **Undo** checks for conflicts and asks for confirmation before making a revert commit. It applies to integrations recorded by Coevon.

### 连接编辑器

在**功能地图 → 连接 AI 工具**里点**配置本项目**。Coevon 检测本机工具，在项目里添加一小段指引并建立本地索引。重新打开 AI 工具，按提示检查项目设置。默认不调用模型、不开启编辑限制，也不注册 MCP 工具。

也可以在项目根目录用预览版 CLI。先预览将发生的变化，再决定是否应用。

```powershell
coevon init --agents --preview
coevon init --agents
coevon entry
```

已有地图会保留。没有地图的项目会用随包提供的索引工具起草 `docs/arch-map.json`。原来的 `coevon init` 仍创建空地图。用外部地图时，每条命令都带上相同的 `--repo . --map <地图路径>`。本机程序和地图路径保存在项目内由 Git 忽略的 `.coevon/local/cli.json`。只运行自己信任的 Coevon 程序。

#### 用三条命令逐步查代码

下面以结账页面为例。把步骤编号、函数名、路径和行号换成上一步查到的值。

```powershell
coevon entry A1
coevon blast Pay
coevon slice src/components/Pay.tsx:1-15
```

- `entry` 显示起点和各段的第一步。加编号、标题中的词或路径可缩小范围。
- `blast` 查步骤、文件或函数的一跳关系。同名定义可以翻页，用 `coevon blast src/components/Pay.tsx:Pay` 指定文件。名称有歧义时，保留可定位的组件和接口关系，隐藏仅靠同名推测的调用。先列定义，再优先列锁定文件。`map` 是地图里的关系，`ref?` 仅表示名称匹配。HTTP 和组件线索按文件关联。要查更远的上下游，用 `impact` 或 `preview`。
- `slice` 用项目相对路径和从 1 开始的行号，读取源码目录中已入图、草图收录或受 Git 跟踪的源码。只接受不超过 4 MiB 的 UTF-8 文本，拒绝链接、隐藏路径和越出项目的路径。

这三条命令默认最多输出 **500 个 UTF-8 字节**，含末尾换行。可加 `--budget 128` 至 `--budget 8192`。有后续内容时，按提示把 `--offset N` 加到原命令上，保持预算不变。源码长行续段的行号后有 `+`。预算约束查询正文，实际 token 数和客户端附加内容由工具与模型决定。

代码有变化时运行 `coevon index`。它按内容复用未改文件的解析结果，在本机重连跨文件关系。`blast` 先排序，再核对当前页涉及的源码。过期的引用保留翻页位置，隐藏行号和授权标记。新调用者、文件增删或中间路由变动可能要更新索引后才会反映出来。

`map only` 表示只有地图，`partial` 表示覆盖不全，`stale` 提示重新建索引。索引支持 JS/TS、Python、Rust、C/C++ 和 C#，最多 5,000 个文件、每文件 2 MiB、合计 96 MiB。C 函数位置复用地图的条件编译恢复规则。每次查询最多核对 64 个文件的内容，组件和接口关系最多收录 500 条，同名引用候选最多 500 条。缺少线索不表示没有依赖。

#### 只允许直接编辑选中的文件

先在地图上选好可改功能，确认文件列表。打开**连接 AI 工具**，勾选**只允许直接编辑这次选中的文件**后点**配置本项目**。不勾选会保留已有范围。未被选齐的共享文件仍锁定。地图版本变化后需要重新确认。

命令行用 `coevon guide` 查功能的 `id`，每个功能传一次 `--allow`。下例适用于存在 `file:components/Pay.tsx` 这一组的项目。

```powershell
coevon init --agents --client codex,claude --allow file:components/Pay.tsx
coevon guard --file src/components/Pay.tsx
```

| 工具 | 项目指引 | 可选的直接编辑检查 |
| --- | --- | --- |
| [Codex](https://developers.openai.com/codex/hooks/) | `AGENTS.md` | `.codex/hooks.json` 检查 `apply_patch` 中的所有文件，只放行已有文件的更新 |
| [Claude Code](https://code.claude.com/docs/en/hooks) | `CLAUDE.md` | `.claude/settings.local.json` 检查 `Edit`、`Write`、`MultiEdit` 和 `NotebookEdit` |
| Cursor、Windsurf | `AGENTS.md` | 仅添加指引 |

工具需要加载并启用对应的 `PreToolUse`。放行时退出码为 0 且无输出，拦截时退出码为 2 并向标准错误写两行原因。终端命令、其他工具和编辑器自身的写文件操作不受这项检查限制。要隔离改动，仍使用**试运行**和验收单。

`blast` 的 `[ALLOW]` 和 `[LOCK]` 显示已保存的文件范围，无法证明外部工具已加载设置。没有标记时不要推断已授权。用 `coevon init --agents --unprotect` 解除保护，或用 `coevon init --agents --remove` 一并移除受管指引与本机绑定。地图、已有 MCP 连接和指引区块外的内容会保留。

被拦下的编辑会记在本机，和已保存的文件范围放在一起，不写进项目。每条记录有时间、文件、工具和操作。查询和处理方法：

```sh
coevon blocked                        # 列出被拦下的文件，JSON
coevon blocked --allow src/api.ts     # 把一个有关联的文件加入范围
coevon blocked --clear                # 清除记录，范围不变
```

- **有关联**：文件和某个可改的文件在地图上属于同一步、由连线相接，或者在代码里互相调用、由页面和接口相连。范围可能定窄了。
- **没有直接关联**：AI 可能跑偏了。运行时才决定的调用可能识别不到，请先看一眼文件。
- 只能把有关联、已存在的文件逐个加入，规则文件和地图文件除外。从工具的下一次编辑起生效，重新选择可改功能后需要再次加入。
- `coevon report` 会列出所对比的提交之后被拦下的编辑，桌面版的**改动**页显示同样的内容，并带**将此文件加入范围**按钮。
- 工具不会把想改的原因传给 Coevon，所以这里只有文件和关联，没有原因。

#### 收工自动出验收单，提交前再把一次关

这两项在三个系统的命令行里都能用，默认不开启。项目里至少要有一次提交。

```sh
coevon init --agents --report --test "npm test"
coevon init --agents --client codex,claude --allow file:components/Pay.tsx --commits
```

- `--report` 在项目的 `.claude/settings.local.json` 和 `.codex/hooks.json` 里添加一个 `Stop` 钩子。[Claude Code](https://code.claude.com/docs/en/hooks) 和 [Codex](https://learn.chatgpt.com/docs/hooks) 每次答完后，Coevon 写好验收单，并在工具里显示结论、越界的文件、测试结果和网页位置。没有新改动时不出声。Codex 需要你先信任新钩子才会运行它。
- 只报告这次的改动。开启时已有的改动、已经提交并看过的改动，以及拉取或合并带来的别人的提交不会算进去。AI 自己提交了代码也照样会报告。
- `--test` 是你自己的测试命令，每次收工都会运行。命令保存在项目之外，项目里的文件不能改它。整个过程最多等 10 分钟，不加 `--test` 时最多等 2 分钟。超时会提示你自己运行 `coevon report`。
- `--commits` 要和 `--allow` 一起用。它安装项目的 `pre-commit` 钩子：提交里有范围外的文件就拒绝，不论文件是怎么改的。接入时由 Coevon 写入的文件可以提交，之后被改过就不行。合并带来的他人改动和其他工作树不受影响。
- 项目已有自己的提交检查（例如 Husky）时，Coevon 不会改动它，会给出一行命令让你自己加进去。
- 用 `--no-report` 关闭自动验收单，用 `--unprotect` 取消范围和提交检查，用 `--remove` 全部移除。

提交检查是提醒，不是沙箱。人可以用 `git commit --no-verify` 主动跳过，跳过后的改动仍会出现在下一张验收单里。

#### 按需启用只读 MCP

在**查看详情**里选择工具，或执行 `coevon init --agents --mcp codex`。项目级选项支持 [Codex](https://developers.openai.com/codex/mcp/) 的 `.codex/config.toml`、[Claude Code](https://code.claude.com/docs/en/mcp) 的 `.mcp.json` 和 [Cursor](https://cursor.com/docs/context/mcp) 的 `.cursor/mcp.json`。配置前会在本机启动 Coevon 验证握手、工具列表和入口查询。**Hook 与 MCP 配置含本机路径，提交前请检查。**

`coevon mcp-config --compact` 输出手动接入配置。`coevon mcp --compact` 只提供两个工具，`coevon_query` 接受 `op`（`entry`、`blast`、`slice`）和 `target`，`coevon_check` 汇总静态检查。都可传 `budget` 和 `offset`。已有完整 MCP 接口保持兼容。

原有 `coevon connect` 默认只检测。明确选择直接接入时，Codex 使用项目配置；Cursor 和 Windsurf 使用个人配置，其他窗口也能查询这个项目。修改已有的个人 JSON 配置前会备份，遇到冲突的同名连接会停止。

`connect --client claude --apply` 不会启动 Claude Code，并会提示手动接入。`coevon mcp-config --agent "Claude Code" --read-only` 可打印只读配置；也可通过上面明确的项目级 `init --agents --mcp claude` 选项写入 `.mcp.json`。其本机验证只启动 Coevon 自己，不启动 Claude Code 或模型。

### 哪些关系可以看到

对 React 和 Next.js，地图检查实际使用的组件和导入函数，可以沿具名转导出找到定义文件。局部参数或变量与导入的名称相同时，会按作用域区分。Next.js Pages API 只有默认导出时，可以显示路径，暂不推断 HTTP 方法。

对 Express、FastAPI 和 Flask，地图会沿直接导入的路由对象查找注册位置。比如主程序注册了前缀 `/api`，另一个文件注册了 `/v1/orders`，地图会用 `/api/v1/orders` 匹配前端请求。点开依据可以核对这两处代码，也可以搜文件或路径。一个路由被重复挂载、前缀由运行时生成、间接导出等情况可能无法识别。

### Static coverage

The scanner uses Tree-sitter for TS/JS, JSX/TSX and Python. It follows local imports, named re-exports, a subset of literal TypeScript path aliases, direct calls to imported helpers, static HTTP methods and routes. It recognizes common React, Next.js, Express, FastAPI and Flask patterns. Multiple matching handlers appear as candidates. Dynamic mounts and generated URLs may be missing. A draft may surface additional tracked web files as read-only evidence.

When both C# and Rust files are mapped, the scanner looks for a System.Text.Json envelope with `method` and `params` and a corresponding Serde tagged enum. It follows up to four layers of thin forwarding methods. Literal methods, anonymous objects, simple adjacent local declarations, conditional alternatives and some expression-bodied helpers can be checked. Custom converters, generated definitions, reflection, overloads and dynamic calls can escape detection. Only a uniquely attributed, matched message can create a `message` link.

Source limits are 1 MiB per file, 64 MiB for web sources and 32 MiB for the desktop check. Each scan can supplement map anchors with up to 2,000 tracked files. The report retains up to 512 entries per category. The impact lists share a budget of 250 entries per group. High fan-out groups can borrow unused capacity. `affectedLimited` and `incompleteImpacts` identify shortened lists.

### Windows desktop smoke test

Use PowerShell 7.4 or later in an interactive Windows session. Set `$publish` to the folder containing `coevon-desktop.exe`, `coevon.exe` and `coevon-host.exe`.

```powershell
./packaging/windows/feature-map-smoke.ps1 -Desktop (Join-Path $publish 'coevon-desktop.exe')
```

The test opens an isolated sample with default settings. It verifies shared-file locks, selection and impact filters, and that Details opens the code view. It temporarily changes an HTTP method in the fixture, verifies the mismatch, restores the source and checks that the same scope is still selected. It leaves a screenshot in the temporary sample folder. It never starts an agent.
