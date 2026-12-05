# ArchMap v3.1 验收记录

实施规范为 [v3.1 Rust Edition](../docs/v3.1-rust-edition.md)，业务编号沿用[本项目地图](../docs/arch-map.json)。以下是分项证据。整版签核单独记录，安装切换由用户批准。

## 工程分层和决定

| 范围 | Rust 实现及决定 | 对照与检查 |
| --- | --- | --- |
| 业务图、稳定编号、归属、方案 | `archmap-core` 解析语义地图，保留扩展字段。事实提供者返回符号、覆盖和快照，业务归属从项目团队配置推导。 | [核心](../crates/archmap-core/src/lib.rs) · [归属与团队](../crates/archmap-core/src/team.rs) · [差分命令](evidence/rust-anything-app.md) |
| 事实、源码、配置导入、锚点 | `archmap-infra` 对接固定 CBM，各次索引拥有独立目录和工作树标识。C/C++ 用固定解析器，Python 结构指纹有版本。根据真实编译数据库调用 clangd。 | [事实接口](../crates/archmap-core/src/facts.rs) · [索引测量](evidence/index-latency-windows.json) · [真实 STM32 编译配置](../tests/migration/evidence/windows-clangd.json) |
| 协作、交接、验收 | `archmap-runtime` 在同一任务 SQLite 中记录宿主、Git、测试、人工和模型自报。实施和验收绑定 attempt，恢复或接力时核对文件与依赖。 | [任务宿主](../crates/archmap-runtime/src/run_host/mod.rs) · [真实 Git 和任务 CLI](../tests/migration/evidence/windows-worktask-cli.json) |
| Windows 桌面 | 11-30 用户要求改用原生界面。WinUI 3 窗口只显示内容和转达操作，Rust 宿主负责全部任务规则。egui 阶段的证据只适用于 RC10 及以前。 | [桌面技术决定](../crates/archmap-host/WINDOWS-POC.md) · [宿主接口测试](../crates/archmap-host/tests/protocol.rs) · [egui 阶段审查索引](evidence/frontend-review-index.md) |
| 外部能力与分发 | 本机 Git、官方 Agent CLI、固定 CBM、可选 clangd 各自有明确边界。Release 提供原生桌面、CLI 与版本管理器。旧 Python/C# 留作可运行的行为参照。 | [静态导入表](../tests/migration/evidence/windows-static-pe.json) · [安装入口](../tests/migration/evidence/windows-entrypoints.json) · [并行试用和回退](WINDOWS-MIGRATION.md) |

## 阶段证据

| 阶段 | 实际检查和证据边界 |
| --- | --- |
| P0 | 原 Python 50 项、两个 C# 单文件回归和 WinUI Release 构建。原 Codex MCP 探针记录了 claim，Windows 临时目录清理两次均报错。Rust Anything 5.0.2 的单元录制包含 219 个 `split_anchor` 用例，另有 CLI 整程序录制。适用命令、构建哈希和失败项分别保存。[原版基线](evidence/legacy-baseline.md) · [单元 gate](../tests/migration/evidence/p0-graph.json) · [Release 应用回放](evidence/rust-anything-app-release.json) |
| P1 | 旧程序实际保存的项目偏好由 Rust 回读；手工和业务清单共用派工终审。真实 Windows Git 工作树、SQLite、MCP 权限、必需测试、停止及恢复由本机用例覆盖。各 Agent 的模型目录、工具约束和实际请求区别记载。Claude Code 的 Haiku 由真实客户端在断网合成环境报告空工具、空 MCP、零费用，正式联网回复仍待用户实际调用。[Claude Code 材料能力](../tests/migration/evidence/windows-claude-materials.json) · [偏好对照](evidence/legacy-preferences.json) · [宿主测试](../crates/archmap-runtime/src/run_host/tests.rs) · [本机访问实测](../tests/migration/evidence/windows-agent-mxc.json) |
| P2 | 从 ArchMap、Answer Agent 和实际 CubeMX 生成工程的独立副本派工。真实进程、真实 Git、独立查询、缺少必需测试时拒绝、最终签收快照与合入日志均经核验。三项回归使用确定性执行器。另在合成 Git 项目中通过正式 CLI 创建任务，调用桌面同一宿主，由实际 Codex 按指派查询 CBM 并写出文件。宿主独立核对四个符号字段，实际 Gemini XHigh 审阅并取得同一快照的签收回执。[真实多 Agent 操作记录](../tests/migration/evidence/live-codex-gemini-cbm.json) · STM32 工程未上板。[三项目运行](../tests/migration/evidence/project-runs.json) · [Gemini High](../tests/migration/evidence/gemini-materials-high.json) · [Gemini XHigh](../tests/migration/evidence/gemini-materials-xhigh.json) |
| P3 | Windows 测量原/新应用启动、空闲工作集、图操作、索引查询及十万条日志。真实 ArchMap 图和两组合成规模分别报告。Windows Graphics Capture 的窗口合成变化间隔和物理显示器扫描属于不同测量范围。[原 WinUI 同机记录](evidence/windows-winui-original-20261129/README.md) · [相机测量独立审查](evidence/gemini-gui-original-camera.md) · [日志页](evidence/windows-egui-20261129/long-log-100k-bounded/run.json) · [离线分享](evidence/offline-browser.json) |

