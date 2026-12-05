# Windows 桌面技术决定

## 现行决定：WinUI 3 窗口，Rust 宿主

2026-11-30，用户要求桌面使用真正的 Windows 原生界面。v3.1 的窗口改用 WinUI 3，取代 11-29 选择的 egui/eframe。整体观感也由系统控件、系统材质和系统动效实现，不再模仿。

| 部分 | 负责什么 | 不负责什么 |
| --- | --- | --- |
| `win/`，生成 `archmap-desktop.exe` | WinUI 3 界面、Win2D 全图、选择、页面和窗口大小 | 派工、任务、审批和对话规则 |
| `crates/archmap-host`，生成 `archmap-host.exe` | 项目、待办、派工终审、任务、合入、对话、归类，以及这些内容的全部规则和保存 | 绘制界面 |
| `archmap.exe` | 地图读取、核对、事实查询和 MCP | 界面状态 |

窗口启动宿主，双方通过标准输入输出逐行交换 JSON。宿主只在内容变化时发送状态。空闲时，它只会每 0.65 秒检查一次地图文件的大小和修改时间，每 12 秒核对一次内容，避免漏掉不更新这些信息的编辑器，占用约为单核的 0.04%。窗口不轮询 Agent 活动，只在活动文件变化、窗口回到前台或地图重新读取时更新。

- **窗口不重复实现规则。** 能不能操作、为什么不能，都由宿主说明，窗口只负责显示。原 WinUI 里的派工、执行和对话代码已经删除。
- **每个决定都对应用户看到的内容。** 任务操作带任务编号和轮次，终审带内容摘要，合入带快照，人工验收带差异标记。内容变化后，宿主会拒绝旧的确认。
- **关闭窗口会停止正在运行的工作。** 有任务运行时，关闭前先确认。窗口关闭或崩溃后，宿主先停止 Agent 并记录，再退出。
- **一页出错不会关闭窗口。** 处理宿主消息和定时操作时，异常会被记录并提示。宿主断开时会说明，并可以重新连接。
- **显示前过滤凭据。** 保存的动作和显示的文字使用同一个过滤器。

## 使用和数据

- 用户不用安装 .NET。安装包带有 .NET 10 和 Windows App SDK，因此比 egui 版大很多，实际大小见候选版的验收记录。
- 窗口程序不能叫 `ArchMap.exe`。Windows 不区分大小写，它会和 CLI 的 `archmap.exe` 变成同一个文件。
- 界面文字固定使用中文和指定字体。WinUI 的自动字体取决于系统语言顺序，日语排在前面时会用日文字体显示中文，并把 `\` 显示成 `¥`。
- 宿主的数据在 `%LOCALAPPDATA%\ArchMap-v31\workspace.json`，窗口自己的数据在旁边的 `window` 文件夹。旧版数据目录只会读取。地图首次打开时，会带入旧版保存的选择和备注。
- `ARCHMAP_DESKTOP_STATE` 可以指定另一份工作区文件，窗口数据也会跟着放到那里。演练时，再用 `ARCHMAP_TASK_ROOT`、`ARCHMAP_ACTIVITY_ROOT`、`ARCHMAP_DATA_DIR` 和 `ARCHMAP_LEGACY_DATA_DIR` 隔离任务、活动、引擎和旧版数据。

## 运行和构建

在完整的发布目录里运行：

```powershell
archmap-desktop.exe --map <地图文件> --repo <仓库> --select <业务编号>
```

`--repo` 和 `--select` 可以不写，地图路径也可以直接作为参数。`ARCHMAP_HOST` 和 `ARCHMAP_CLI` 只用于开发时指定程序位置。`ARCHMAP_TRACE` 指定文件后，会记录程序内抛出的异常，默认关闭。

`packaging/windows/build_release.py` 会构建三个 Rust 程序，离线发布 WinUI 窗口，并检查窗口自带运行时。宿主接口由 [`tests/protocol.rs`](tests/protocol.rs) 用真实程序测试，不调用模型。

## 历史决定：egui/eframe（2026-11-29 至 11-30）

2026-11-29 测试时，iced 0.14.0 能绘制和响应点击，但 UI 自动化只能看到整个窗口。egui/eframe 0.33.3 的控件可以通过 AccessKit 访问，所以当时选了它。RC10 使用这个版本，获得有条件通过。之后的界面验收标准要求高级质感和原生体验，而 egui 只能模仿系统材质、字体和动效，因此停止使用。

RC10 的 egui 证据不能证明 WinUI 窗口合格。下表只记录当时的 egui 版本。

| 操作 | 当时的观察 | 证据 |
| --- | --- | --- |
| 中文输入 | 系统拼音分别提交“中文”“方案”。备注在重启后回读。 | [实窗记录](../../migration/evidence/windows-egui-20261129/observations.json)、[Gemini 复核](../../migration/evidence/gemini-gui-r7-windows.md) |
| Markdown | 核对了长文本、代码块和复制。不加载远程图片。 | [第二轮复核](../../migration/evidence/gemini-frontend-r2.md) |
| 全图 | 核对了平移、缩放、点选和跨段关系。 | [第四轮复核](../../migration/evidence/gemini-gui-r4.md) |
| 合入 | 覆盖确认、取消、工作树变化后拒绝和一次实际快进。 | [第七轮复核](../../migration/evidence/gemini-gui-r7-windows.md) |
| 绘制 | 分别记录 CPU、应用更新、窗口变化和显示器刷新率。 | [阶段性能审查](../../migration/evidence/gemini-gui-r5-perf.md) |

正式切换仍要由用户批准。
