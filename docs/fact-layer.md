# Arch Map：事实层接口与执行验收规范 v1

状态：设计定稿候选（2026-11-26）；仅规格，尚未实现。
关联：[schema 2 锚点与漂移规范](schema2-anchors.md)。
原则：复用代码事实，自己掌握架构语义，执行链路保持简单。

## 1. 边界与实现优先级

事实层是 scripts/ 下的 Python 薄适配器，archmap.py 调用它，WinUI 继续经 archmap.py export / CLI 取结构化结果。不得让 UI、地图 schema 或 TeamRun 直接依赖第三方数据库、MCP 工具名或内部符号 ID。不引入新的服务端、图数据库服务、Node 运行时或 Agent 工作流框架。

- P0：首个默认候选 Codebase-Memory（CBM），仅 CLI 单次调用；本机 SQLite 缓存，固定经验证的二进制版本。不 Fork，不访问 SQLite 内部表，不装 MCP/hook、不启动常驻 daemon。
- P1：C/C++ 嵌入式通过 clangd + 真实编译数据库增强。继续使用现有 archscan.py / archimport.py 提取领域语义。
- P1：逐步替换 archcode.py 通用正则解析。旧解析器只能作为显式标记、能力受限的兼容后备。
- CGC / SCIP 仅为可替换扩展候选；暂不部署。GitNexus、TAKT 仅参考设计，不引入依赖。自动架构草稿 P2。
- 不建设通用代码分析器、通用 Agent IDE 或自己的图数据库。

## 2. 接口定义

以下 Python 类型签名是契约，非已实现代码。由 scripts/facts/ 提供统一接口；CBM 适配器仅负责把第三方输出转换成此契约。

```python
class FactProvider(Protocol):
    def capabilities(self) -> Capabilities: ...
    def refresh(self, ctx: RepoContext) -> Result[Snapshot]: ...
    def locate(self, snapshot: Snapshot, query: SymbolQuery) -> Result[list[Symbol]]: ...
    def symbols_in_file(self, snapshot: Snapshot, file: str) -> Result[list[Symbol]]: ...
    def callers(self, snapshot: Snapshot, symbol: SymbolRef) -> Result[list[Relation]]: ...
    def callees(self, snapshot: Snapshot, symbol: SymbolRef) -> Result[list[Relation]]: ...
    def impact(self, snapshot: Snapshot, symbol: SymbolRef,
               direction: Direction = "up", depth: int = 3,
               limit: int = 200) -> Result[ImpactGraph]: ...
```

locate 是底层 where；原 coevon where / impact 仍是业务步骤/接口查询，不改变含义。所有路径相对实际 Git 根目录；无 Git 项目可浏览（commit = null），不能进入 worktree 派工流程。引用查询和跨仓库能力不是 P0 强制实现；需要时兼容扩展。

### 请求与数据对象

| 对象 | 必须支持的内容 |
| --- | --- |
| RepoContext | repo_path（绝对、规范化的实际工作区）、root（相对源码范围，默认 .）、commit（请求时 HEAD，非 Git 可为 null）、可选 build_context（编译数据库及工具链身份） |
| Snapshot | repo_path、root、commit、worktree_fingerprint、index_id（本次已发布索引的适配器标识）、engine、engine_version、索引时间、coverage、可选 build_context_fingerprint |
| SymbolQuery | symbol（全名优先，可按裸名找候选）、可选 file、language、kind、signature_hash |
| SymbolRef | file、qualified_name、kind、language、可选 signature_hash；provider_id 仅在本快照内有效 |
| Symbol | SymbolRef + range（start_line/end_line，1-based inclusive，可选列，未知位置不填）、signature_hash/body_hash/hash_version（可为空）、evidence |
| Relation | from/to（SymbolRef 或明确 unresolved 目标）、kind（calls/references 等）、evidence（compiler/graph/adapter/manual）、certainty（resolved/inferred/unknown/unverified）、可选来源文件、行号、说明 |
| ImpactGraph | seeds、symbols、relations、direction、depth、truncated；只表示指定代码关系的可达范围，不保证运行时或业务影响的完备性 |
| Capabilities | API/引擎版本、支持语言、支持操作、指纹能力、编译上下文能力、覆盖报告能力；不支持显式返回，不伪造结果 |