## 产品决策的核对入口

| 决策 | 应当能从正常入口观察的行为 |
| --- | --- |
| D1 | 项目、导航、任务态势条和可调整右栏。宽屏任务中心默认腾出工作区，小窗保留返回定位。 |
| D2 | 单份待办按项目保留，复制、排序和局部派工。确认时冻结所勾选条目。 |
| D3 | 信息分层、自解释标签、互斥和钉住、仅当前区块的快捷键。任务日志每次只加载一页，支持最近/最初与双向跳转。 |
| D4 | 右栏三种模式，项目文件引用和命令、版本反馈、Markdown、明确请求模型与服务端报告模型、停止和新会话。 |
| D5 | 查看和调整角色、依赖、范围、地图动作、测试和发送边界，检查实际环境、冲突和 Git 基线，确认时复验。 |
| D6 | 画布节点选择、追踪及加入待办、分段折叠、归属和状态、任务到图的往返。 |
| D7 | 交付原文、阶段与最终差异、输入输出快照、必需测试、退回意见、保留和接力。外部证据变化使回执失效。 |
| D8 | 取消不会改变 Git；显式快进也支持等价手工提交。提交但未合入和合入后警告分别显示。外置地图需要单独确认、保留原件备份，只更新地图时记录原 Git HEAD。 |
| D9 | 深浅色、窄屏键盘定位、中文输入、减少动效和不同 DPI。性能在实测硬件和实际图规模下报告，显示器标称刷新率不能用作交付帧率。 |
| D10 | 角色与模型独立、手动任命和有原因的接力。单工作树一名写入者，互不冲突的任务可在各自工作树并行。外部台账经人工链接或 JSON 交换，只导入引用，本地验收保有决定权。 |

## 旧版桌面流程的核对

Windows 原界面允许人工添加接口、编辑步骤的验收标准、关联测试和决策，也能从引脚定位模块，挂日志、调用链、串口或 CAN 记录。Rust 入口通过当前地图、业务编号和工作树绑定执行。外部编辑的地图从后台重新读取，原文件短暂无效时保留最后一次成功的视图。

地图变更提案由人工逐条审阅。派工冻结所勾选条目，对照同一工作区或其已登记任务工作树中的原批准事件。宿主核验新对象、真实代码位置、接口关系、退役去向或流程边。实测同一批准含两条变更，只派其中一条。篡改条目、扩大步骤范围、伪造收据和引用已替代版本均被拒绝。输出与原 Python 验证器逐例核对。[批准差异回放](../tests/migration/evidence/map-approval-dispatch.json)

任务详情中的“冻结提示词与参数”读取确认时保存的输入，关联当前项目、工作树、阶段和轮次。活动记录可展开，交付、验收、差异和复制出的提示词均经过凭据过滤。旧任务可以从“历史任务记录”读取。入口中的“最近项目”保存地图与指定代码仓的配对，“浏览…”打开 Windows 原生地图文件选择器。

派工终审读取所选待办、明确的文件边界和当前工作区的占用记录。它核对经批准的地图变更投影，并在确认时重新检查。完整调用图与影响分析由 CLI 的 `preview` 提供。旧候选在 ArchMap 自身的 B1、B3 两项上，为终审生成了约 60 MB 的事实图，界面超过 140 秒仍在等待。定向修复保留同一套冲突规则，终审不再生成这份未展示的图。

在 Windows 桌面中显式应用一份外置地图时，旧候选从点击到显示终态用时 35.264 秒。19 个后台 Git 子进程从创建到开始执行 Git 命令，累计等待 33.451 秒，前台窗口也多次被控制台占用。内部 Git 命令改用 Windows 的 `CREATE_NO_WINDOW` 后，同机同图两次完成时间为 2.397 和 2.492 秒。九项入口核验均通过，包括取消、确认、写入摘要、原件备份、两端 Git HEAD 及工作区状态。两次均由 ArchMap 保持前台，Git 命令参数与内容复核沿用原路径。[三次交错实窗记录及内核计时](evidence/windows-background-git.json)

## 复验

从仓库根目录运行 `cargo fmt --all -- --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、`cargo test --locked --workspace` 和 `cargo build --locked --release`。需要真实安装、原程序、凭据或 Windows 输入的探针在各自证据中指明，普通单元测试不会发起外部模型请求。官方 Rust Anything 的录制、回放、差分及 gate 用法分别列在[应用回放说明](evidence/rust-anything-app.md)与[单元录制程序](../tests/migration/record_split_anchor.py)。
