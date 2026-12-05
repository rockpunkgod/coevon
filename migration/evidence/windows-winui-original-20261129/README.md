# 原版 WinUI 与 Rust 桌面版的同机对照

2026-11-29，在同一 Windows 11 主机和两个现有显示器上，运行原提交 `b18fd981d5b47a020278aa76faea88d86f025dfa` 编译的 C# WinUI/Win2D Release。测试使用独立复制的应用目录，邻接 `engine.json` 指向同一 Git 提交的 Python 和隔离数据目录。研究副本中 `ArchMap.dll` 的 SHA-256 为 `6dd5c249b52397ba3677cd5671b44beaaf801c5501fb59f5d9e48af56a34dc4e`，原 Python 入口为 `36044d9019fca039aa10f432838e2166a94a483a10e61e485b4c9c897cbc8eee`。

两端都使用由每段 20 个节点组成的相同中文测试图。Rust 比较对象为 R8 Release `49ede7b6397bd7cff19a8121651fee3989de94b6dd7ba4fbddc00992d1353318`。两次测试都用 Windows Graphics Capture 抓取所属 HWND，关闭光标，按中央画布采样像素的 CRC32 变化计算时间间隔。每例约 10 秒、2400 次鼠标坐标输入。每组各一次，系统文件缓存未清空。

| 节点数和屏幕标称刷新率 | 原版 / Rust 画布变化 p95，ms | 原版 / Rust 空闲工作集，MiB | 原版 / Rust 首次可确认操作，ms |
| --- | ---: | ---: | ---: |
| 100，75 Hz / 120 DPI | 12.500 / 16.679 | 228.4 / 128.3 | 7371 / 6395 |
| 1000，240 Hz / 144 DPI | 12.501 / 12.501 | 366.3 / 129.9 | 6316 / 5566 |
| 1000，75 Hz / 120 DPI | 12.500 / 16.700 | 367.2 / 129.3 | 6202 / 4983 |

启动计时从新建进程开始。原版终点是实际点击“流程”后 UIA 可读到新的页面标题，含移动目标窗口后 0.7 秒等待。Rust 终点是点击图中节点后 UIA 可读到对应属性。两种操作和测试驱动的等待不同，只给出观察值。工作集只含对应 GUI 进程，未汇总短寿命的 Python 子进程。

原 WinUI 的输入负对照保留在比较记录中。用 Rust 驱动使用的 `SetCursorPos` 模拟位置，旧图的可见变化主要跟随每 0.5 秒一次的滚轮。改为绝对坐标的 Windows 鼠标事件及旧版的主键拖动后，1000 点/240 Hz 的纯拖动得到 1120 次变化，加入滚轮的三组各有 1215、1090、1133 次。两端输入后端不同，比较仅反映该场景下的应用窗口内容更新。显示器面板的物理刷新、系统冷启动及稳态 GPU 提交另需专门测量。

[比较数据与负对照](comparison.json) 内含原程序和 R8 的来源指纹，以及后续两版 Rust 图形平移缩放实现的 ABBA 采样。后者分别使用精简的 1000 点合成图及仓库真实 19 点图，不能与上表的 WinUI/R8 跨版本数据合并。三个屏幕目录保存启动后、操作后的实际合成截图、原始窗口时间戳与 CRC、输入时间和机器读数。

## 复现

另一次单独启动打开仓库原始真实地图，19 步、6 段，地图 SHA-256 `ece59aad846d71557ec66a62a257d92766c9464477d9b5bb07bfcf2f944f6034` 与 Rust ABBA 的真实项目相同。在 144 DPI / 240 Hz 显示器的 10 秒样本中，原 WinUI 产生 1379 个合成画布变化，p50/p95/p99 为 8.332/16.665/20.833 ms。空闲工作集 230.4 MiB，首次可确认页面切换 8857 ms。后续 Rust ABBA 使用 8 秒采样、0.5 秒热身截断，所以两者不能视为同一 A/B 试验。原始数据见 [19 点真实项目记录](19-DISPLAY1/profile.json)。复现此场景可追加 `--case 19:DISPLAY1`。

先从固定原提交在隔离工作树编译 `win/ArchMap.csproj` 的 `Release / win-x64` 输出。在交互 Windows 会话中保留原有显示设置，使用可访问 pywinauto 0.6.9、pywin32 312 和 windows-capture 2.0.1 的 Python 3.13。脚本按 `--out` 新建工作目录，复制原应用，使用 Git 提取原始脚本；仅关闭本次启动的窗口。各机器显示器名称需与采样案例相符。

```powershell
python migration/oracle/winui_frames.py --baseline-build $originalReleaseDir --helpers migration/evidence/windows-winui-original-20261129/tools --out $newEvidenceDir --input-driver mouse-event
```