direction 为 up/down/both。depth 正整数，默认 3；limit 默认 200（可调，超出返回 truncated）；访问集合防止环导致无限遍历；无精确符号时返回多个候选，不擅自选第一个。返回应按稳定路径和符号身份排序。调用者/被调用者仅一跳，impact 是有界多跳；不能将普通文本命中当作已解析调用。

Rust 适配器核对显式的 `child::function()` 和 `child::Type::method()`。只补标准文件布局下能对应到唯一子模块、定义和行号的直接调用。对特型实现、别名、重定向模块、条件定义和动态分派不补边。补回的关系带有 `evidence=adapter`、`via=rust_module`、调用方文件和首个调用行，仍属静态推断。已保存的关系指纹不包含这类新增边。

只有跨语言名称匹配（`cross_language`）、将同名 Rust 宏看成函数（`rust_macro`）或将方法看成独立函数（`rust_method`）时，对应关系标为 `certainty=unverified`。查询优先返回有依据的调用。待核实项保留在事实结果和函数详情里，不继续展开，不计入首图可达性和调用数。通过 `preview --summary` 可查看各函数的截断、未解析和未核实数量以及示例。

### 返回、错误和版本

```json
{
  "api_version": 1,
  "status": "ok",
  "snapshot": {
    "repo_path": "D:/worktrees/answer-task-42",
    "root": ".",
    "commit": "<HEAD SHA>",
    "worktree_fingerprint": "sha256:<digest>",
    "index_id": "<published index token>",
    "engine": "cbm",
    "engine_version": "<pinned version>",
    "indexed_at": "<ISO-8601 UTC>",
    "coverage": "partial"
  },
  "data": [],
  "warnings": ["仅为格式示例：覆盖不足不代表符号不存在"],
  "error": null
}
```

status: ok / partial / error。coverage: complete（仅所声明范围与操作、并有证据支持）/ partial / unknown；无范围缺口记录不等于语义完备。失败仍回显请求的 repo_path/commit，但不能捏造已验证 snapshot；snapshot 可以为 null。error 为 {code, message, retryable}，保留可诊断的 stderr 摘要（脱敏，不在日志中写凭据）。

标准错误：INVALID_ARGUMENT、ENGINE_UNAVAILABLE、UNSUPPORTED、INDEX_NOT_READY、INDEX_STALE、WORKSPACE_MISMATCH、SOURCE_CHANGED、INCOMPLETE_COVERAGE、AMBIGUOUS、NOT_FOUND、TIMEOUT、ENGINE_ERROR。空结果不等于未找到定义：只有索引新鲜、覆盖足够并直接复核源码后才可报告 NOT_FOUND/missing；歧义要带候选，覆盖不足用 partial/unverified。可用缓存不能覆盖已知失败。界面允许带原因降级浏览；正式验收不能将 stale/unverified 说成通过。

api_version=1 为 Arch Map 自己的接口版本，与地图 schema=2 独立。兼容增加字段无需升主版本，破坏性变化必须升级；忽略未知可选字段、拒绝未知必需枚举值。引擎版本与 normalizer 版本显式记录；升级先跑契约测试，不自动切换引擎或升级依赖。

## 3. 索引身份与新鲜度（P0 必须）

repo_path 必须是当前实际工作区（而不是 origin URL、仓库名或主 worktree）；同仓库的两个 worktree 可能有相同 HEAD，也可能存在不同未提交内容，因此 repo_path + commit 仍不充分。

worktree_fingerprint 使用可重现的内容快照：对排序后的受分析源文件、必要配置及其实际文件内容/缺失状态计算 SHA-256；包括 tracked 文件、未忽略的 untracked 文件与实际使用的生成配置（例如 compile_commands.json），考虑构建上下文身份；忽略 .git、索引输出和普通构建缓存。哈希基于原始内容，不使用 mtime 代替内容。明确记录范围、忽略规则及未覆盖目录；外部依赖和无法读取的输入要标注，不能声称全覆盖。编译配置身份独立计入 build_context_fingerprint。索引与 hash 不因普通显示或日志输出改变。

刷新流程：

