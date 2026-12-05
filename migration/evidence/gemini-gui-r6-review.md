# Gemini 前端专项 · gui-r6-review

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `d5552417-8cb6-4be1-9da6-dc670251db17`，状态 SUCCESS，256.0 秒。

原始供应商事件流 SHA-256 为 `5a4fb2260989f353d3ff646069937b7d8a2e5e312409a31fee9ba5fe63fcaf26`。完成的工具只读了以下冻结材料：integration.json, profile.json, raw-summary.json, shortcut-node.json, shortcuts.json, spec-performance.txt。

| 审查资料 | SHA-256 |
| --- | --- |
| integration.json | `355c363ca50b2676f135d36dbc1dffdff144163097cd5c3d1e8ccfd78f2f2440` |
| profile.json | `640edb05985d748cd33481d55566dc5065f2c11485a6adc8ba3527b27e4d7851` |
| raw-summary.json | `8bab2668aa10370de207bd4b2bc030e648d60ac66f646ebb560a90a4ce5a4b5f` |
| shortcut-node.json | `1f79db063c871a63af166c1324e4530e52d8a098ba71f2f50043bfca0493ed7a` |
| shortcuts.json | `5ce531f1b399993d5eec0822a5f009410d9b8921a6ce2d7b582b0d854418b931` |
| spec-performance.txt | `bd5662d9a4c946d117ea659dd1b7bdac03b027a92e43eaacc85222cca90fe50e` |

## 供应商结论

编辑校注：本轮提问误将 Alt+1…6 称为 D6。需求原文将当前区块的 Alt+1…6 和焦点规则归于 D3，D6 负责全图。键位随当前区块可用标签变化的行为须对照 D3 的“仅当前区块、不干扰文本输入”验证，现有材料不足以认定动态键位有误。以下保留供应商回答原文。

本次为 Gemini 持续独立前端评审（非整版终审），仅据目录内六份冻结证据判断；原始性能数据未附原文，仅给独立提取摘要 `raw-summary.json`，不可见项均不判通过。

**1. 1000点图性能：退回**
- **输入与更新**：`pan_zoom` 派发 2400 鼠标样本（2399 间隔，p50 4.039/p95 4.559/p99 4.692ms）；应用更新 760 次（74.38/s），间隔 p50 13.341/p95 15.769/p99 17.409ms，首样本达 680.245ms。`fold_and_select` 11 轮 646 次（55.31/s），间隔 p50 13.243、p95 22.03（摘要 21.81）、p99 263.986ms（摘要 260.15）。
- **呈现、CPU 与阈值**：`presentmon_exit=1` 且 `presentmon.log` 为空（`e3b0c442`），**零 GPU 呈现证据**，上述非 GPU 更新不能当呈现帧。CPU 单帧轻（平移 p95 2.982/p99 3.826ms，折叠 p95 2.018/p99 4.189ms）；空闲 10s CPU 0s、0 帧、RSS 212.2MiB；首次启动 5888ms 未分冷热。对照 `spec-performance.txt`，折叠 p95 超 60Hz（16.67ms）预算，全项未达 120Hz（8.33ms），混入 GameViewer 虚拟显卡，缺 100 点/真实大图、索引与长日志。

**2. D6 Alt+1~6 与焦点：证据不足**
- **已证范围**：`shortcuts.json` 仅证六分类夹具按两次 `Alt+1~6` 展开占位值并收起、UIA 折叠可用、`Alt+1` 落焦到 `配置·Alt+1`，及 `Tab/Tab/Shift+Tab` 在 `固定↔锚点·Alt+2` 往返。
- **夹具与实节点差别**：核对 `shortcut-node.json`，夹具满 6 类为配置1/锚点2/代码3/接口4/状态5/时序6；实节点仅测 `Alt+1` 与局部 Tab，且 **`Alt+1` 变为 `代码·Alt+1`**（两 `.cs` 文件），Tab 仍到 `锚点·Alt+2`，键位与顺序均随节点漂移，实节点未测 `Alt+2~6`。`Alt+2~6` 全无焦点证据，亦缺完整 Tab 链与视觉焦点环。

**3. 合入/撤回路径：证据不足**
- **状态前后**：`integration.json` 为合成交付 `run-SZvg7N`（`qa-target` 第 1 轮，`delivery.txt`）。合入前基线 `585045f0`、快照 `28413f16`、`#1~#5 accepted`，但顶栏显“无活动阶段记录”，见“提交并快进合入”“取消合入”。显式提交后仅自报快进至 `dbb6fcfd`、`clean=true` 与 `#6~#7 merged`。
- **缺口**：**撤回与取消合入零实测**；无独立 Git 核验（父提交、文件落地、worktree 清理、快照一致）；无合入后完整 UI 态（防重入/按钮态）；缺非快进冲突、脏树、快照失配及真实任务用例。

**待办（按严重度）**
1. **P0**：修通 PresentMon 采真实 GPU 呈现帧（排虚拟显卡、附原始 CSV），查折叠 p95 22.03/p99 263.986ms 与首帧 680ms 尖峰。
2. **P0**：补取消合入与撤回全路径，补独立 Git 及合入后完整 UI 校验。
3. **P1**：明确 D6 固定或动态键位，补实节点 `Alt+1~6`、全项焦点与焦点环；拆冷热启动剖析 5888ms。
4. **P2**：补 100 点/真实大图/索引长日志、异常合入阻断，核查“无活动阶段记录”与重复标签。

