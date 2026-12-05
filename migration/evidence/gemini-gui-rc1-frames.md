# Gemini 前端专项 · gui-rc1-frames

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `bf4d5890-b288-42cf-87b5-41ac9a8a121c`，状态 SUCCESS，197.5 秒。

原始供应商事件流 SHA-256 为 `1d9b60d454e3590cd7c538bf83e71754552c68761c25c5887dd643b9ffecdbdd`。完成的工具只读了以下冻结材料：calculation.txt, candidate-1000.png, original-1000.png, recomputed-four-pairs.json, scope.json。

| 审查资料 | SHA-256 |
| --- | --- |
| calculation.txt | `41217b1d61b7d8bf77de218802a9cd648682efe4b502068ef4b5437924c915ff` |
| candidate-1000.png | `5be3dd56f5f042b1b58e86fe8b2c84ecc1ea61a68bc90ce8045fcc6b9138c633` |
| original-1000.png | `e7b9fe223772975e8c8e349abf3c1fe972728fcc41a4c5432e46b0b20845c22f` |
| recomputed-four-pairs.json | `17a5b6f08f89a12a3f9060df39d47c3ad20bbd92161743c3837ee26485687673` |
| scope.json | `d75ca3763e87753e5e99eb86f52c99e92572377e3bace10fd5f9fedd8a3d81ab` |

## 供应商结论

**结论：不直接判通（仅作合成层阶段参考）。**

1. **对象与算法**：scope.json 与 recomputed-four-pairs.json 确认四组均为原 WinUI（`066498b4`）对同一冻结候选（`d84628d1`，未混入历史 EXE），同图/同屏/DPI/Hz（D1 144/240Hz，D2 120/75Hz）、同 `input_count=2400`。calculation.txt 按墙钟窗截帧、中心 ROI `canvas_crc32` 连续变化（不含光标、`i=0` 必计）取 WGC 相对间隔算 p95。
2. **四组指标**：p95（原→候 ms）：19-D1 `16.665→16.667`、100-D2 `12.5→16.673`、1000-D1 `12.501→8.336`（变化帧 `1090→1527`，总捕 1100/1560）、1000-D2 `12.5→16.701`（`1133→738`，1139/751），两 1000 组均录 `2400` 输入（注 20 滚轮+2400 位置，脚本仅校 2400 行）。
3. **判通与界限**：60Hz 基础（D2 微超 16.67ms 且 3–4 帧>25ms）、120Hz 目标（仅 1000-D1 合成层近 8.34ms，19-D1 仍 16.667ms，D2 仅 75Hz）、同机 RSS（118–132 vs 228–367MiB）与首次点击（2.28–5.22 vs 6.20–8.86s）均**不可直接判通**；WGC 仅测合成层，**不能推断 GPU 提交或物理呈现**。
4. **偏差与未获证**：①旧左键/新中键拖拽不等价，20 滚轮与 2400 行口径待证；②original-1000.png（深色/55%/已选 S0N0）与 candidate-1000.png（浅色/100%/未选）负载与 ROI 不对等；③75Hz D2 原版 >113Hz 且 p95=12.5ms（疑受主屏 240Hz 节拍影响），候选恰 751 捕；④墙钟混 WGC 时钟且漏首尾停滞，19-D1 候选 175 帧未变，未控冷缓存（可见耗时 4249→993ms）；⑤缺原始 CSV/`profile.json` 复算、多轮样本及 D9 视觉/深浅色/减动效/中文输入实证。

