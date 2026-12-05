# Gemini 前端专项 · gui-rc1-maps

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `a9f6a402-dbba-43b8-8c40-5ce05ca42f90`，状态 SUCCESS，332.9 秒。

原始供应商事件流 SHA-256 为 `4ce9c4e651bc6ad7e66f6e1c75558bc577b6614e55b05c4e1bea73e06e75f8d5`。完成的工具只读了以下冻结材料：external-applied-confirmation.png, external-applied-result.png, external-applied-run.json, external-refused-result.png, external-refused-run.json, scope.json。

| 审查资料 | SHA-256 |
| --- | --- |
| external-applied-confirmation.png | `5507f4ab6c4c00694f6f918a7bc764c8bdc829786832502684c4d8be989187a0` |
| external-applied-result.png | `717dcea0367875e00483a8394aecf59abdeb61980ae2bf960c23709870dfda88` |
| external-applied-run.json | `0f6beaa1d66b7da8314fb1d120acbe8fae3e3572545525bf3d538430d0f81e9b` |
| external-refused-result.png | `f555603896e28c68d9b70f8b4904827392ceea711abe0b8cc3d76ab7c6993501` |
| external-refused-run.json | `653507544dfe5c8673990567c3e064b16863e4e8aee9b0d66141f92873d4d423` |
| scope.json | `e9587595a6020946224dfca6066f2a0001476a10e4e1fd28d4bdd2799e240a47` |

## 供应商结论

当前EXE(d84628d)D7/D8外置地图确认通过，仅判此子场景不代整版放行。
UI像素：确认图见qa-target、0变动、外置地图单独确认、差异(交付→外置交付已验收)、勾选已审阅并同意更新此外置地图、应用已确认的地图更新/取消合入；应用图见更新备份、只读终态“外置地图已应用，Git HEAD 保持原提交”、无写按钮；拒绝图红字回显“合入已拒绝/确认后原地图已变化，请重新审阅”、审阅已验收的合入内容。
隔离Git/文件读取：初始/已验指纹f32029e/497d7ac，应用写后者备前者；并发外改留31ad7e8；两Git引用不变(应用bb9ebea/拒绝1fbf5e7)。
未获证：取消与禁提交仅JSON断言无像素；fixture且0变动，内置任务自动验收与普通源码快进另需样本。

