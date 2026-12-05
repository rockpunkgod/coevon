# 事实层与锚点验收记录

规格分支为 `docs/architecture-contracts`，基线为 `40b217a65ad8f07dfcf0e6ec97288deeb13ba351`。本次实测环境为 Windows x64、Python 3.13.15 和 .NET 10。

## 运行环境

CBM 0.9.0 官方 Windows amd64 压缩包 SHA-256 为 `92f96896f952e539f0d6cb34d7892a25064b677ccbf808b8f8310ad897e86f2c`，解压后的可执行文件 SHA-256 为 `9a205fa5ae759fbc866bfe1554f0c05a303be9ae6e0a00f94d875dc0c25e0680`。默认位置是 `%LOCALAPPDATA%\ArchMap\tools\cbm-0.9.0\codebase-memory-mcp.exe`。也可用 `ARCHMAP_CBM` 指定已核验二进制的绝对路径。C/C++ 规范化依赖可用 `python -m pip install -r scripts/facts/requirements.txt` 安装。[官方发布和校验文件](https://github.com/DeusData/codebase-memory-mcp/releases/tag/v0.9.0)

适配器通过 CLI 的 `index_repository` 设置 `persistence=false`，用 `index_status` 对照项目和根目录，用公开的只读 `query_graph` 获取定义与 CALLS 边。实测索引状态 ready，共享产物标志 false，干净检出在运行前后执行 `git status --porcelain --ignored` 均为空。CLI 退出后没有 CBM 常驻进程。此版本没有 `check_index_coverage`，输出报告排除项、跳过数、未读取的输入及 partial 覆盖。每次 refresh 独立使用工作区外的临时缓存。同一次批量核对复用索引，结束后释放。未安装 CBM 的 MCP 或 hook。

## 复现命令

以下命令在 Arch Map 检出目录运行，将大写占位符替换为实际路径。业务 `where` 和 `impact` 延续原有语义。

```powershell
python scripts/archmap.py facts locate --repo REPO --root SRC --symbol QUALIFIED_NAME
python scripts/archmap.py facts symbols --repo REPO --file PATH_FROM_GIT_ROOT
python scripts/archmap.py facts callers --repo REPO --symbol QUALIFIED_NAME
python scripts/archmap.py facts callees --repo REPO --symbol QUALIFIED_NAME
python scripts/archmap.py facts impact --repo REPO --symbol QUALIFIED_NAME --direction both --depth 3 --limit 200

python scripts/archmap.py --map MAP --repo REPO anchors status
python scripts/archmap.py --map MAP --repo REPO anchors migrate --owner A1
python scripts/archmap.py --map MAP --repo REPO anchors accept --owner A1
python scripts/archmap.py --map MAP --repo REPO export --out EXPORT_JSON
python scripts/archmap.py draft --root SRC --out NEW_REVIEW_FILE

python -X utf8 -m unittest discover -s tests -v
dotnet publish win/ArchMap.csproj -c Release -r win-x64 --self-contained true
```

迁移或确认只更新指定步骤或接口，原子写入锚点、旧版 code 投影和 history。对于重载可传入 `--choices '{"a1":{"file":"src/example.cpp","symbol":"Example.run","signature_hash":"sha256:..."}}'`。状态查看和导出只读。旧绑定显示 legacy/unverified。投影冲突、缺失引擎、覆盖不足或指纹版本不符均给出原因。

## 真实项目对照

| 样本及源码范围 | 改动 | 定位与结果 | 单次刷新 / 定位 | 临时索引占用 |
| --- | --- | --- | --- | --- |
| Answer Agent，`helpdesk/autopilot`，85 个快照输入 | 提交 `eef2ab494133bd9a32c1b4a88c6dfb8124112840` 的副本，将扫描间隔的 `<` 改成 `<=` | `scheduler.py:SchedulerMixin.tick_hook` 第 135–161 行，verified → changed，body_changed | 2.521 秒 / 0.222 秒 | 12,484,752 字节 |
| STM32F103 教学工程，`Core/Src`，7 个快照输入 | 无 Git 的工程副本，增加一次 `HAL_IncTick()` | `main.c:HAL_TIM_PeriodElapsedCallback` 第 662–674 行，verified → changed，body_changed | 0.677 秒 / 0.065 秒 | 2,392,208 字节 |

两次试验在改动后均显式刷新，结束后恢复样本文件。下列值为源码快照的 SHA-256。

| 样本 | 原始 | 改后 |
| --- | --- | --- |
| Answer Agent | `b3d08eaac2c8888bb3bf925c39f4c281405b71f7e4c69798759df12ec5ae5ec5` | `ffc1e89f42954f42ab261996ef9aa83e3384bc512579cac01d6191866ba4e666` |
| STM32F103 | `dd14a6941c131c4106858fc232962fa29a14e8b5e315d5185e348bcf4431266f` | `894466425d9d191845b3bf0a7b6b5e97ef856f20d457ac798af69b762e5577fe` |

在真实 Answer Agent 地图的副本上显式迁移 A1，导出得到 6 个 verified 锚点和 260 个 legacy/unverified 代码位置。实际启动 WinUI，A1 右侧显示六个锚点及各自的理由。Windows 中文工作区路径通过 UTF-8 参数文件传给 CBM。

## 编译器核对

在 STM32 工程运行 `make -nB -C Debug Core/Src/stm32f1xx_it.o` 提取实际编译命令，将驱动名解析为已安装的 GNU Arm Embedded GCC 14.3.1 绝对路径，以原构建目录和实参生成所选 TU 的 `compile_commands.json`。目标为 Cortex-M3。clangd 23.0.0git 首次检查指出 GCC 专用统计选项 `-fcyclomatic-complexity` 无法识别。适配器在外部临时数据库中省略这项，并在输出中记录。目标、宏、头文件搜索目录和驱动均来自真实命令。

```powershell
python scripts/archmap.py clangd-check --repo FIRMWARE --file Core/Src/stm32f1xx_it.c --database COMPILE_COMMANDS_JSON --clangd CLANGD_EXE --driver ARM_GCC_EXE --line 228 --column 10
```

最终 `clangd --check` 退出码 0、诊断 0、缺失头文件 0。LSP 在第 228 行确定 `DMA1_Channel1_IRQHandler` 对 HAL DMA 处理函数的引用，返回声明位于 `Drivers/STM32F1xx_HAL_Driver/Inc/stm32f1xx_hal_dma.h` 第 381 行，证据为 compiler/resolved。编译上下文指纹为 `5181308d27772167b90f09ad84f92ac32b9970f0ea92517efaf98c9f48df59a0`。验证范围为一个翻译单元。整机固件构建、烧录、硬件时序和动态回调运行未实测。

## 派工与交付

契约测试覆盖同 HEAD 同名 worktree 隔离、未提交修改、索引中途变化、失败后丢弃旧快照、超时和取消、重载与重命名、调用改变、格式化、宏续行、投影冲突、旧命令兼容和草稿防覆盖。任务测试覆盖脏主工作区拒绝、Agent 自提交、删除、重命名两端、未跟踪文件的阶段归属、外部地图副本和显式快进合入。

任务元数据、阶段快照和交付记录保存在 `%LOCALAPPDATA%\ArchMap\tasks\run-*`。批准合入后，在任务工作树提交已验收的改动，再执行 `python scripts/worktask.py merge --task TASK_DIRECTORY`。执行器先复核待合入内容、主工作区清洁状态及 base，合入后再核对地图。

2026-11-27 完成 Claude 官方账号授权。经 Claude Proxy Guard 核验的受限 CLI 返回 `loggedIn=true`、`authMethod=claude.ai`、`apiProvider=firstParty`。发布版 WinUI 的单次只读调用准确读回了临时文件中的随机校验串，目录清单和文件内容经核对一致。

### ArchMap 在自己的仓库中派工

在 WinUI 打开本仓库的 `docs/arch-map.json`，从右栏确认两条改动。任务 `run-ujqyyibc` 从 `f88e856` 创建。下表来自实际交付单和每一阶段首尾的工作树快照。

| 阶段 | 文件变化 | 结果 |
| --- | --- | --- |
| Codex 后端 | `scripts/worktask.py`、`tests/test_contracts.py` | 创建任务目录和分支前校验地图及源码范围，新增三项回归测试 |
| Claude 设计 | `win/Views/AgentPane.cs`、`docs/arch-map.json` | 右栏区分派工前失败、已有工作树的失败及验收结论，更新 A2 和 B3 的地图说明 |
| Claude 只读验收 | 0 个文件 | 读取后端交付单及任务索引，结论为「通过」，生成 `accepted.json` |

协作提交为 `723a079`。快进合入后，在接收工作树重新索引了 58 个输入，五个文件锚点均通过。两个检出的 25 个文本文件存在 LF/CRLF 差异，逐文件比对确认仅换行表示不同。重新使用同一验收凭据核对同一提交成功。

后端沙箱跳过了 Windows 目录联接用例，且缺少可用的 CBM。回到宿主机后，使用固定版本的 CBM、真实 Git 工作树和 Windows 目录联接运行全套 17 项测试。另行发布 WinUI Release，并从新版本右栏在有未提交修改的 ArchMap 仓库发起派工，实测界面显示「派工前失败」和具体原因。保留与取消、模型退回后的重做未在本次真实模型流程中单独触发。

### Windows 派工沙箱建索引、查符号

2026-11-27，从 D 盘安装版 WinUI 右栏给 Codex 派发 A2 核验任务，使用 ArchMap 提交 `9273e48` 的独立 Git 工作树。派工进程使用 MXC 和 `workspace-write`。首轮缺少命令执行凭据，经右栏退回后，第二轮取得两次实际调用的原始 JSON。下表中的命令参数均传给本机安装的 `scripts/archmap.py`。

| 命令 | 返回 | 独立核对 |
| --- | --- | --- |
| `facts refresh --repo .` | `ok`，CBM 0.9.0，58 个输入文件，索引 `ec66743ee7ac43b5a552b796150594a2` | 快照绑定任务工作树和实际 Git HEAD |
| `facts locate --repo . --file scripts/worktask.py --symbol checkout_line_endings` | `ok`，索引 `640bfc7ab30e4687af5e4f5fe9e2c2b1` | 唯一结果在第 270–305 行，与 Python 语法树一致 |

两次调用的源码快照指纹同为 `sha256:2d690c7c1bcf25dfa8b9f7462e28467707025dbfe5818cd8f05c48c4b07c3a9b`。适配器在沙箱的 LocalAppData 中找不到引擎时，检查 Windows 用户安装位置，并验证固定版本的 SHA-256。临时索引使用工作区外的可写临时目录。Windows 的索引命令在一次性 CBM CLI 进程内执行，由 ArchMap 管理超时、取消和清理。

### Claude 对话

从新版 WinUI 右栏的「Claude 对话」发送两条消息。Claude 经 Guard 的只读入口读取本仓库地图，正确回答 A2 的标题「创建任务工作树」。第二条消息没有重复测试标记，Claude 从上一轮上下文准确复述标记。切换到清单再返回仍能看到两轮对话，点击「新对话」后记录清空。

### 业务方案、手工模块和模型设置

2026-11-27 在 Windows Release 窗口从「全图 → 提业务需求」发起售后列表需求。图上没有选中节点，清单里已有另一条测试草稿。确认前没有创建任务。界面展示使用流程和验收条件，技术分解默认折叠。提交反馈后旧方案的确认按钮禁用。新任务的交付记录只包含所确认的业务方案。

- 在「接口」中创建带 `orders.py:follow_up` 引用的模块后，地图保存了符号锚点。重新读取并运行 `anchors status`，模块及关联步骤均为 `verified`。在宿主机测试了目录联接、并发创建和重复编号。
- 首次打开的两个派工选择器分别显示 GPT-6.2 Astra / xhigh 和 Opus 5.5 / xhigh。分别改为 GPT-6.2 Sol / medium 和 Sonnet 5.5 / low 后，界面显示了两套不同的设置。确认过的实际子进程分别带有 `--model gpt-6.2-astra`、`model_reasoning_effort="xhigh"`，以及 `--model claude-opus-5-5 --effort xhigh`。Claude 模型列表和对话均通过 Guard。
- 自托管任务 `run-f7wba03k` 由 Codex 核对集成后端，Claude 实现业务方案界面并只读验收后端。验收通过并生成回执。地图核对、Windows Release 发布、38 项 Python 契约测试及 `tests/DispatchParameters.cs` 参数检查均通过。
- 第一次售后派工 `run-5j3cki6e` 生成的过滤代码通过了混合状态、顺序和空列表验证。但后端同时修改了属于设计角色的地图锚点，权限核对退回了任务。复测保留了原有权限检查。
- 修复后的自托管任务 `run-yhdz1f06` 由 Codex 实现地图写入归属，Claude 只读验收并返回 `Pass`。在 `tests/BusinessPlan.cs` 中验证了旧方案兼容、外置地图、自定义角色和文件匹配规则，以及确认前归属变化时拒绝执行。
- 售后复测 `run-lzj9lp_p` 中，Codex 交付列表过滤和测试，Claude 依据已确认方案更新地图，再只读验收并返回 `Pass`。独立运行的三个测试覆盖混合状态保序、全部已办结和空输入。四条样例按原顺序返回编号 2、4。通过 CBM 0.9.0 复查步骤、模块和函数锚点均为 `verified`，任务通过回执核对后已合入示例工程。
