# 用功能地图试改一个项目

Windows 开发预览。首次打开项目会显示**功能地图**，已有的项目保留上次停留的页面。随时可以从左侧切回功能地图。没有地图的仓库先用桌面端起草第一张地图。

## 例子：下单后只显示一次确认提示

1. 搜索“订单”，看看哪些页面会用到它。**查看详情**进入原有代码图，可继续看函数的调用者、被调用者和源码位置。卡片上的**查看依据**列出发现关系的文件和行号。要查看 C 的条件编译分支，沿原图下钻到对应函数。
2. 要先弄懂某个功能，保持锁定，点**让 AI 讲明白**。在对话里检查提问和材料，点发送按钮旁的模型名，可以选用已配置的小模型和推理强度。主动发送才会调用模型，可能产生费用。原有提问草稿和附件会保留。
3. 确认要改的功能后，点它的红色**已锁定**，变成绿色**可改**。比如只点“订单接口”，右侧提示“可能影响结账页面、支付”，这两项仍锁定。展开允许改动的文件，核对具体范围。
4. 写下预期效果，点**试运行**。首次使用会询问是否开启任务检查。若当前工具没通过文件隔离检查，可以为这次任务切换到 Codex，再等本机检查通过。切换不会启动模型或改变默认设置。确认时再看一遍允许的文件，创建副本，然后在任务中心启动执行者。原来的待办清单不参与本次选择。
5. 先看**验收单**。越界时先看差异，把任务退回，要求还原未授权的改动。执行者说明来自交付单，测试结果以宿主核对的记录为准。没有自动测试时，按建议在测试环境下单一次，确认只出现一次提示，刷新后不重复显示。满意后再按提示审查、确认合入。
6. 合入前可以停止执行，保留副本而不合入。已经通过 Coevon 合入的任务可从首页点**一键撤销**。如有多条记录，先选要撤回的那一条。检查冲突、填写原因并确认后，Git 用新提交还原改动，历史仍可追溯。

## 颜色代表什么

- 看到灰色**仅查看**时，源码里有这项功能，初始地图还没标出它。点卡片上的 **+** 或在**查看详情**中选择**加入地图**，核对文件、名称和地图位置。确认后只给这一个文件建立定位，原本的选择会重新上锁，目标文字保留。再点一次**已锁定**才会把这个文件加入试改范围。
- **加入地图**会更新地图文件。若地图跟源代码一起保存在仓库里，地图的改动需要和其他项目改动一样处理。Coevon 不会自动提交。
- 绿灯限定的是**本次任务允许交付的文件**，同一文件里的其他函数也在这个文件范围内。共享文件只有在相关功能都获准时才可改。缺少地图定位的文件只能查看。
- Coevon 在 Git 工作树中安排试改，并在验收、合入时检查越界。红灯不会改变 Windows 文件权限。外部工具仍可能在副本里写入锁定文件。不要把不受信任的代码当作安全程序运行。
- 箭头基于已有地图关系、组件引用、显式函数调用或请求匹配。影响提示只用于安排复查。未识别的动态路径、外部服务和未覆盖代码都可能遗漏。改完代码可用**重新读取**刷新。
- 验收单的**查看详情**保留工作树路径、基线、交付说明、检查项和差异预览。大改动可以**导出完整 Git 差异**到任务目录。导出只对所查看的那一轮有效。

## Command line and MCP

For an existing map, run the native executable from a terminal. Use the actual path to your map if it lives outside the project.

```powershell
coevon --repo . --map docs/arch-map.json guide
coevon --repo . --map docs/arch-map.json connect
coevon --repo . --map docs/arch-map.json mcp-config --agent Cursor --read-only
```

The desktop, `guide` and the read-only MCP tool `feature_map` use the same Rust projection. Each link points to zero-based group indices. `file` and `targetFile` are relative to the repository. Positive line numbers start at 1. A map-only edge may lack a source location. Check `coverage` before relying on an impact list. Selecting a group does not grant access to affected groups.

