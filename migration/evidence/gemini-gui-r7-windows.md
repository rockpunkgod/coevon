# Gemini 前端专项 · gui-r7-windows

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `cf54fe4c-c573-4c86-a4f4-9ee15339926b`，状态 SUCCESS，200.6 秒。

原始供应商事件流 SHA-256 为 `1fbe3d6e62163adb4020370da962518fbb5d4be01e1f319fba59cf511785dd29`。完成的工具只读了以下冻结材料：after.png, confirm.png, coordinates.json, display.json, fixture-rust.txt, fixture-script.txt, ime.png, merge.json, notes.json, performance.json, spec.txt, stale.json。

| 审查资料 | SHA-256 |
| --- | --- |
| after.png | `b4068cf67cb7d0b592a77dc914a7002e74693d1c1fbe7a6e995fb3cf4319f8e3` |
| confirm.png | `3e1e61eeb9f631e2a35c95a696e36ac7369831b40054e74a9c19342a571db123` |
| coordinates.json | `c86a8a35b8b8ffd197821406199770c9f8a8ce12a810333ced3c4a6cfd93138f` |
| display.json | `a0bbe774297e19c63504f0055867f5f2df9234cfa5961f1d4274d66f7ea69050` |
| fixture-rust.txt | `f19dfb521930b78cc3a6a95ac6150f44820c9e206a9df87ed0cea0037fd760c8` |
| fixture-script.txt | `e1fe2eed74c2edad3a55e23c4eff69450dc81086b6fba6dd8136dc317330240a` |
| ime.png | `e96a6ca921996d97f8fdba93d291e1a1a3796a68a02e3b691bb286ab15867660` |
| merge.json | `8c3de5c111ce4a8c15f80de5a56201280cbb6d788e8d0fb3942a6880a9bd39fc` |
| notes.json | `0060d8b567b915acf60d3b9cd13fcfd19e741e15ed97d5b5709dbb5f8bf486d1` |
| performance.json | `7f6608a102c75fcfde903c1e11767cc2eb8856568ae24e8c65bb3dbbb409f60d` |
| spec.txt | `27e4494511e583766c0f1f96f0e9ef379d5ec278ebde7553fdc8927bfc81eff2` |
| stale.json | `42d2428931c3d2451868c517ce9eaf594a8faa48e67871257ad64b9f3ef56172` |

## 供应商结论

**不放行整版**（二进制 `514a4c44`）：

**i) 中文 IME、备注与三宽度**
看 ime.png 像素并对照 coordinates.json（`CoreWindow` 为全屏/大框，须看像素）：深色微软拼音候选条紧贴 `B2` 框 `zhong'wen` 下方，未飘到角边，仅证浅色待办单框，未测搜索/对话/提交框。notes.json 证 `B2/D3/F2` 三节点中文备注重启保留，缺重启截图；`760×720`、`1050×700`、`1350×850` 仅录 `detailsVisible/mainNav=true` 无截图，难判 D1 降级布局。D3 是当前区块 `Alt+1…6`，D6 是地图，此处无新快捷键证据。

**ii) 合入验收与路径归属**
对照 confirm.png、after.png、merge.json、stale.json、fixture-script.txt、fixture-rust.txt：交付由**人工夹具**直写 `delivery.txt` 与 `Manual` 日志，**供应商未运行**（`codex/offline` 仅占位，不计信用）；仅对真实 **TaskHost** 人工审阅/回执、GUI 与非 `main` 分支 `qa-target` **真实 Git 检查**计信用。逐项：**确认前有证**（显分支/原 HEAD/快照/文件，空说明无确认键，原 `HEAD` 未变）；**取消有证、撤销已合入无证**（前者关窗且 `HEAD` 不变，二者须区分）；**显式快进有证**（仅夹具顺路，`is-ancestor` 且净工作区，未测分叉与 VS Code 手动提交）；**直接父、文件与工作树有证**（`%P==base`、目标库文件与保留 worktree `HEAD` 一致）；**过期部分有证**（stale.json 证改工作树后 `merge_refused`、`HEAD` 未变且留改动，缺截图/“过期”文案，未测目标分支前进）；**事后按钮无证且存疑**（after.png 合入后仍显`审阅已验收的合入内容`、`核验最终回执`与`启动 build/独立验收`，未测拦截）。

**iii) 显示、性能与 D9 缺口**
据 display.json 与 performance.json：**实际渲染设备**为 RTX 5070 OpenGL 3.3（非核显/虚拟屏）；**DWM 刷新** 239.95Hz（非应用帧率）；**窗口 Present 无证**（`presentmon_exit=1` 空输出且 `wgl_oml_callable=false`）。应用侧千节点合成图（120 DPI）：`idle` 0 帧/0 CPU；`pan_zoom` 74.67 UPS、帧间隔 p95=13.60ms（过 60Hz 但 CPU 仅 1.34ms 却未达 120Hz/8.33ms）；`fold_and_select` p95=271.6ms 混入周期空窗；启动 5469ms 未分冷热。**剩余 D9 缺口**：真实 Present 与 ~75Hz 瓶颈、四层材质（截图仍灰白平铺）、深色/高 DPI（>125%）/减少动效/阻尼折叠动效、冷热启动及 100/实际大图与旧版对照。

**优先待办**
1. 收口合入终态（禁/藏事后合入与启动按钮并实测拦截），补过期截图与目标分支分叉测试。
2. 修通 PresentMon，查 `pan_zoom` ~75Hz 瓶颈与 5.47s 启动，补冷热、100/实际大图与旧版对照。
3. 补 D9 四层材质、深浅色/高 DPI/减少动效、三宽度截图、多框 IME、D3/D6 快捷键及真实供应商端到端测试。

