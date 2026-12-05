# Gemini 前端专项 · gui-original-camera

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `7089fd10-afda-4fd7-b437-aada4ace2c60`，状态 SUCCESS，354.8 秒。

原始供应商事件流 SHA-256 为 `4934e9e4a404fe00cf0782c8034388281a7eaccf0cf014905c0f26f340880d45`。完成的工具只读了以下冻结材料：camera-method.txt, candidate-slower-full-workload.json, comparison.json, original-method.txt, original-window.png, paired-camera-1000.json, paired-camera-project.json。

| 审查资料 | SHA-256 |
| --- | --- |
| camera-method.txt | `ac56b6b8be8330aa475894ca7d1627913cc2f951e1253487162640fd525d70b2` |
| candidate-slower-full-workload.json | `897210f2ff0f529c7c882bdf5598e36df8bde2ce86dc78348dd586be7d120430` |
| comparison.json | `6e87c2113aab4c11a76549c2f72a735b2a60ffa74b93ed24bcf7cedfd0d7b0bd` |
| original-method.txt | `2bd4cf6072aa544f13014d1d2035d7cf6c684f0261c1fedeb39215557796ac4d` |
| original-window.png | `4fe3e37a42a876c3a51aefbc06f58d5e814f71d7114ce28b0c86b3a96b7ff8d0` |
| paired-camera-1000.json | `23f6057fe56b7594cd01ae727c58095e84d6988bf015a4664b9707318103dfb3` |
| paired-camera-project.json | `83a9818a1c84b0ad736795255a69cdb6ce1695abbf5da66c53139eff685725f4` |

## 供应商结论

数值校注：真实 19 步地图的四次 WGC p95 按 A-B-B-A 为 12.500、12.500、12.500、20.829 ms。候选两轮与基线首轮相同。下文“逊基线首轮”不符合源记录的 p95，不能据此推断差异。每版两轮只足以报告本次观测的范围。原 WinUI 真项目 19 节点的独立追加测量晚于此轮冻结材料，详见 [原始数据](windows-winui-original-20261129/19-DISPLAY1/profile.json)。

一、b18与R8
WGC仅测合成交付，非物理呈现。三组同机合成图：75Hz百/千节点b18变帧p95均12.5ms，优于R8(16.7ms)；240Hz千节点持平，仅R8捕获p95(8.33ms)与p99/帧率优。原窗图证千节点已绘；R8 RSS 135MB低于b18主进程239-385MB，首击口径不同（b18切页含0.7s切屏，Rust验节点选中）。b18须左键+原生鼠标事件平移，中键/SetCursorPos仅500ms滚轮帧，键鼠不等且未全胜，禁算普遍加速。
已证：R8内存/空闲CPU低、240Hz吞吐优、错配致假差距。未证：普遍加速、等价首击、物理呈现优劣。

二、R9至候选
ABBA未证稳定加速：千节点候选8.33ms与基线末轮持平；19节点实际图均12.5ms，逊基线首轮，仅避其20.8ms尾刺。慢样本应用帧p95=5.71ms，WGC变帧达16.67ms（超8.33，呈现未测）；120Hz仅高刷参考，非全硬件硬门槛。2次重复难除DWM抖动，19节点0模块难覆复杂项目。
已证：候选ABBA方差较稳。未证：确定性加速、稳守8.33/16.67ms及真实大图收益。