An extra tracked file with `readOnlyFile` has no grantable scope yet. **Add to map** records one file anchor after confirmation and resets the current selection. The user must then explicitly allow the new feature. Reviewed Web drafts retain file-level grouping via `guideGrouping`. The read-only MCP tool cannot add anchors or authorize changes.

**Try it** opens a review before creating a Git worktree. The **Change report** shows scope violations, the implementer's statement, recorded tests and a manual check. **Details** keeps the underlying paths and diff accessible. **Undo** checks for conflicts and asks for confirmation before making a revert commit. It applies to integrations recorded by Coevon.

### 连接编辑器

点**连接 AI 工具**选中工具并查看作用范围。Cursor 和 Windsurf 要确认后才写入；Claude Code 只显示手动配置。终端的 `connect` 默认只检测。例如，确认给 Cursor 配置后可用：

```powershell
coevon --repo . --map docs/arch-map.json connect --client cursor --apply
```

| 客户端 | 参数 | 本版本的连接范围 |
| --- | --- | --- |
| [Cursor](https://cursor.com/guides/coding-agent-mcp) | `cursor` | 用户目录下的 `.cursor/mcp.json` |
| [Windsurf](https://grafana.com/docs/grafana/latest/ai-tools/mcp/clients/windsurf/) | `windsurf` | 用户目录下的 `.codeium/windsurf/mcp_config.json` |
| [Claude Code](https://code.claude.com/docs/en/mcp) | `claude` | 查看当前项目的只读配置并手动添加；Coevon 不启动 Claude Code |

Cursor 和 Windsurf 的用户配置会让其他窗口也能通过这个只读连接查询本项目。已有文件会先备份。遇到同名但不同的连接时会停止，不会自动替换。连接绑定地图、项目和当前 Coevon 可执行文件的位置。配置后在工具里重新加载并核对。编辑器自身的写入能力受其自己的权限设置控制。

Claude Code 的只读配置也可由终端打印；这条命令不启动 Claude Code，也不改它的配置。请用你信任的方式手动接入：

```powershell
coevon --repo . --map docs/arch-map.json mcp-config --agent "Claude Code" --read-only
```

### 哪些关系可以看到

对 React 和 Next.js，地图会检查实际使用的组件和导入函数。局部参数或变量与导入的名称相同时，会按作用域区分。Next.js Pages API 只有默认导出时，可以显示路径，暂不推断 HTTP 方法。

对 Express、FastAPI 和 Flask，地图会沿直接导入的路由对象查找注册位置。比如主程序注册了前缀 `/api`，另一个文件注册了 `/v1/orders`，地图会用 `/api/v1/orders` 匹配前端请求。点开依据可以核对这两处代码，也可以搜文件或路径。一个路由被重复挂载、前缀由运行时生成、间接导出等情况可能无法识别。

### Static coverage

The scanner uses Tree-sitter for TS/JS, JSX/TSX and Python. It follows local component imports, a subset of literal TypeScript path aliases, direct calls to imported helpers, static HTTP methods and routes. It recognizes common React, Next.js, Express, FastAPI and Flask patterns. It skips ambiguous handlers. Dynamic mounts and generated URLs may be missing. A draft may surface additional tracked web files as read-only evidence. File reads are limited to 1 MiB each and 64 MiB total for source code. Discovery examines up to 2,000 extra tracked web files. Each impact list is capped at 250 groups.

### Windows desktop smoke test

Use PowerShell 7.4 or later in an interactive Windows session. Set `$publish` to the folder containing `coevon-desktop.exe`, `coevon.exe` and `coevon-host.exe`.

```powershell
./packaging/windows/feature-map-smoke.ps1 -Desktop (Join-Path $publish 'coevon-desktop.exe')
```

The test opens an isolated sample with default settings. It checks that all features start locked, selecting the orders API leaves its callers locked, the checkout impact is visible and Details opens the code view. It leaves a screenshot in the temporary sample folder. It never starts an agent.