1. 解析并验证实际 repo_path、root、HEAD 与文件快照；查询前核对请求上下文。
2. 该快照无已验证索引时显式刷新引擎；确认成功结束、项目身份及必要覆盖范围，再核对 HEAD 和内容指纹是否仍相同。发生变化则返回 SOURCE_CHANGED，重新刷新；禁止把旧索引贴上新 SHA。
3. Adapter 为成功索引记录对应快照标识，所有查询必须显式绑定该索引、路径和项目；若引擎无法固定版本，则查询前后验证，串行化同项目索引和查询。一次 build/check/export 可复用同一快照，避免每个锚点重建索引。
4. 任务验收前停止写入 Agent，重新计算任务快照、显式 refresh；所有事实和漂移结果必须对应任务路径和此快照。验收过程中有变化就重新检查；合入前再核对同一待合入内容。
5. 主工作区与任务工作区索引严格隔离。默认可通过规范化绝对路径到项目 ID 的映射实现；如果不能可靠辨认项目或出现名称冲突，使用每个 worktree 独立的 CBM_CACHE_DIR（实际支持需在固定版本验证），不得猜测或回退主项目。缓存目录在工作区外，不纳入 Git；任务失败可保留索引和工作区供排查，清理只针对已确认的任务目录和缓存。

CLI 模式不注册自动 watcher，因此不能依赖后台监听保证新鲜度。用户浏览可以按快照复用缓存，涉及确认或验收必须按上述规则验证。源码发生变化时显示状态，而不是刷新 UI 就宣称已重新索引。

## 4. CBM CLI 适配（P0）

使用经验证的 CBM Windows amd64 二进制，绝对路径启动，参数数组传递而非拼 shell 命令；独立超时与取消、UTF-8 结构化 JSON stdout、stderr 分离、检查退出码与 JSON 业务错误。锁定版本并记录本机可执行文件的来源与校验值。CLI 升级只调整适配器。

官方当前文档示例（实际选定版本用 cli --help / cli <tool> --help 核验）：

```text
codebase-memory-mcp cli index_repository --repo-path <absolute-path>
codebase-memory-mcp cli list_projects --format json
codebase-memory-mcp cli search_graph --project <exact-project-id> --label Function --format json
codebase-memory-mcp cli trace_path --project <exact-project-id> --function-name <qualified-name> --direction both --format json
```

使用 index_status 与 check_index_coverage（所固定版本支持时）检查索引；locate/symbols_in_file 用 search_graph/get_file_outline 等，callers/callees/impact 用 trace_path 或经验证的只读图查询。具体输出字段与参数映射由 adapter 契约测试锁定，不把上游工具名泄漏给 UI。上游返回格式或能力不符即报错。符号指纹由安全的已有语言 tokenizer/parser 生成，不从图谱 ID 推断。

验证 CBM 不对源码仓库写入图谱共享产物、hook、配置等；若选定版本默认写入 .codebase-memory/graph.db.zst 等，须使用该版本支持的禁用/隔离方式，否则暂不作为通过验收的默认实现。不为方便而安装全局 Agent 集成。

