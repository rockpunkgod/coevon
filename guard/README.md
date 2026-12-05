# Claude Proxy Guard 扩展

这些脚本依赖已安装的 Claude Proxy Guard。脚本从现有 Guard 配置读取专用的 IPv4 回环代理端口。仓库不分发该配置、代理凭据或运行日志。

使用管理员权限把本目录中的两个脚本安装到 Windows 的 `ProgramData\ClaudeProxyGuard\scripts` 目录。

- `configure-claude-code-guard.ps1 -Install -Programs <Claude Code 可执行文件列表>` 为指定的 Windows Claude Code 程序安装出站规则。架构地图运行 Claude Code 前用该脚本校验有效规则和监听进程。
- `set-cowork-vm-guard.ps1 -Install` 为已安装 MSIX 版 Claude Desktop 的 Cowork VM 服务安装出站规则，并设置 Claude Desktop 的固定代理政策。重开 Claude Desktop 以应用策略。Guard 启动器应在启动 Claude Desktop 前调用一次不带参数的 `set-cowork-vm-guard.ps1`。服务更新后如路径规则需要重建，再运行一次安装命令。

规则同时约束 Cowork 服务 SID 和当前服务程序，阻断 VM 通过 Windows 服务直接出网。该配置只适用于此 Windows 版本的本地 Cowork VM。使用来宾系统内的实际网络测试来核验代理可用和断开两种状态。

参考 [Claude Desktop 代理政策](https://claude.com/docs/third-party/claude-desktop/network-proxy)。
