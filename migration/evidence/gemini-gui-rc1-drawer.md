# Gemini 前端专项 · gui-rc1-drawer

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `07f5f9a4-4328-4f01-af26-be0edb8e4915`，状态 SUCCESS，194.1 秒。

原始供应商事件流 SHA-256 为 `139a67c74df6a45992c3d014151b6f0c5a1e54f418822f26821a8c5be35ca405`。完成的工具只读了以下冻结材料：chat-commands-quoted-mention.png, chat-commands-run.json, narrow-focus-properties-760.png, narrow-focus-returned-760.png, narrow-focus-run.json, scope.json。

| 审查资料 | SHA-256 |
| --- | --- |
| chat-commands-quoted-mention.png | `ef0879f4c943396a0fd20f4e0acf0fc74ae61a7fab15765118b8ccbab5fc46f3` |
| chat-commands-run.json | `a159532ee11bca0390fba407b82a4125e4eb63d69722937c4692b804f5e69937` |
| narrow-focus-properties-760.png | `af00146da7b95471f5ce80c1ecbfdcb53b23bedb0f55b50162d0897818262c7c` |
| narrow-focus-returned-760.png | `3ad043658ed30745b7fcf96b09c75f70ba0f2bf1afbdc5b77b4d0eba9fe17874` |
| narrow-focus-run.json | `fd5f91eaa1eb5171509baec88de33121aa0b3dc7a013b608f49203930efa64ad` |
| scope.json | `4c31148ac35fbf9984f72c9a9ad5a0591bedfaa564d9ef7886633289647fa4af` |

## 供应商结论

当前EXE(d84628d1)仅下述获证子场景通过，不记历史EXE，不能代整版放行：
1.小窗返回焦点(D1/D9)：760由JSON与2图证实关属性后输入焦点返“B2 验证输入”，JSON录Enter重开/Esc复原；1050仅JSON录同项返焦点，无截图。
2.右栏模式/命令/只读入口(D4)：JSON录8本地命令、附删文件、拒越界、新对话清附件；/plan后选中值问答0、技术计划1、业务需求0；显示/ask≠实际发送。截图见docs\arch-map.json、../outside.txt(报@文件须位于项目内)、引用ui specs.txt(排除me@example.org)及只读入口/只读发送。
3.未获证：D1面板拖宽记忆、D4实际模型会话、D9双屏/帧时间均无当前证据。

