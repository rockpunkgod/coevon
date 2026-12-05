# ArchMap v3.1 Windows 安装、迁移与回滚

本指南适用于 Windows x64 的独立 Rust 发行目录。用于对照的原版来自 main 的 `5f7d383a3dea6e05abf92ab6fd3e59377ef1ea36`，实施分支为 `feat/v3.1-rust-edition`。正式替换现有安装和合入 main 由用户批准。

## 并行安装并打开项目副本

1. 从发行包记录核对 ZIP 的 SHA-256。完整解压后使用包内的 `archmap-install.exe`，选择一个专供 Rust 版使用的目录。
2. 在独立 Git 工作区准备已有地图的副本。首次试用可以把桌面偏好和新任务目录指向单独的位置。
3. 打开地图。外置地图使用 `--map` 指向地图文件，`--repo` 指向本次确实要操作的代码仓库。一个仓库可以处于任意有名称的分支。

```powershell
.\archmap-install.exe --root D:\Program\ArchMap-Rust install
$manager = 'D:\Program\ArchMap-Rust\ArchMap Rust.exe'
& $manager verify
$env:ARCHMAP_DESKTOP_STATE = 'D:\ArchMap-Trial\settings\workspace.json'
$env:ARCHMAP_TASK_ROOT = 'D:\ArchMap-Trial\tasks'
& $manager launch --cli -- --map D:\ArchMap-Trial\demo\docs\arch-map.json --repo D:\ArchMap-Trial\demo open --select A1
```

`status` 显示当前和上一个版本。逐文件校验、开始菜单、更新与版本回滚的命令见[安装器说明](../packaging/windows/OFFLINE.md)。

窗口是 WinUI 3 原生程序，自带所需的 .NET 和 Windows App SDK，不用另外安装。`archmap-host.exe` 随窗口启动和退出。

点标题栏的项目名可以切换最近项目，或者选择地图文件。地图不在代码仓库里时，用“更多 → 指定代码仓库…”选择对应仓库，最近项目会记住这对路径。任务中心可查看原始旧任务的状态和历史，也可以在 Rust 任务中查看每阶段冻结的提示词、执行参数和活动记录。

## 数据与 Python 符号锚点

地图沿用 `docs/arch-map.json` 的业务编号、步骤、接口、关系和验收条件。首次打开旧项目时，客户端按地图的原路径读取兼容偏好，将新状态另存到 `%LOCALAPPDATA%\ArchMap-v31`，不写旧版数据目录。更换地图路径会产生另一份项目偏好。历史任务可从任务中心或 `archmap worktask inspect --task <目录>` 读取。历史批准记录保留其来源，新任务从本次用户确认冻结授权。请备份原地图、任务目录和偏好后再做正式迁移。

Python 的 CPython `token-v1` 结构指纹与 `rustpython-ast-v1` 分版本校验。需要延续旧指纹的地图，可在有原始 Git 历史和 Python 的开发工作区运行一次显式转换。运行 Rust 客户端和 CLI 本身不需要 Python。

```powershell
python migration/oracle/migrate_python_anchors.py --repo D:\ArchMap-Trial\demo --source D:\ArchMap-Trial\original.json --output D:\ArchMap-Trial\converted.json --exe D:\ArchMap-Trial\release\payload\archmap.exe
D:\ArchMap-Trial\release\payload\archmap.exe --map D:\ArchMap-Trial\converted.json --repo D:\ArchMap-Trial\demo anchors status
D:\ArchMap-Trial\release\payload\archmap.exe --map D:\ArchMap-Trial\converted.json --repo D:\ArchMap-Trial\demo check
```

输出必须是新文件。工具从固定基线取出旧算法并与当前源码比较，要求符号唯一、原签名及实现一致，而且原地图记录的关系仍相符。Rust 对候选副本逐条核验后才发布。遇到真实漂移或缺少事实时，人工检查对应步骤和源码，再决定取舍。保留输出中的源代码摘要和转换前后地图摘要。回退时打开原地图，原件及其旧指纹保持可读。

## 日常工作

- 在全图中选业务步骤或接口，追踪上下游并加入待办。可在右栏提出业务需求，让 Agent 列出目标、角色、地图动作、文件边界及验收条件。派工前可以逐项修改、取消或只勾选部分条目。
- 右栏可切换问答、技术计划或业务需求、模型和推理强度。输入 `@文件` 引用项目内的文件，路径有空格时使用 `@"目录/文件 名"`。发送前查看正文范围和模型服务。用户可停止输出并保留已记录成果。
- 在任务中心查看每阶段的文件、差异、交付说明和必需测试。工作树按任务隔离。不同任务行可分别启动；有交集的业务步骤或文件在确认前显示冲突。退回时填写原因，可在新一轮选择另一执行者。
- 合入前核对分支、原 HEAD、验收快照和文件，再填写说明并显式确认。同内容的手工提交可在任务工作树完成后回到任务中心核对。外置地图另列原件位置和差异，需要单独勾选。地图单独更新会把旧字节备份至该任务目录，Git 保持原有提交。
- 查询条目、符号及任务可使用 `archmap where A1`、`archmap facts locate --symbol 函数名`、`archmap worktask board`。在已打包的发行物中，固定 CBM 与 CLI 一起安装。用 `archmap build --html` 导出离线分享页面。
- “外部台账”可复制项目任务摘要、手工登记 Dashi 或 JARVIS/Dots 的任务编号或链接，或导入本任务的引用 JSON。CLI 对应 `worktask export`、`worktask link` 和 `worktask import`。导入只接收同一任务、基线和地图版本的引用，实际验收、分支和合入状态由本地任务台账提供。
- Claude Code 的授权、模型目录和执行服从现有 Claude Proxy Guard。Antigravity 按用户决定独立联网。可选的工作树读写与材料审阅分别由适配器核实。Gemini 4 Neon 的材料审阅只接收明确列出的上下文。最终独立验收使用 Antigravity 的 `claude-opus-5-5-high`。

## MCP 客户端入口

在客户端的 stdio 服务器配置中使用安装后实际版本的原生 CLI。下面的示例将普通只读会话绑定到复制的 `demo` 项目。桌面派工会自动生成该次任务的路径和权限；全局手写配置适合独立浏览。演练时保留现有 Claude Guard 和 MCP 配置，先在项目范围使用新入口。

```json
{
  "mcpServers": {
    "archmap": {
      "command": "D:/Program/ArchMap-Rust/releases/3.1.0/archmap.exe",
      "args": ["--map", "D:/ArchMap-Trial/demo/docs/arch-map.json", "--repo", "D:/ArchMap-Trial/demo", "mcp", "--agent", "Codex", "--read-only"]
    }
  }
}
```

发布根目录中的 `active.json` 和管理器 `status` 指明实际版本 ID。调整配置后重启该客户端会话以重新执行 MCP 握手。

## 回退

退出预览窗口，从原有安装重新打开备份的旧地图。Rust 已安装多个版本时可使用 `& $manager rollback` 切回前一个已校验版本。单独更新的外置地图会留下 `external-before-*.json`。恢复前对照目标文件现有内容、备份摘要及其后发生的修改。Git 中已确认的快进按项目的正常审阅流程处理，安装器的版本回滚只切换程序。
