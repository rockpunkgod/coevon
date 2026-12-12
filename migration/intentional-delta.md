# v3.1 的有意行为变更

| 范围 | 旧行为与 v3.1 行为 | 可复查证据 |
| --- | --- | --- |
| Windows 界面 | 原安装使用 WinUI 3。11-29 曾选择 egui/eframe。11-30 用户要求使用真正的 Windows 原生界面，窗口改回 WinUI 3，派工、任务和对话规则只保留在 Rust 宿主里。 | [桌面技术决定](../crates/archmap-host/WINDOWS-POC.md) |
| 工具入口 | Rust 构建中的桌面、CLI 和安装管理器独立运行。静态 HTML 的命令示例调用原生 CLI，模板槽只替换一次，地图中的 HTML 特殊字符及槽位字面量按文本处理。 | [浏览器对照](evidence/offline-browser.json) |
| 命令兼容 | 原 CLI 的 34 个顶层命令在原生程序均可用。原 `open --qt` 迁移到 `open`，离线页面保留 `build --html` 和 `open --web`。原工作任务脚本的 `event`、`agent-event` 由任务宿主写入对应来源的事件，外部自报通过 MCP 记录。 | [两份命令帮助和临时项目实测](../tests/migration/evidence/cli-inventory.json) · [对照程序](oracle/cli_inventory.py) |
| MCP 与构建身份 | `mcp-config` 生成现有客户端使用的 stdio JSON，固定原生程序、地图、工作区和活动账目录。事实查询的编译数据库与 driver 成对绑定，两个文件的内容均进入快照；无 Git 源码目录使用文件内容与所选范围追踪变化。 | [启动配置与 CBM 差分](../tests/migration/evidence/cli-bindings.json) · [旧快照拒绝用例](../crates/archmap-infra/tests/facts_build_context.rs) |
| Windows 安装 | 原版 install-app 需要发布 .NET 并更新运行目录。Rust 包在独立目录安装，用版本指针切换和回滚，开始菜单入口名为 ArchMap Rust。跨程序同名快捷方式会保留。 | [安装入口演练](../tests/migration/evidence/windows-entrypoints.json) |
| C# 回归脚本 | `BusinessPlan.cs` 和 `DispatchParameters.cs` 测的是 C# 里的方案、派工和执行代码，这些代码已经删除，所以脚本一起移除。Rust 测试接替检查方案归属和写入边界、独立验收与退回、客户端参数和权限、Proxy Guard、Gemini 参数与模型识别、偏好隔离。窗口如何读取和使用宿主数据，由真实宿主测试和真实窗口测试检查。 | [方案与派工](../crates/archmap-host/src/dispatch.rs) · [执行客户端](../crates/archmap-infra/src/agents/mod.rs) · [宿主接口](../crates/archmap-host/tests/protocol.rs) |
| 旧安装命令 | 原 `python scripts/archmap.py install-app` 会强制结束旧程序，再把编译结果写进它的目录。v3.1 窗口不能单独运行，这样做会损坏旧安装。现在这个命令只说明如何使用成套安装包，不改动任何文件。 | [安装说明](../packaging/windows/OFFLINE.md) |
| 偏好和清单 | 在旧数据目录按 map path 读取原有 SHA-1 键，另存 Rust 工作区文件和窗口数据，不写旧目录。跨多个编号的一条清单仍为一条。旧批准备注可查看，实际派工以本次确认和当前快照为准。 | [旧程序写入及新程序回读](evidence/legacy-preferences.json) |
| 任务与审批 | 每次接力保留人工原因、冻结阵容和新 attempt。宿主分别记录实际文件改动、自报内容和验收。必需测试的命令、报告或快照变化后重新核对。归属越界、缺少证据和不满足隔离约束的执行器在相应入口给出原因。 | [三项目宿主场景](../tests/migration/evidence/project-runs.json) |
| 合入 | 合入使用用户看到的分支、文件和提交说明。手工提交须匹配已验收的 Git 树和原始文件字节。Git 过滤器导致实际字节漂移时先说明原因，已提交未合入、已合入及复核告警分别记录。 | [合入实现与检查](../crates/archmap-runtime/src/run_host/integrate.rs) |
| Python 锚点 | RustPython 的结构指纹使用自身的显式版本。显式转换先用冻结的 CPython 原算法核对源码、保存原件并核对调用关系，再由 Rust 复核所有候选锚点。 | [指纹对照程序](../tests/migration/python_fingerprint_oracle.py) |
| 外部模型 | Claude Code 的授权、查询和运行使用既有 Proxy Guard。2026-11-29 用户明确 Antigravity 可独立连接。网络路线和工作树权限分别核验。实际模型调用与目录查询分别记账。 | [客户端预检和用户决定](../tests/migration/evidence/antigravity-guard-preflight.json) |
| C/C++ 代码读法 | 原生词法器把返回 struct、union 或 enum（按值或指针）的函数按函数名定位，包括带 `static const` 或 `__rcu`、`__net_init`、`__percpu`、`__user`、`__iomem` 注解的函数头。此改动用于 check、touched、模块编辑、where/impact 的模块关联、CubeMX 导入的锚点查找，以及默认 scan 和 draft。在 net/ipv4，新增 300 个函数名、移除 299 个类型名，其中 292 行更名、7 行原型退出识别。check 拒绝的参照函数由 300/3241 降为 0/3241。Python CLI 桥接原生 where/impact 时可以显示这些函数体内的模块关联。纯 Python 的 check 仍会拒绝这些引用。scan --legacy-output、archcode.py 和 archscan.py 保留原命名。 | [词法器测试 c_tag_return_types_and_address_space_annotations](../crates/archmap-infra/src/source_code.rs) |
| C 调用与函数指针 | 原生索引在已链接的函数体内补记直接调用，查询结果以 `adapter` 标注证据。函数指针交接另存为 `hands_off`，用于函数下钻和步骤说明。首图沿用原调用关系选步、分段和排列锚点。Linux 的导出符号可在说明中指出导出宏。旧版扫描沿用原输出。 | [合成 C/C++ 夹具](../crates/archmap-infra/src/facts/handoffs/tests.rs) |

同一份外置地图可以绑定到不同 checkout。Rust 的待办、角色状态、任务台账、冲突预检、覆盖视图和提案审批都按实际代码工作区分开。旧版 SQLite 继续使用原数据库路径，每条事件内的 workspace 决定其归属。