参考：[CBM 官方仓库/CLI](https://github.com/DeusData/codebase-memory-mcp#cli-mode)；[配置](https://github.com/DeusData/codebase-memory-mcp/blob/main/docs/CONFIGURATION.md)。

## 5. 嵌入式 clangd（P1）

- 在任务工作区按真实目标和构建配置生成编译数据库，CMake 可用 -DCMAKE_EXPORT_COMPILE_COMMANDS=ON；Make 工程用可用的编译命令捕获工具或构建系统支持方式。CubeMX .ioc 仍由领域适配器读取。
- 使用实际工具链绝对路径，传入 --compile-commands-dir=<目录>，并以 --query-driver 明确白名单可信的 arm-none-eabi-gcc.exe / arm-none-eabi-g++.exe（按实际路径选择，绝不通配所有程序）；编译数据库中的实际 driver 必须匹配，clangd 会执行这个可信编译器查询头文件和目标。禁止直接执行未审核的仓库内 driver。
- 编译数据库中 directory/file/include/宏/target 与当前 worktree 对齐，不能直接引用主工作区源码路径；复制构建数据库不等于有效配置。生成头文件与 HAL/CMSIS 头文件必须真实可读。
- 以 clangd --check 与 LSP 查询验证选定实际翻译单元，检查使用了真实编译命令而非 fallback，HAL/CMSIS/标准头文件零缺失错误；记录目标、TU 范围、诊断和工具链版本。其他编译诊断需如实记录，不能因此宣称全固件可编译。
- 仅编译器实际解析的关系标 compiler；函数指针、弱符号回调、中断向量、动态分派、宏或不同编译条件的关系仍可能不完整，以 adapter/manual 补充并注明确定性；配置不足降级 graph/unknown，不伪造 compiler 关系。

参考：[clangd 系统头文件与 query-driver](https://clangd.llvm.org/guides/system-headers)。

## 6. AgentRunner 与 worktree 验收（P1）

保留 TeamRun 分工、交付单、Claude 只读验收和现有 Proxy Guard、安全参数。每个任务一个独立 Git worktree，Codex 实现 → Claude 前端/地图 → Claude 只读验收 → 必要时退回。单任务串行运行角色，避免一个工作区中并发写入；不另接 TAKT。执行器代码仍在 win/Model/AgentRunner.cs，Python 事实层通过任务路径提供查询。

- 派工前执行 git status --porcelain=v1 -z --untracked-files=all；非空（含 staged、unstaged、非忽略 untracked）拒绝派工，请用户提交或 stash；不自动 stash、commit、reset 或快照主工作区。非 Git/合并冲突状态同样不派工。记录 base SHA、实际任务路径与任务编号。
- 任务从 base 创建独立 worktree；现有 guard、sandbox、文件权限应绑定任务路径而不是主工作区。若地图位于源码外，只读引用原件或使用任务专属副本；未经确认不写主工作区或外部原地图。
- 每阶段记录开始/结束 HEAD、index 和实际工作文件的内容身份（路径及哈希，而非 mtime），用 Git 差异核对提交及工作区。检查 git diff --name-status -z -M BASE HEAD、git diff --cached --name-status -z -M HEAD、git diff --name-status -z -M 和 git ls-files --others --exclude-standard -z；独立检查 staged/unstaged，识别新增、删除、修改、rename 的两端与 untracked。各阶段对比其自身基线，避免把 Codex 改动归给 Claude。任务整体还需核对 base 到最终内容的净变化。拒绝或显式报告检测失败，不把空结果当作无改动。
- 若 Agent 自行提交，仍需对比阶段 commit/tree；任务取消、失败、越界或冲突则保留成果与交付记录。默认审查阶段及最终净变化，不能承诺检测任意瞬时写入后又完全恢复的行为；不开发文件审计守护进程。
- 保留用户对提交/合入的决定权：原规则未授权时只记录、不提交。最终验收通过后，若获准合入，先检查主工作区仍干净、HEAD 仍为 base；否则保留任务并要求解决冲突，不自动覆盖、重置或强制合并。实际合入后再验证地图对应源码。任务 worktree 仅在完成交付或用户明确放弃后清理，不强制删除未提交成果。

## 7. 最小实施与验收顺序

| 优先级 | 开发项 | 通过标准 |
| --- | --- | --- |
| P0 | FactProvider + CBM CLI | 真实 Windows 仓库，查符号、文件符号、上下游及有界影响；错误、超时、歧义、覆盖状态明确；不常驻服务 |
| P0 | 锚点与漂移 | 见 schema2-anchors.md；旧地图兼容，身份与候选准确，纯格式化不误报 |
| P0 | 快照绑定 | 两个同 HEAD worktree、未提交修改、重复项目名、索引失败、索引期间改动均不串用旧事实 |
| P1 | 通用解析迁移 | 现有 check/build/export/where/impact/touched/record 回归，不损失领域适配能力 |
| P1 | Worktree 执行 | 脏主工作区拒绝；自提交、未跟踪文件、删除和重命名可检测；阶段权限审查；验收查的是任务索引；取消保留成果 |
| P1 | clangd 适配 | 真实 CubeMX ARM 固件，选定 TU 零头文件缺失错误；真实编译上下文；动态关系明确标注 |
| P2 | 架构草稿 | 只生成待审核的语义草稿，不自动覆盖已有地图 |

P0 先用 Answer Agent 或 Arch Map 自身做闭环验证，不必同时接多个引擎；P1 增加一个真实 STM32/CubeMX 工程。记录固定版本、命令、输出、覆盖范围、索引耗时/查询延迟/磁盘占用，以及未做的实测；不预设无法验证的性能承诺。
