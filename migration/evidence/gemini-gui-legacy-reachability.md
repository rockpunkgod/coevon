# Gemini 前端专项 · gui-legacy-reachability

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `12dc84d1-64aa-44ef-8d2e-6060e5e2eee9`，状态 SUCCESS，245.9 秒。

原始供应商事件流 SHA-256 为 `d742f3731c6546a800248958f83815f189b1741edd98c9813573c43aaf4057cb`。完成的工具只读了以下冻结材料：indexed-evidence.json, original-navigation.txt, original-workflows.txt, rust-window.txt。

| 审查资料 | SHA-256 |
| --- | --- |
| indexed-evidence.json | `a4d48e6bb6056d1b1411e3fcabcb98ac2b5ca48307ed6ce3ebd8c438ffe25413` |
| original-navigation.txt | `9efde090c6e594be97cdaa0c92307581e1cc69a1c7df4c776d9ca162d5cbf0dd` |
| original-workflows.txt | `5c6e20d48cecec4c95b2b6832e0cc0577ba0a00cc3eed67897db5936335c36d5` |
| rust-window.txt | `5e72f6f541c954e4e5fba720f0afef258bb28027ed6670c25c222236af55892f` |

## 供应商结论

**阶段复核声明**：仅限快照 indexed-evidence.json、original-navigation.txt、original-workflows.txt、rust-window.txt（`b18fd981` vs 未提交 `v31-rust`）；不宣称穷举或终审，不把历史 EXE 记到新端，不以零命中孤证缺失。

| 项（严重度） | 判定/入口 | 基线与新端证据 | 复现动作 |
|---|---|---|---|
| 1. 待答问题入历史（高） | 手填问答有不同入口；运行期回复未获证，日志只读 | 旧 `RunPanels.cs:42-66,111-120`；新 `views.rs:460`、`editors.rs:223,412`（手填）；`views.rs:1202-1214`（只读，`"回答"`0命中） | 查任务待答事件，测能否直接作答入史 |
| 2. 提案编辑批准（高） | 聊天提案与阶段验收为不同入口；地图差异提案改删审批未获证 | 旧 `RunPanels.cs:306-356,401-417,472-493`；新 `chat.rs:77,203,794`（`BusinessProposal`）、`views.rs:1172-1198`（人工通过/退回）；`"提案"`/`map_diff` 0命中 | 开含地图提案任务，测逐条改删并批准 |
| 3. 未归图函数分类（高） | 仅见差异状态（疑只读）；分类入口未获证 | 旧 `RunPanels.cs:708-723,784-817`（收进步骤/不属于流程）；新 `main.rs:83-84`（`TaskDiff`/`TaskStageDiff`）、`task_view.rs:212`（`changes`）；`classify`等0命中 | 工作树加未归图函数查差异，测归入或排除 |
| 4. 模块/代码/引脚查找与开代码（高） | 检索缺模块/代码/引脚、代码只读；仅工作树打开为不同入口 | 旧 `MapData.cs:512-531`、`MainWindow.xaml.cs:684-701,747-755`、`DetailsPane.cs:289,863-884`；新 `views.rs:521-540`（仅扫 `nodes` `id/title/what`，541截断）、`views.rs:465-518`（JSON只读）、`views.rs:846`（VS Code开工作树） | 搜“模块 引脚”；展 `code` 测跳定义/复制 |
| 5. Ctrl/Shift 跨节点选（中） | 流程已证实单选；全图与批量范围未获证 | 旧 `MainWindow.xaml.cs:455-473,761,768`、`GraphView.cs:507-533`；新 `views.rs:335-343`（`s.selected==Some(&id)`，`M::Select`）；`graph.rs`与 `Scope`(`main.rs:74`)未见 | 流程与全图按 Ctrl/Shift 点多节点测复选 |
| 6. 外部改图自动重读（中） | 未见监听，仅任务手动刷新；自动重读未获证 | 旧 `MainWindow.xaml.cs:194-213`（`FileSystemWatcher`）；新 `views.rs:811`（刷新）、`main.rs:89`（`ConfirmExternal`实现未见）；`watch` 0命中 | 开图时外部改写保存，观是否自动重读 |
| 7. MCP Agent 看板与分工（中） | 角色分配有不同入口；MCP 看板未获证，日志只读 | 旧 `AgentPane.cs:249-259,307-329,614-659`；新 `main.rs:77,555-568`（`review` `Message::Role` 写 `prefs.roles`）、`views.rs:808-820,1202-1214`、`task_view.rs:232`（只读 `v31.sqlite`）；`workspace_agents` 0命中 | 派工审查改分工测保存；启外部 MCP 查状态卡 |

**只读/CLI/未获证**：已证实只读含详情 JSON（`views.rs:515`）、任务日志（`views.rs:1202-1214`）及 `v31.sqlite`（`task_view.rs:232`）。快照缺 CLI 及 `editors.rs`/`chat.rs`/`graph.rs`/`host_actions.rs`/完整 `main.rs`，故是否仅 CLI 承载或另名实现均未获证。

