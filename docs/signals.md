# 从报错、接口或文案追到实际值

Windows 开发预览。在**功能地图**或**全图**点**排障**。静态查询在本机完成，无需模型或代码索引服务，也不会改变任务授权范围。

## 先看一条链

1. 粘贴“立即支付”、`/api/checkout`、`SQL.orders` 或去掉隐私信息的调用栈，点**查找链路**。若多个接口共用一个路径，输入 `POST /api/checkout` 可以按请求方法缩小范围。也可以在全图用 Shift 选中一段步骤，或用 Ctrl 多选，再点**分析所选**。留空查找可浏览全局风险。
2. 检查候选位置。例子中按钮引用 `pay`，它向 `/api/checkout` 发出 POST，后端 `checkout` 调用 `save`，后者向订单表写入。点文件名看命中行，点关系看另一端。**共享状态**下按键展开写入者和读取者。再点键旁的查找按钮，可从该键重新搜索项目。
3. 点**标到全图**。有地图定位的步骤会出现轮廓和连接。点步骤查看关联函数和读写位置。没有地图定位的函数仍可在结果里打开。多个步骤共同引用一个文件时，面板保留候选，图上不把它们两两连线。
4. 改完代码重新查找。**清除叠层**会移除当前地图上的排障结果和样本。重新加载地图也会丢弃这些内存数据。

| 标志 | 解读 |
| --- | --- |
| 红框、红线与编号 | 按粘贴顺序显示项目帧，重复的同一位置只列一次。Python 和 JS 的堆栈顺序可能相反。编号不代表根因排序。 |
| 绿色圆点 | 默认看近七天及工作区修改。填写 1 到 500 可按最近的非合并提交数查看。能取得 Git 差异时用当前函数行范围定位，否则按文件提示。Δ 表示文件有未提交改动。 |
| 黄色圆点 | 例如 A 改过 5 次，其中 4 次同时改 B。当前工作区只改 A，就提示核对 B。共同修改至少 3 次、占比至少 80% 才提示。反方向单独计算。 |
| 紫色圆点 | 空异常处理、申请次数多于释放次数、可能跳过释放的条件返回，或至少 20 个不同调用者且扫描中未见测试调用。跨函数释放、所有权转移和动态测试都可能造成误报。 |
| 虚线 | HTTP 方法和路径匹配、事件、消息主题、共享读写、环境变量等候选关系。只有共同读取环境变量时没有方向。大图中超过 40 条关系时，选中或悬停节点可查看相关虚线。 |

**判断证据强弱。** 文件路径按源码目录、仓库目录或当前副本的绝对路径核对，不按文件名猜测。支持 Python Traceback、JS/TS、Rust Panic、.NET 和常见终端位置。依赖目录如 node_modules、site-packages、vendor 和 .cargo 的帧单独计数。未解析的外部路径不会打开。同名跨文件函数只是候选。字符串拼接、动态反射、SQL 别名、同名但不同实例的 Store、多个处理器和未覆盖语言可能漏报或误报。HTTP 查询参数不用于路由匹配。

## 框选链路，自动生成边界测试

1. 在全图按住 **Shift** 拖动，框选可疑步骤。按住 **Ctrl + Shift** 拖动可以追加选择。点操作条上的**边界测试**，核对勾选的函数。图上相关的邻居会保留为线索，只有勾选的函数参与测试。也可以从排障搜索结果里展开**边界测试**。
2. 点**确认生成并运行**。无需复现脚本。默认使用已选的对话模型，启用时会向模型提供项目代码，可能产生费用。Agent 根据函数说明、测试和其他约束提出输入与预期，宿主校验后生成测试文件。关闭 Agent、没有模型或模型未返回有效计划时仍会运行本地用例，结果栏标明生成方式。
3. 结束后自动定位首个可映射的失败步骤。例如节点上的 `-1 → -1 ≠ 1` 表示输入为 `-1`、预期为 `-1`，实际返回了 `1`。悬停或点节点看完整输入和预期依据，展开**其余用例**查看该函数的其他结果。摘要统计整轮测试。没有地图定位的结果仍可在排障面板中看。
4. 每次从当前 HEAD 新建临时工作树。默认在另一个临时工作树里用相同输入测试第一父提交，可取消勾选。每种解释器在每个副本中限时 30 秒。测试结束、失败或超时后会清理工作树和生成的文件。如遇清理失败，界面会显示目录。不会写入原项目或把生成的测试加入任务。

