# 事实层验收

| 规格项 | 可复验的结果 |
| --- | --- |
| RepoContext、内容与范围 | 同一 Git 提交分别用主工作树和 detached 工作树查询。原程序和 Rust 在相同原始字节上得到相同内容指纹。范围内的普通日志和范围外源码保持指纹稳定，修改选定源码只改变对应工作树的指纹。普通非 Git 工程返回空 commit。 [Git 对照](../../tests/migration/evidence/facts-contract.json) · [非 Git 与构建上下文](../../tests/migration/evidence/cli-bindings.json) |
| SDK 身份、快照过期 | 命令要求同时给出编译数据库与 driver。分别替换其中一个文件会得到新的 SDK 和工作区指纹。针对旧 index 的查询返回 SOURCE_CHANGED，跨 index 提交旧快照返回 INDEX_STALE。 [实测](../../tests/migration/evidence/cli-bindings.json) · [保留 index 的用例](../../crates/archmap-infra/tests/facts_build_context.rs) |
| 符号、图与覆盖 | 同名查询返回两个候选及 partial/AMBIGUOUS。覆盖不足返回 partial/INCOMPLETE_COVERAGE，指定 Python 文件经完整源码解析后可以报告 NOT_FOUND。调用边由固定 CBM 的图查询取得；达到上限时明确 truncated。快照含不可读路径、文件数及引擎返回的跳过/排除信息。 [差分用例和命令](../oracle/facts_contract.py) · [C 语言符号、调用和双工作树](../oracle/fact_worktrees.py) |
| 外部引擎 | 校验 Windows amd64 CBM 0.9.0 的 SHA-256，以私有缓存和结构化参数调用 index_repository、index_status 及 query_graph。该版本的 CLI 对 check_index_coverage 返回 unknown tool，适配器标注 partial。取消或超时会终止并回收当前请求，错误输出只保留允许的诊断类别。 [进程与快照实现](../../crates/archmap-infra/src/facts.rs) · [真实索引耗时记录](index-latency-windows.json) |
| 编译器事实 | 真实 CubeMX 工程的目标翻译单元由可信 ARM GCC 与 clangd 验证。原程序和 Rust 都得到 33 个符号、一次定义查询、零缺失头文件。报告注明 Cortex-M3 目标、驱动版本与 TU 范围。 [原始记录](../../tests/migration/evidence/windows-clangd.json) |
| 验收工作树 | 任务宿主独立比对提交、Git index、工作树与已授权文件，核实全工作树改动。事实查询按选定源码范围及排除项生成事实快照。 [三项目宿主验收记录](../../tests/migration/evidence/project-runs.json) |
