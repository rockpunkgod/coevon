# Rust Anything 应用级行为对照

2026-11-29 在 Windows 上以 `b18fd981d5b47a020278aa76faea88d86f025dfa` 的 Python 程序录制 42 个案例。官方 Rust Anything 5.0.2 重放原程序及原生 Rust CLI，分别为 42/42，跳过、超时、不稳定项均为零。最后一次 `app drift` 退出码为 0。Windows 调试构建的 SHA-256 是 `035cd25b461ea4ac95feb37404e582c67091a0babcb8b02d7bacf2b7085de897`。[官方 v5.0.2 源代码与使用说明](https://github.com/erkamyaman/rust-anything/tree/v5.0.2)

| 范围 | 案例 | 直接验证 |
| --- | ---: | --- |
| 地图 CLI | 25 | 节点、接口、范围和文本查询，追踪方向及关联接口，结构、归属与标准，新增接口、绑定文件与持久化结果，拒绝占用或退役编号、无效引用和过期 revision |
| 配置导入 | 10 | CubeMX、Chrome、VS Code、Figma、Obsidian、Node、Python、Devicetree、Compose、插件各一套合成配置；对照混合文本与完整 JSON 输出 |
| MCP stdio | 7 | 握手前拒绝。协商协议后按固定宿主模式生成 claim、progress、question 并核对内容。拒绝伪造角色参数、特权工具、只读通道写操作 |

首次扩大覆盖时，CubeMX 的接口说明、GPIO、DMA 和时钟字段顺序与原程序输出有差异，41/42。Rust 导入器按原行为预留未填字段、发现后再填，保留输出顺序。使用官方相同配置重跑后 42/42。每个 MCP 成功案例均另行解析请求序号 2 的工具文本，检查事件类型；握手前拒绝有单独案例。

## 复现

在仓库根目录、已经安装 Rust Anything 5.0.2 和 Rust 构建工具的 Windows 环境运行。脚本接受绝对可执行文件路径。完整原始供应商报告默认位于临时目录，需要留存时传入一个尚未存在的 `--work` 目录。

```powershell
cargo build --locked -p archmap-cli --bin archmap
$program = (Resolve-Path 'target/debug/archmap.exe').Path
$tool = (Get-Command rust-anything).Source
python migration/oracle/rust_anything_app.py --rust-anything $tool --exe $program --compare-recordings migration/evidence/rust-anything-app-recordings.json
```

脚本显式执行 `app record`、原 Python 的 `app replay`、以 `--build` 指向 Rust 可执行文件的 `app replay` 和 `app drift`。每案重置工作区，新建隔离的活动数据库和运行数据。录制启用内置 `key-order` 规范化，工具也会将临时当前目录显示为 `[CWD]`。冻结记录保存 163 个相对路径对应的原始 UTF-8 内容，包括输入项目、参数/状态、stdin、stdout、stderr 和两个成功写入案例产生的地图文件。校验比较全部 163 个文件。

原生候选包需用其实际可执行文件重复对照。本组案例覆盖 CLI 和 MCP 的部分行为。桌面交互、真实代理权限、安装、实际硬件及阶段切换各有独立验收记录。详细名单、工具指纹与结果见同目录的 [运行结果](rust-anything-app.json) 和 [冻结的行为录制](rust-anything-app-recordings.json)。