**怎样判断失败。** 先采用能匹配到相同函数和输入的现有字面量断言，再使用 Agent 提出且能定位到仓库文件行的预期。找不到明确预期时，依次参照上一提交的可比结果和简单返回类型。显示的来源可以帮助核对依据。模型可能误解需求，历史差异也可能是有意的行为变化。返回类型只能检查类型。没有独立依据、只有无出处的推断或结果无法可靠比较时会标为**待核对**。解释器缺失、模块加载失败等会标为**未运行**。

**覆盖范围。** 可同时选 1 至 16 个模块级 Python 和 Node.js 函数，支持常见异步函数和运行时能直接加载的 TypeScript。对 1 至 4 个简单形参逐一传入 `-1`、`0`、`null`（Python 为 `None`）、有符号 32 位整型上下界，以及 Python 的 64 位整型上下界或 JavaScript 的安全整数上下界。其余参数用简单占位值。Agent 可补充业务特有的边界值。用例分别调用所选函数，同一模块可能共享运行时状态。类方法、生成器、复杂签名以及名称可能含敏感信息的函数或参数会被跳过。

**运行环境。** 使用可信的干净 Git 仓库和通过检查的 Windows Codex MXC 沙箱。自动从 PATH 查找 `python.exe`、`node.exe`，也可手动选择仓库外的解释器。模块会被加载并执行，测试进程禁用网络。不会安装依赖。返回的标量、异常类型和输入可能包含隐私，请使用模拟数据。过长的字符串、容器等只记录类型。清除叠层或重载地图即可移除窗口中的结果。

## 用已有脚本采样

需要干净的 Git 工作区、已提交的复现脚本、可信的本机解释器和通过检查的 Windows Codex MXC 隔离环境。首次运行前先确认脚本本身和测试输入可信。不会安装项目依赖，也不会把主工作区未跟踪的依赖目录复制过去。

1. 在结果中展开**隔离探针**，勾选 1 至 16 个同一运行时的函数。使用文本框旁的文件夹按钮选择 `python.exe` 或 `node.exe` 和仓库内的入口脚本。也可以填写解释器绝对路径和脚本相对仓库根目录的路径，如 `tests/reproduce.py`。脚本应自行准备输入并调用目标函数。
2. 点**确认并隔离运行**。程序从 HEAD 新建临时 detached worktree，在禁止网络的沙箱中运行脚本，限时 30 秒。普通错误、测试失败和超时都会走清理流程。清理失败会报告目录。无需合入任务、暂存或还原改动。
3. 检查按调用顺序编号的输入与输出。例子里 `save(-7)` 返回 `7`，`save(None)` 抛出 `TypeError`。即使复现脚本失败，已经采到的样本仍可见。没命中的函数另列。点**标到全图**查看首个样本，其他样本在面板内。
4. 探针值可能包含个人信息。常见密码和令牌字段按名称遮盖，字符串和容器限长，无法保证识别所有敏感信息。仅用模拟数据。运行结果是调试线索，不是任务验收凭据。

Python 使用标准库跟踪函数进入和返回。Node.js 在临时副本中改写选定函数体，支持常规函数、简单参数的箭头函数及 async 函数。使用支持直接加载 TypeScript 的 Node 版本时，可尝试可擦除类型的 .ts、.cts、.mts。生成器、JSX、解构参数以及需要额外构建步骤的入口不在支持范围。JavaScript 的 `undefined` 以 `{"$type":"undefined"}` 显示，与 `null` 区分。探针会改变执行开销，异步时序可能变化。

