# Gemini 前端专项 · gui-r8-wgc

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `dff52071-fe52-48b9-97ff-f6355b655b6f`，状态 SUCCESS，182.8 秒。

原始供应商事件流 SHA-256 为 `2d32a1d50f9c6629fb262e44bcbacf39f093cece94a7a0967ee5b308d077f77e`。完成的工具只读了以下冻结材料：100-display2.json, 1000-display1.json, 1000-display2.json, independent-recount.json, profile.py.txt, wgc-windows.json, windowframes.py.txt。

| 审查资料 | SHA-256 |
| --- | --- |
| 100-display2.json | `382ea90d02710fce1f997ce8dbea7401af3ccfb784341d6d2869c9a60e754184` |
| 1000-display1.json | `3c2e40bae738ee4bd5556061bd7d9f3ef8cb9eb969a7e9c82e66aceacd99d1cb` |
| 1000-display2.json | `7d4e77b1701dfa39dd47cd6c5193ec2f1b6f5b65586316c7f4f9d73845473cc8` |
| independent-recount.json | `1c6934d9bf90af613d498f2b1bee4c93c5f970a6f94834a5e00023277f798f9c` |
| monitor.py.txt | `28a943e67d84a1edb81fcd64d1991f47c0e1ef9f1e67a5c633aad1bed16d2cc8` |
| profile.py.txt | `a717734e87121828dc5243ff2e7f975eb2ac98244b23457faf0ad0bd737e7418` |
| wgc-windows.json | `1b18eb83ffa19b6f5d37c8dfc929702d34ea8206b4f6248d8fb4a285faeedb6a` |
| windowframes.py.txt | `69da3d944a63de789b96149de0037440385c12b4b116024da453a7272f7eed87` |

## 供应商结论

本次仅针对 R8 Windows 单 HWND 合成画面测时作阶段性核查，依据 independent-recount.json、三份真实 profile（100-display2.json、1000-display1.json、1000-display2.json）及 wgc-windows.json 原始样本，**实际显示器 DPI/Hz 与窗口绑定通过**（DISPLAY2 为 120 DPI/75 Hz、捕获 1344×862，DISPLAY1 切屏后为 144 DPI/240 Hz、捕获 1614×1035，均与单 HWND 物理窗口一致），而**连续拖移可见画布变化 p95** 对 16.67 ms 仅 240 Hz 屏 `1000-display1` **通过**（12.501 ms，重算 12.5005 ms），75 Hz 屏 `100-display2`/`1000-display2` 因受 240 Hz DWM 4.167 ms 节拍量化致 p95 微超至 16.679/16.700 ms（重算 16.6792/16.7004 ms）为**证据不足**，对 8.33 ms 三组均**证据不足**（240 Hz 屏 p95 仍达 12.501 ms 且 321 次超 8.33 ms，75 Hz 屏受物理刷新率上限约束）。

**原生 15 次离散折叠/展开/选择的真实视觉与 UIA** 在 1000 节点双屏**通过**（`1000-display1`/`1000-display2` 均 15/15 命中中央 ROI 像素变化与 AccessKit/UIA 校验，首变 p95 为 16.197/13.153 ms、重算 16.764/15.633 ms），在 `100-display2` 因缺失 `discrete_actions` 与 `action-window-frames.csv`（有效计数 0）为**证据不足**；**首个可验证点击**仅功能校验链路**通过**（三组均经 UIA 确认选中 `S0N1`，耗时 4983–6395 ms），因混入约 1.9–2.2 s 的 UIA 发现与确认开销且未分离视觉首帧，作为启动交互性能判据**证据不足**；**空闲**项**通过**（10 s 静止重绘 0 帧、CPU 0–0.016 s、RSS 约 128–130 MiB，仅限无活跃代理静态合成图）。

**系统缓存**项**证据不足**（三份 profile 均声明未控 OS 文件系统缓存，且启动及首点耗时呈顺序热缓存递减 6395→5566→4983 ms）；**长尾**项**证据不足**，三组可见变化均含 5–8 次 >25 ms 间隔及 87.50–104.17 ms 最大空洞，虽 wgc-windows.json 证实最大空洞均落在 `pan_zoom` 起始 `offset=0` 的按下起拖空窗（2–4 帧重复 CRC），但扣除首段后仍有 4–7 次 >25 ms 尖峰，且本次可能存在同机短时 CLI 后台负载又无系统负载与呈现链路对照，无法剥离应用卡顿与环境或捕获抖动。

按 windowframes.py.txt 与 profile.py.txt 逻辑，WGC 仅在 DWM 桌面合成层按单 HWND 获取已合成纹理并对中央画布 3×3 抽样裁剪区（高 30%–66%、宽 19%–54%）算 CRC32，以 `SystemRelativeTime` 记拖移间隔、以回调 UTC 墙钟切窗并测离散首变（含投递与抽样开销）；这既区别于仅反映 CPU 侧应用重绘节奏的 **egui 更新**（`1000-display1` egui 2376 帧而 WGC 仅获 1986 次捕获、1591 次异帧，且裁剪区外变化不可见），也区别于本次未观测到的 **GPU Present**（`wgl_oml_callable: false` 且 `presentmon_exit: 1` 无输出）以及显示器面板最终发光刷新的 **物理 scanout**。

关于 profile 与独立重算的百分位微异，profile.py.txt 采用近邻索引 `xs[round((n-1)*q)]` 并保留 3 位小数，而 independent-recount.json 在大样本拖移 p95 保留 4 位小数（致 12.501 vs 12.5005、16.679 vs 16.6792、16.7 vs 16.7004 ms 的舍入微差），且在 `n=15` 离散动作小样本上采用上取整秩法 `ceil(n*q)-1` 取第 15 位最大值（16.764/15.633 ms）而非 `round(14*0.95)` 的第 14 位（16.197/13.153 ms），属百分位估计口径差异而非原始数据冲突。

综上，本次核查仅限 R8 单 HWND 合成测时局部证据，鉴于 8.33 ms 拖移、75 Hz 屏 16.67 ms 边界、100 节点离散动作、冷缓存、长尾归因及 GPU Present/物理 scanout 仍存在明确缺口，**严禁据此作产品全面放行或全版终审通过**。

