# Gemini 前端专项 · gui-r9-terminal

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `47027a2c-613c-4499-9909-d3f0dafe8d5d`，状态 SUCCESS，241.9 秒。

原始供应商事件流 SHA-256 为 `19850a010c8d979db422855bfad821578598f3998cd6c8bfb6b11dd742eb30d3`。完成的工具只读了以下冻结材料：merged.json, merged.png, old-failure.json, preferences.json, preferences.png, refused.json, refused.png。

| 审查资料 | SHA-256 |
| --- | --- |
| git-checks.txt | `b9b467a253586dc84417a21fa66a135b2b48a84da1f6853176b961cb78118a8d` |
| merged.json | `30ca029ff927b3d81e9042fb546a17dc8c8ab47aad898ec30f2ce021a21b0f84` |
| merged.png | `b05c3a6990fa34d9d3aa0c015842043c404db4e9b298559d96cb64ce1d1ba5d2` |
| old-failure.json | `e9f6c68e96241ec920424a8c8f654089c69b6c31d975971b294cd9ca85f5c437` |
| preferences-checks.txt | `228ed6a8f7756c3ccf26a6f44580649b5837a9bfee0877122a3ed871187e3037` |
| preferences.json | `8f9f7df822404b9fb1b34b73f4bcafb5bf54de8c2c130d9c2bf66b04e2c08bb8` |
| preferences.png | `4276388dd8e8cde4eb3818be500859e8fde9f96b741b2635330de58b516f04f5` |
| refused.json | `1717dd7b39c841d1f34dcef608931784b24a6ecd510fed211302b9ab22583772` |
| refused.png | `5f3e455d07a757ed3ea14b26d82234dc78efc003b3bb435788569556746a6a92` |

## 供应商结论

（注：按仅读本目录且禁 shell 约束，无法获知两份未命名复现脚本文件名，以下严格基于三图与四份 JSON 复核。）

① **旧偏好迁移与提供商隔离：部分通过**
R8 old-failure.json（`49ede7b6...`）中 Codex/Claude 跌回默认 `gpt-6.2-astra`/`claude-opus-5-5`（`xhigh`）；R9 preferences.json（`270f870d...`）三家均恢复旧值（`fixture-gemini/high`、`fixture-codex/medium`、`fixture-claude/low`）且重启保持。真窗 preferences.png 见“旧版迁移实窗”、`fixture-gemini`/`high` 及草稿“change / 旧版业务草稿”，旧文件 `recent.json`（`707bb6da...`）与 `1de87ca866b9615c.json`（`a147d7e8...`）前后哈希一致。界面未点击“只读发送”且均为 `fixture-*`，未见真实提供商触发，但缺无外部调用日志及 Codex/Claude 截图。

② **合入终态与防重入边界：部分通过**
merged.png 顶部见“run-ckksFW 已快进合入 4f499b4a11a0549dd17b31b31e7fe7b6ce547a55”，详情转为“已合入”，原合入/核验/启动动作已移除（merged.json `residual_actions: []`），`reopen persisted terminal` 通过。真实 Git 由 `0cf99120...` 快进至 `4f499b4a...`（`fast_forward/clean: true`），落盘 `Synthetic GUI integration delivery\n`。但仅证 GUI 去按钮（重进缺截图），**后端/TaskHost API 直接重入边界**无测试覆盖。

③ **分支前进拒绝与保留：部分通过**
refused.json 示确认后 `qa-target` 由 `fa4ce8e1...` 前进至 `8ef0d74d...` 时被拒，`after` 与 `task_head` 均未篡改；真窗 refused.png 见“#7 · 2026-11-29T13:20:11.783Z · 第 1 轮 · Git · merge_refused · host /”且未误入“已合入”。但原目标文件与 task 原文保留仅以 `independent_file_preserved/delivery_preserved: true` 布尔值声明，缺正文或哈希实证，且实窗缺顶部拒绝原因提示。