## CLI and read-only MCP

```powershell
'立即支付' | coevon --repo . --map docs/arch-map.json signals
'/api/checkout' | coevon --repo . --map docs/arch-map.json signals --commits 12
'SQL.orders' | coevon --repo . --map docs/arch-map.json signals
'' | coevon --repo . --map docs/arch-map.json signals --step A1 --step A2
Get-Content -Raw trace.txt | coevon --repo . --map docs/arch-map.json signals
```

The read-only MCP tool `signals` requires a string `query` and accepts an optional integer `commits` from 1 to 500. Remove sensitive details before sending a trace to an MCP client. No execution tool is exposed over MCP. Node IDs are scoped to one response. Follow `edges[].from` and `edges[].to` by ID, not array position. Files are relative to the repository, lines start at one. Check `limited`, `history.available`, `history.limited` and `trace.truncated`. The scan reads mapped, remembered and tracked sources, up to 2,000 files, 1 MiB per file and 32 MiB for the syntax scan. It follows up to six hops and returns up to 512 sites and 2,048 edges. History samples up to 500 non-merge commits in scope and excludes commits touching over 50 files from pair counts. A rename is treated as deletion and addition.

For an explicit probe, pass a JSON object on standard input to `signal-probe --confirm --expected <revision>` with the same repo and map. Supply `program` (absolute runtime path), `entry` (tracked repo-relative script) and `targets` (copy only `file`, `symbol` and `line` from each chosen node). The expected revision comes from the signal report. Each sample's `target` is a zero-based index into that request. The runner captures up to 128 calls, limits combined output to 8 MiB and returns no raw process log.

For generated boundary tests, select functions from the same report. In the checkout example, steps A3 and A4 refer to `checkout` and `save`. No script path is needed.

```powershell
$report = '' | coevon --repo . --map map.json signals --step A3 --step A4 | ConvertFrom-Json
$request = @{
    head = $report.head
    compare = $true
    targets = @($report.nodes | Where-Object {
        $_.file -eq 'api.py' -and $_.symbol -in 'checkout','save'
    } | Select-Object file,symbol,line)
}
$result = ($request | ConvertTo-Json -Depth 6 -Compress) |
    coevon --repo . --map map.json signal-boundary --confirm --expected $report.revision |
    ConvertFrom-Json
$result.cases | Where-Object status -eq 'failed' | ConvertTo-Json -Depth 6
```

To opt in to model generation, set `$request.agent = @{ provider = 'codex'; model = $model }` before sending the request. Use the model ID selected in the app. Providers are `codex`, `claude` and `gemini`. The host accepts bounded JSON proposals only. It owns the mandatory cases, test files and runtime arguments. Optional `python` and `node` fields specify absolute interpreter paths. The request is limited to 16 KiB. Cases reference the zero-based index in `targets`. Check `status`, `basis`, `evidence`, `input`, `expected` and `actual`. An absent expectation is JSON `null`. An expected null return is `{"value":null}`. A successful CLI invocation returns the report even when cases fail. Check `success` for an all-pass result.

Run the desktop regression in an interactive PowerShell 7.4+ session. Use `-Boundary` alone to verify generated tests, node values and cleanup without a model or script. Add `-Probe` to exercise the Python and Node runtimes and the full probe UI with synthetic data. Add `-Trace` to start from a traceback with a dependency frame instead of the button label.

```powershell
./packaging/windows/signals-smoke.ps1 -Desktop (Join-Path $publish 'coevon-desktop.exe') -Probe
./packaging/windows/signals-smoke.ps1 -Desktop (Join-Path $publish 'coevon-desktop.exe') -Boundary
```
