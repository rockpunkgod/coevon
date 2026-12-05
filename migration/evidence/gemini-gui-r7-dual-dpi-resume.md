# Gemini 前端专项 · gui-r7-dual-dpi-resume

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `27bd3157-e890-40d5-814d-7abb5d5a7fce`，状态 SUCCESS，476.1 秒。

首轮在这个会话中完成两张 PNG、两份坐标及两份运行记录的读取，客户端在 6 分钟时限退出。首轮供应商事件流 SHA-256 为 `2fc651c1134ccc6d33603f7882342890b22d72feb127b3321c6caeb5a594d98f`。以同一会话 ID 继续得到以下结论，续接事件流 SHA-256 为 `02c2585b3f7ebca33e25a2b3df3d8fddce49c8bdac229a13d1addf08ed5ba2af`。

| 审查资料 | SHA-256 |
| --- | --- |
| a-candidate.png | `e96a6ca921996d97f8fdba93d291e1a1a3796a68a02e3b691bb286ab15867660` |
| a-coordinates.json | `c86a8a35b8b8ffd197821406199770c9f8a8ce12a810333ced3c4a6cfd93138f` |
| a-run.json | `0060d8b567b915acf60d3b9cd13fcfd19e741e15ed97d5b5709dbb5f8bf486d1` |
| b-candidate.png | `79f6cf2287225a5d58fb3633661017f3ed7d8597782f00eab9ce59fb27ed3fbb` |
| b-coordinates.json | `1bfc8a31db0457ed14c9026f8d19ced153da134d9eff9efae94eed3f19869d5b` |
| b-run.json | `7fe4cd537f8026f679759009e77d35d428568c1fe79d3910ad1ebdc13339b9b4` |

## 供应商结论

实证：a-candidate.png与b-candidate.png均在浅色`B2`框实见预编辑`zhong'wen`和紧贴下方首候选`1 中文`（均未遮挡`B2`，覆盖`D3`及`F2`上部，且`b`图候选条右缘被裁）。日志绑定：两次同exe（`sha256` `514A4C44...DF9F`），仅b-run.json有明确DPI日志（`DISPLAY2` `dpi=120`/125%切至`DISPLAY1` `dpi=144`/150%，与b-coordinates.json`client[2651,1011,4261,1999]`吻合），故150% `B2`候选位通过；a-run.json无`monitor`/`dpi`字段，125%运行DPI未直接验证（仅a-coordinates.json`client[265,294,1953,1294]`落入`DISPLAY2[0,0,2560,1440]`）。证据边界：跨重启三备注与三窗口（`760x720`/`1050x700`/`1350x850`）仅有JSON `pass`、缺整窗布局图且`b`端`popups=[]`，非`B2`文本框与深色主题完全未覆盖，故125%独立DPI绑定、窗口布局视觉及未覆盖文本框/主题均未验证，不做全版终审。

