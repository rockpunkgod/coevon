# Gemini 前端专项 · gui-rc2-sidebar

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `d3da9891-3ff9-44a8-9707-2a6374d8795a`，状态 SUCCESS，2670.5 秒。

原始供应商事件流 SHA-256 为 `92303f9997e86352273eb1788f2ff6f7d492a793d8c484cf48c1d8e2ba5d9ee6`。完成的工具只读了以下冻结材料：chat-commands-quoted-mention.png, chat-commands-run.json, history-diff-run.json, narrow-focus-properties-760.png, narrow-focus-run.json, scope.json, splitter-resized.png, splitter-run.json。

| 审查资料 | SHA-256 |
| --- | --- |
| chat-commands-quoted-mention.png | `ad2da4bf1324606cab0e25d649626672b83da68bc92f2859f8825aff83ef0d69` |
| chat-commands-run.json | `2c30fd2b8bf3c4319bfb4a5f2bd61a8ce9ebecac356434c5586b9a3a8500a786` |
| history-diff-run.json | `1a3f2a62810a3d89bdd7376bb9b73ea6330f1432bababca80649a8cba144f368` |
| narrow-focus-properties-760.png | `563a075a9f06eac170b3310fdebfa3012b79af8da178d8b0268bd6b492bc0a64` |
| narrow-focus-run.json | `573bf70f2dc7a0c41f04d0c0db4845b9cc540c61550d23692649e02ed9b88b01` |
| scope.json | `0dea969579ab46e50fd2e9b5eb498285cb31493a28d2806553addb50ad9e8f75` |
| splitter-resized.png | `6b629f2c7a9359da9e84511ea051bcb132d173d5d174c552ecd2c78e41156faf` |
| splitter-run.json | `a20df233ac33c49c82b483453437634928d37cd32f59cebf4726e576e5c16f8b` |

## 供应商结论

**子场景裁定：部分获证，暂不放行（同版EXE `b6a57c46`，仅裁此子场景，不作整版或其它设备放行；`chat-commands-run.json`副本脱敏哈希异于原件，余一致）。**

1. **分栏宽度持久**：拖拽与按项目记忆基本获证。图见`分割栏验证A`拉宽右栏；JSON(`dpi=120`)示内宽`372.0→485.6`、落盘`380.0`/`493.59375`，同项目复原`485.6`，他项目`372.0`。**界限/缺口**：未测`340/640`夹紧，缺拖前/重开/他项目图。

2. **窄屏焦点返回**：`属性`返回基本获证。760px图见横排导航(`流程`)与`属性`页`返回流程`聚焦；JSON记760/1050关闭与`Esc`均返`B2　验证输入`、`Enter`重开，1350切面板。**缺口**：缺返回后流程行与1050/对话图，未测关闭`对话与方案`返回焦点。

3. **带空格中文文件引用/命令**：部分获证。图见`../outside.txt`被拒(`@文件须位于项目内。`)及`compare @"ui specs.txt" and me@example.org`解析为`草稿引用文件 ui specs.txt`；JSON列8命令(`/ask`..`/new`)并读回`/plan`切`技术计划=1`。**未证**：**无带空格中文文件名实证**（仅英文）；增删附件、`/new`及其他命令执行仅布尔或未测，缺命令弹窗图。

4. **历史与差异分页**：仅JSON获证，**无截图**。对话测12条/页、`current`(`#4–#29`,26条)与`all`(`#1–#29`,29条)翻页及`older`/`newer`界限；Diff测1→2→3→2→1页(`1–57/58–121/122–173`,64/64/52行)无重漏。**缺口**：缺UI图证(渲染/无嵌套滚动)及Diff首尾禁用态。

