# Coevon 的界面文字，中文是原文。每种语言一个文件，编号相同；窗口和后台服务读同一份。
# 写法：说人话，说清怎么办（v3.4 第五批的文案规矩）。

app-name = Coevon

## 功能地图
nav-guide = 功能地图
nav-guide-tip = 看懂项目，选出允许 AI 修改的功能
guide-intro = 点亮要改的功能，其他功能保持锁定。看详情可追到源码。
guide-count = 共 { $count } 项
guide-search = 搜索功能、页面或文件
guide-plan = 这次改什么
guide-locked = 所有功能都已锁定。先选一个。
guide-green = 可改
guide-red = 已锁定
guide-lock = 锁定这个功能
guide-unlock = 允许 AI 在试运行副本里改这个功能
guide-readonly = 仅查看
guide-allowed = 允许修改 { $names }
guide-affects = 可能影响 { $names }
guide-handles = 处理来自 { $names } 的请求
guide-shows = 页面上用到了 { $names }
guide-requests = 向 { $names } 发送请求
guide-page-name = { $name }页面
guide-api-name = { $name }接口
guide-check = 可能影响{ $names }，改完后请一起检查。
guide-affected-all = 查看可能受影响的全部功能 · { $count }

guide-goal = 你希望改成什么样？
guide-original = 这次的目标
guide-placeholder = 例如，付款成功后只发一封确认邮件
guide-trial = 试运行
guide-undo = 一键撤销
guide-undo-tip = 先检查冲突。你确认后才撤销已合入的改动。
guide-undo-pick = 撤销哪次改动？
guide-undo-preview = 检查能否撤销
guide-nothing = 还没有可撤销的合入记录
guide-preview-note = 先在副本里改。你确认合入后，原项目才会更新。
guide-details = 查看详情
guide-raw = 导出完整 Git 差异
guide-raw-saved = 差异已保存在任务文件夹
guide-evidence = 查看依据
guide-inspect-map = 完整代码图
guide-clear = 重新锁定全部
guide-reading = 正在整理功能和页面…
guide-empty = 没找到匹配的功能。可以打开完整代码图查看。
guide-more = 再看其余 { $count } 项
guide-file-count = 允许改动的文件 · { $count }
guide-locked-files = 仍锁定的共享文件
guide-stays-locked = 与 { $names } 共用的文件仍锁定。
guide-shared-only = 有选中的功能没有可修改的文件。请检查共享文件，或取消选择该功能。
guide-shared-file = { $file } 仍由其他功能锁定。请重新确认范围。
guide-no-links = 目前没找到其他关联功能，仍需实际验证。
guide-incomplete = 有 { $skipped } 个文件未解析，{ $unmatched } 个引用未匹配。影响范围可能不完整。
guide-limited = 这里只显示部分关联。请到完整代码图复核。
guide-not-mapped = 源码里找到了这项功能，原图还没有标注它。可查看代码，暂不能在这里授权修改。
guide-pin = 加入地图
guide-pin-info = 仅在下方地图中记录这个文件，不改源代码。保存后会锁定全部功能，保留你填写的目标。
guide-pin-inside = 这张地图在项目内，会留下一处未提交的地图改动。
guide-pin-added = 已加入地图。需要试改时，再点“已锁定”。
guide-stale = 地图已更新，请重新打开项目。
guide-unavailable = 暂时无法整理功能。可以先查看完整代码图。
guide-retry = 重新读取
guide-enable = 启用安全试运行
guide-enable-note = 开启任务检查后，Coevon 会在独立副本里安排修改，并在合入前核对范围和审查结果。
guide-confirm = 确认本次试运行
guide-confirm-copy = 创建试运行副本
guide-copy = 原项目保持不变
guide-confirm-note = 创建副本后，在任务中启动 AI。越界改动不能通过验收。
guide-role-details = 选择模型、验收方式和文件
guide-review-pending = 请先处理上一次尚未确认的任务。
guide-note-required = 请用 1 至 2000 个字写下这次想改什么。

guide-explain = 让 AI 讲明白
guide-explain-tip = 先在对话中预览材料、选择模型。点发送才会调用模型，可能产生费用。
guide-explain-which = 想了解哪个功能？不用解锁。
guide-draft = 预览提问
guide-keep-draft = 已保留当前对话。请先检查草稿、正在进行的回复和已附加的文件。
guide-prompt = 请用日常用语解释 { $names }。每个功能给出短名称、用户能做什么、修改后可能影响哪些页面或操作，以及怎么点一次就能验收。只根据附带资料，标明出处和不确定之处。请勿修改文件。

guide-report = 验收单
guide-clean = 已核对，改动都在允许范围内。
guide-unknown = 还没确认改动是否都在允许范围内。
guide-scope-error = 范围检查未通过，请展开详情核对原因。
guide-stop = 已拦截合入
guide-resolve = 先还原未授权的改动
guide-preflight-failed = 还没创建副本
guide-preflight-help = 本机未通过工具或权限检查。展开详情查看原因，再检查下方的工具和验收方式。
guide-switch-help = 当前工具没有通过文件隔离检查。换用 Codex 后会重新检查，不会启动模型或更改默认设置。
guide-switch = 本次让 Codex 负责{ $role }
guide-preflight-ok = 本机检查通过。创建副本不会启动 AI。
guide-outside = 试运行改动了未获授权的【{ $names }】。请先检查详情。
guide-changed = { $names } 涉及 { $count } 个改动文件
guide-file-change = 改动了 { $count } 个文件
guide-said = 执行者说明 · { $note }
guide-no-tests = 这次没有指定自动测试，请手动验收。
guide-failed = 未通过的测试 · { $names }
guide-test-count = 已有通过证据的检查 · { $passed } / { $total }
guide-manual = 请在测试环境试一次“{ $names }”，对照目标核对结果，再试一次原来能正常完成的操作。
guide-page-check = 在测试环境打开 { $page }，试一次“{ $names }”，刷新页面后核对结果。

guide-connect = 连接 AI 工具
guide-editor-pick = 选择本机工具
guide-global = 将更新你的个人配置。此工具的所有窗口都能通过 Coevon 只读查询这个项目。已有的配置文件会先备份。
guide-local = 仅为你在这个项目中配置 Claude Code。连接后可通过 Coevon 只读查询。
guide-editor-none = 未找到 Cursor、Windsurf 或 Claude Code。请先安装并启动其中一个，再重新打开此窗口。
guide-editor-save = 配置只读连接
guide-editor-saved = 配置已保存。请在工具里重新加载并确认启用 Coevon。
guide-editor-same = 已配置这个项目，未重复写入。
guide-backup = 原配置备份在 { $file }
guide-editor-missing = 没有找到这个工具，请先确认安装位置。
guide-editor-home = 无法确定当前用户的主目录。
guide-editor-invalid = 无法安全更新这个配置文件，已保留原内容。请检查路径和 JSON 格式。
guide-editor-conflict = 已有其他 Coevon 连接，或配置刚被改动。没有覆盖原设置。
guide-editor-claude = Coevon 不会为配置自动启动 Claude Code。用 mcp-config 查看本项目的只读配置，再通过你信任的方式手动添加。

guide-topic-refund = 退款
guide-topic-checkout = 结账
guide-topic-login = 用户登录
guide-topic-payment = 支付
guide-topic-email = 邮件
guide-topic-order = 订单
guide-topic-cart = 购物车
guide-topic-search = 搜索
guide-topic-profile = 个人资料
guide-topic-settings = 设置
guide-topic-database = 数据库

## 导航
nav-explore = 架构探索
nav-work = 人机协作
nav-graph = 全图
nav-flow = 流程
nav-modules = 接口
nav-todo = 待办清单
nav-changes = 改动
nav-tasks = 任务中心

## 标题栏
title-decisions = 待你决定
title-decisions-count = { $count ->
    [0] 待你决定，暂无
   *[other] 待你决定，{ $count } 项
}
title-business = 提业务需求
title-open-project = 打开项目
title-switch-project = 切换项目：{ $name }

## 更多
menu-more = 更多
menu-open-project = 打开项目…
menu-open-map = 打开地图文件…
menu-reload = 重新读取
menu-choose-repo = 指定代码仓库…
menu-reveal = 在资源管理器中显示
menu-roles = 角色与模型
menu-agents = 工作区 Agent
menu-activity = 提问、地图提案与函数归类
menu-extensions = 扩展
menu-strict = 严格流程：业务需求、派工、逐条验收
menu-appearance = 外观
menu-theme-system = 跟随系统
menu-theme-light = 浅色
menu-theme-dark = 深色
menu-motion = 动效
menu-motion-system = 跟随系统动画设置
menu-motion-on = 开启动效
menu-motion-reduced = 减少动效
menu-language = 语言 · Language
menu-language-system = 跟随系统
menu-keys = 键盘快捷键

## 改动
changes-files = { $count } 个文件有改动

## 后台服务
host-strict-off = 严格流程没有打开。在“更多 › 扩展”里打开以后再试。
host-language-unknown = 不认识这种语言，界面还用原来的语言。

## 提示
nav-graph-tip = 全图（Ctrl+1）
nav-flow-tip = 流程（Ctrl+2）
nav-modules-tip = 接口（Ctrl+3）
nav-todo-tip = 待办清单（Ctrl+4）
nav-changes-tip = 还没提交的改动，谁改的都算（Ctrl+5）
nav-tasks-tip = 任务中心（Ctrl+6）
title-decisions-tip = 等你处理的事，点一项就到处理它的地方（Ctrl+J）
title-business-tip = 用业务语言说明要什么，先得到可以审阅的方案（Ctrl+N）
title-open-project-tip = 打开一个项目
title-project-tip = { $name }：切换项目或打开另一个项目
title-pane = 右栏：属性与对话
title-pane-tip = 右栏：属性与对话（Ctrl+I）
title-search = 搜索步骤、接口、文件或函数
menu-open-project-tip = 选代码所在的文件夹：有地图就打开，没有就从代码起草一张，不调用模型
menu-open-map-tip = 地图单独存放、不在代码文件夹里时
menu-choose-repo-tip = 地图不在代码仓库里时，选择它对应的仓库
menu-strict-tip = 加上任务中心和提业务需求；地图、待办和改动照旧
menu-language-tip = 界面文字的语言；地图里的文字是项目自己的，不跟着换

## 改动页
list-sep = 、
changes-title = 改动
changes-reading = 正在读代码
changes-reading-said = 读完以后，这个仓库里还没提交的改动会按步骤列在这里。大的仓库要几十秒。
changes-unseen = 现在看不到改动
changes-none = 还没有改动
changes-none-said = 你或者任何 Agent（Claude Code、Codex、Cursor……）在这个仓库里改了代码、还没提交，几秒内就会列在这里，图上那一步会出现“有改动”。
changes-sub = { $files } 个文件有改动 · 落在 { $steps } 步
changes-sub-outside = {" "}· { $count } 个文件在地图外
changes-pulled-said = { $files } 个文件 · 落在 { $steps } 步
changes-pulled-outside = {" "}· { $count } 个在地图外
changes-pulled = 刚拉取的改动
changes-seen = 知道了
changes-seen-tip = 图上的标记随之去掉
changes-on-map = 在图上看
changes-on-map-tip = 在全图上选中这一步
changes-last-order = 上一张单子：{ $label }
changes-order-scope = 它的范围是 { $files } 个文件。复制下一张单子时换成新的范围。
changes-out-of-scope = 范围外有 { $count } 个文件被改了
changes-out-of-scope-tip = 单子只让 Agent 改它列出的文件；范围外的改动请单独看一眼。
changes-in-scope = 改动都在单子范围内
changes-no-function = 不在任何函数里的改动
changes-lines = { $file } · 第 { $from }–{ $to } 行
changes-outside-order = 单子范围外
changes-see-code = 看代码
changes-see-code-tip = 到这个函数里，看它的代码和谁调用它
changes-open-file = 打开文件
changes-off-map = 地图外的改动
changes-off-map-said = 这些文件改了，但不属于地图上的任何一步。
changes-check-problems = 地图核对有 { $count } 处问题
changes-check-said = 多半是函数改了名或者挪走了，地图上的代码位置找不到。把这张单子交给 Agent，它交回的地图更新会一条条列在地图上方，由你决定要哪些。
changes-copy-follow = 复制更新地图的单子
changes-copy-follow-tip = 复制给 Agent：让地图跟上代码

## 待办清单
todo-tab = 待办
todo-history-tab = 改动记录
todo-copy-selected = 复制所选条目
todo-copy-selected-tip = 复制勾选的条目（Ctrl+Shift+C）
todo-clear = 清空
todo-clear-tip = 移除清单里的全部条目
todo-strict-on = 打开严格流程
todo-strict-on-tip = 在“更多 › 扩展”里也能打开或关上
todo-title = 待办清单
todo-strict-tasks = 这个项目有 { $count } 个任务记录，属于严格流程。
todo-selected = 已选 { $selected } / { $total }
todo-empty = 待办清单是空的
todo-empty-said = 在地图上选中步骤后点“加入待办”，也可以在对话里生成方案再转到这里。
todo-go-graph = 去全图选步骤
todo-check-dispatch = 派工 { $item }
todo-check-select = 选中 { $item }
todo-place = 在全图中定位 { $item }
todo-place-tip = 在全图中定位
todo-not-on-map = 这条内容还没有关联地图上的步骤。
todo-approved-change = 已批准的地图变更
todo-plan-item = 业务方案条目
todo-up = 上移 { $item }
todo-down = 下移 { $item }
todo-remove = 从清单中移除 { $item }
todo-role-tip = 负责这里的角色
todo-no-role = 没有归属角色
todo-no-role-tip = 派工前需要先明确由谁负责
todo-places = { $count } 处
todo-writes-map = 会更新地图
todo-keeps-map = 不改地图
todo-fix-map = 补地图
todo-draw-map = 画地图
todo-map-only-tip = 只改地图文件。完成后作为一份地图更新给你审，审过才生效
todo-steps = { $count } 步
todo-note-placeholder = 改动说明：现在哪里不好，要改成什么
todo-note-name = { $item } 的改动说明
todo-approved-fixed = 这是已批准的内容，不能在这里改写。要修改请重新提交提案。
todo-raw = 查看原始数据
todo-files = 允许修改的文件（已补充 { $count } 个）
todo-files-placeholder = 补充仓库相对文件，每行一项
todo-files-name = { $item } 允许修改的文件
todo-give = 复制给 Agent
todo-give-tip = 复制勾选的条目，合成一张带范围的单子（Ctrl+Shift+C）
todo-hand-over = 交给 Agent
todo-hand-over-said = 勾选的条目合成一张单子，带上范围：只改单子里列出的文件。粘贴给你的 Agent，Claude Code、Codex、Cursor 都行。
todo-pick-one = 先勾选至少一项。
todo-changes-show = Agent 改的时候，改到哪些步骤会显示在“改动”页。
todo-dispatch = 本次派工
todo-dispatch-empty = 勾选要派工的条目，这里会显示各角色的分工。
todo-review = 审阅并派工
todo-preparing = 正在核对任务范围…
todo-review-next = 下一步会列出每个角色的文件范围和发送内容。你确认后才会创建工作树。
todo-give-own-tip = 不派工，复制成一张带范围的单子给你自己的 Agent（Ctrl+Shift+C）
todo-pick-first = 先在待办清单里勾选要复制的内容。
todo-order-label = 待办清单 { $count } 条
todo-copied = 已复制 { $count } 条待办。
todo-copied-paste = 已复制 { $count } 条待办，粘贴给 Agent 即可。
todo-remove-ask = 移除 { $item }？
todo-remove-said = 这条的说明和范围也会一起移除，不能恢复。
todo-remove-do = 移除
todo-clear-ask = 清空待办清单？
todo-clear-said = 清单里的 { $count } 条会全部移除，不能恢复。
todo-history-empty = 还没有改动记录
todo-history-empty-said = 任务合入或手动记录改动后，会按时间列在这里。
todo-more = 更多记录
todo-qa = 问：{ $question }
    答：{ $answer }
todo-no-note = 没有说明
todo-locate = 定位 { $id }

## 页面标题
header-stages-steps = { $stages } 段 · { $steps } 步
header-modules = { $modules } 个接口模块 · { $links } 条连接
header-graph-tip = 主路从左到右排开；接口放在最常用它的那一段下面
header-flow-tip = 按执行顺序排列
header-all-edges = 全部连线
header-all-edges-tip = 画出每个步骤和接口之间的连线
header-requirements = 需求状态
header-requirements-tip = 在步骤上标出它所属需求的状态：进行中、等你决定、没通过、已完成
header-add-module = 添加接口
header-add-module-name = 添加接口模块

## 组装托盘
tray-empty = 还没有加步骤：在别的仓库的步骤上点“加到新项目…”
tray-count = { $steps } 步 · 已落地 { $landed } 步
tray-project = 新项目「{ $name }」
tray-open = 打开
tray-open-tip = 打开新项目的地图
tray-next = 下一个没落地的：{ $id }
tray-next-tip = 代码还没放进新项目的那一步
tray-undo = 撤销
tray-undo-tip = 撤销上一次组装操作（Ctrl+Z）
tray-redo = 重做
tray-redo-tip = 重做（Ctrl+Y）
tray-copy = 复制组装单
tray-copy-tip = 只列每个模块要带走的文件和函数，交给你的 Agent
tray-name = 组装托盘
tray-undone = 已撤销：{ $what }
tray-redone = 已重做：{ $what }

## 在仓库组里找
library-empty-group = 仓库组还是空的。先在项目菜单的“仓库组”里加仓库。
library-placeholder = 名字、说明、函数名，中文英文都行
library-title = 在仓库组里找
library-compare = 并排比较
library-compare-tip = 选两到四步，比大小、用到的接口、测试、被调用的地方和最近一次改动
library-close = 关闭
library-picked = 选了 { $count } 步
library-picked-max = ，最多比四步
library-picked-more = ，再选一步就能比
library-none = 没有找到。换个说法，或者用函数名试试。
library-found = 找到 { $count } 处
library-kind-stage = 段
library-kind-step = 步骤
library-kind-module = 接口
library-tick = 比较 { $repo } { $id } { $title }
library-row-name = { $title }，{ $where }
compare-size = 大小
compare-size-said = { $files } 个文件 · { $functions } 个函数 · { $lines } 行
compare-interfaces = 用到的接口
compare-takes-from = 取自
compare-tests = 测试
compare-tests-said = { $count } 个测试文件提到它
compare-no-tests = 没有找到测试
compare-callers = 被调用
compare-callers-said = 约 { $count } 处
compare-changed = 最近改动
compare-license = 许可证
compare-no-license = 没有找到许可证文件
compare-share-alike = （要求同样开源）
compare-unknown-license = 有许可证文件，认不出是哪一种
compare-open = 打开
compare-open-tip = 打开这个仓库的地图，选中这一步
compare-open-name = 打开 { $repo } { $id }
compare-title = 并排比较
compare-approximate = 测试和被调用是按函数名在仓库里找的，是大概的数；行数按这一步代码所在的文件算。

## 仓库组
group-drop = 加入仓库组
group-cloning = 正在克隆…
group-checking = 正在检查更新…
group-pulling = 正在拉取…
group-not-here = 这台电脑上没有
group-dirty = 有还没提交的改动
group-diverged = 两边都有新提交
group-behind = 落后 { $count } 个提交
group-pulled = 刚拉来了新的提交
group-no-map = 还没有地图
group-latest = 最新
group-system = 系统图：仓库组里的仓库连起来看
group-system-tip = 每个仓库是一组，仓库之间的连接由代码推断（网络接口、消息），写着“可能是”的不确定
group-current = 当前：{ $name }
group-find = 在仓库组里找…
group-find-tip = 模块库：所有仓库的段、步骤和接口，按名字、说明、函数名找
group-manage = 管理仓库组…
group-start = 仓库组：几个仓库一起看…
group-missing-here = 这台电脑上找不到这个仓库。在仓库组里用它的 Git 地址克隆一份。
group-added = 已加入仓库组：{ $names }。
group-no-git = { $names } 里没有 Git 仓库。
group-already = 这些仓库已经在仓库组里了。
group-add-folder = 添加文件夹…
group-add-folder-tip = 一个仓库，或者装着几个仓库的文件夹；也可以直接把文件夹拖进窗口
group-clone = 从 Git 地址克隆…
group-clone-tip = 用你本机的 Git 克隆，Coevon 不保存账号和令牌
group-check = 检查更新
group-check-tip = 问每个仓库的远程有没有新的提交，不改你的代码
group-pull-all = 全部拉取
group-pull-all-tip = 只做快进；有还没提交的改动、或两边都有新提交的仓库不动，并说明原因
group-hourly = 每小时检查一次
group-hourly-tip = 在后台问各仓库的远程有没有新的提交，不改你的代码；有新的会写在仓库旁边
group-save = 存成文件…
group-save-tip = 只有仓库的名字和 Git 地址，没有这台电脑上的路径；放进团队的仓库，别人打开就是同一组
group-load = 打开仓库组文件…
group-load-tip = 别人存的仓库组；这台电脑上没有的仓库会列出来，一键克隆
group-title = 仓库组
group-close = 关闭
group-said = 几个仓库一起看：每个仓库用自己的地图，在项目菜单里切换（Ctrl+Shift+1 到 9）。移出仓库组不会删文件夹。
group-empty = 仓库组还是空的。添加一个文件夹，或者从 Git 地址克隆。
group-row = { $name }（{ $short }）
group-row-current = { $name }（{ $short }） · 当前
group-open = 打开
group-open-tip = 打开这个仓库的地图
group-pull = 拉取
group-pull-tip = 只做快进
group-fetch = 克隆
group-fetch-tip = 用它的 Git 地址克隆到你选的文件夹
group-fetch-name = 克隆 { $name }
group-remove = 移出
group-remove-ask = 把 { $name } 移出仓库组？
group-remove-said = 只是从仓库组里拿掉，文件夹和里面的代码都不动。
group-remove-tip = 只从仓库组里拿掉，不删文件夹
group-open-name = 打开 { $name }
group-pull-name = 拉取 { $name }
group-remove-name = 移出 { $name }
group-map-only = 只看地图
group-map-only-name = { $name } 只看地图
group-map-only-tip = 很大的仓库用：显示它的地图，不读代码，省内存；改动页、下钻和系统图上的连接对它先关掉
group-url-placeholder = https://… 或 git@…
group-url = Git 地址
group-branch-placeholder = 分支（可以不填）
group-branch = 分支
group-clone-title = 从 Git 地址克隆
group-clone-where = 选放在哪…
group-cancel = 取消
group-clone-said = 用你本机的 Git 克隆。Coevon 不保存账号和令牌，需要登录时由 Git 自己处理。
group-cloning-said = 正在克隆 { $name }，好了会出现在仓库组里。
group-file-name = 仓库组
group-saved = 已存好。放进团队的仓库，别人打开就是同一组仓库。
group-still-missing = 这台电脑上还没有：{ $names }。在列表里点“克隆”。
group-all-here = 仓库组里的仓库这台电脑上都有。
group-drawing = 正在画系统图：读每个仓库的地图和代码，找它们之间的连接…
group-not-drawn = 系统图没画出来。
group-drawn = 系统图：{ $repos } 个仓库，{ $links } 条连接
group-drawn-maybe = ，其中 { $count } 条只是可能
group-drawn-lost = ；{ $count } 条连接落不到地图的步骤上
group-drawn-unread = ；{ $names } 只看地图，没有推断它的连接
group-drawn-end = 。

## 组装新项目
how-as-is = 原样用
how-rework = 改造
how-reference = 只参考
assembly-need-group = 先把这个仓库加进仓库组（项目菜单 › 仓库组），它的步骤才能加到新项目。
assembly-to-last = 加到上次的新项目：{ $name }
assembly-to-new = 新建一个项目…
assembly-name-placeholder = 新项目的名字（可以不填，用文件夹名）
assembly-name = 新项目的名字
assembly-add-title = 把 { $steps } 加到新项目
assembly-add-do = 加进去
assembly-cancel = 取消
assembly-add-said = 新项目的地图就是组装计划：每一步记下来自哪个仓库、当时的提交，之后可以写怎么用、加什么删什么。
assembly-same-file = { $id } 和 { $with } 都要带 { $file }：写单子前先定改名、合并还是只留一个
assembly-step-warning = { $id }：{ $said }
assembly-added-warn = 已加到 { $project }：{ $steps }。注意：{ $warnings }。
assembly-added = 已加到 { $project }：{ $steps }。打开它可以写处理方式、复制组装单。
assembly-warning-sep = ；
assembly-how = 怎么用
assembly-add = 要加的
assembly-remove = 要删的
assembly-reading = 正在读来源仓库的代码，算它要带的函数…
assembly-plan-title = { $id } { $title } 怎么用
assembly-save = 保存
assembly-from = 来自 { $source } 的 { $step }，提交 { $commit }。
assembly-functions = 要带的函数
assembly-cannot = 现在算不出来；组装单里会照常列出。
assembly-took = { $files } 个文件、约 { $lines } 行
assembly-took-needs = ；还调用来源里 { $steps } 的函数
assembly-took-end = 。去掉勾的不带过来。
assembly-function = { $file }  { $name }（第 { $from }–{ $to } 行）
assembly-keep = 带上 { $name }
assembly-writing = 正在写组装单：读每个来源仓库的代码，算每个模块要带走什么…
assembly-source-files = { $name } 的 { $files }
assembly-source-more = { $name } 的 { $files } 等 { $count } 个文件
assembly-source-changed = 来源仓库被改了：{ $said }。组装时不该动来源仓库，看一下是谁改的。
assembly-copied = 已复制组装单，粘贴给你的 Agent。它只该读单子上列出的文件。
assembly-order-label = 组装单
assembly-not-written = 组装单没写出来。
assembly-copy = 复制组装单
assembly-copy-tip = 只列每个模块要带走的文件和函数，交给你的 Agent

## Details pane
details-what-s-wrong-now = 现在哪里不好、要改成什么（可以留空，复制后再补）
details-notes = 说明
details-how-change = 怎么改
details-copy-change-order = 复制改动单
details-copy-change-order-paste = 复制改动单，粘贴给 Agent（Ctrl+C）
details-add-do = 加入待办
details-add-do-list-hand = 加入待办清单，之后一起交给 Agent（Ctrl+Enter）
details-preview-change-order = 预览改动单
details-goals-pick-any = 目标（可多选）
details-write-change-order = 写改动单
details-properties = 属性
details-click-step-or-interface = 点一个步骤或接口，看它的代码和改它会波及哪里。
details-how-do-i-select = 怎么选多个？
details-shift-click-select-run = 按住 Shift 再点，选中一段；按住 Ctrl 再点，逐个加选。
details-text = ：{ $note }
details-interface-module = 接口模块 · { $group } · { $kind }
details-from = {" "}· 来自 { $source }
details-enter-step = 进入这一步
details-enter-interface = 进入这个接口
details-see-functions-in-step = 看这一步里的函数和它们之间的调用（也可以双击它，或按回车）
details-see-functions-use-or = 看用到它的函数（也可以双击它，或按回车）
details-stage-reviewed = { $id } 段看过了
details-you-ve-looked-at = 这一段的分法和步骤你看过了，不再标草图
details-draft-worked-out-from = { $id } { $name } 是由代码推出的草图，还没有人审过。
details-functions = 函数
details-lines = { $file } · 第 { $line }–{ $end } 行
details-line = { $file } · 第 { $line } 行
details-back-map-with-selected = 回到全图，选中 { $id }
details-belongs = 属于
details-function-isn-t-in = 这个函数不在地图的任何一步里。
details-agent-changing-function = Agent 正在改这个函数。
details-function-has-changes-not = 这个函数有还没提交的改动。
details-ask = 问一问
details-ask-about-function-step = 带着这个函数和它所在的步骤去问
details-copy-change-order-for = 复制一份写到这个函数的改动单，粘贴给你的 Agent
details-add-do-list-under = 加到待办清单，挂在它所属的步骤上
details-open-in-vs-code = 在 VS Code 中打开
details-code = { $str } 的代码
details-code-2 = 代码
details-only-first-200-lines = 只显示前 200 行；完整的在 VS Code 里看。
details-none = 无
details-no = 没有{ $label }
details-previous-step = 上一步
details-next-step = 下一步
details-waiting-for-you = 待你处理
details-text-2 = { $asks } 件
details-count = { $count } 处待核对
details-no-code-marked = 没标代码
details-text-3 = { $count } 个
details-found-automatically = 自动找到：{ $at }
details-written-in-map = 地图里写明的
details-conditions = 运行条件
details-facts = { $facts } 项
details-agent-work = Agent 工作
details-working = { $working } 个任务
details-none-2 = 没有
details-acceptance-criteria = 验收标准
details-not-written-yet = 还没写
details-total = { $total } 项都写了
details-written = 写了 { $written } 项，共 { $total } 项
details-history = 历史
details-count-2 = { $count } 条
details-used-by = 用到它
details-no-steps = 没有步骤
details-settings = 配置
details-run-evidence = 运行证据
details-evidence = { $evidence } 条
details-taking-brings = 拿走它要带
details-files = { $files } 个文件 · 约 { $lines } 行
details-open-see = 点开看
details-reach = 影响范围
details-reaches-nothing-else = 不波及别处
details-reach-2 = { $reach } 处
details-no-code-location-recorded = 还没有登记代码位置。
details-working-out = 正在算…
details-can-be-worked-out = 代码读完以后才能算，稍后再点开。
details-files-2 = { $files } 个文件、约 { $lines } 行、{ $t } 个函数
details-uses-outside = ；用到 { $outside } 个库函数
details-also-needs-these-steps = ；还要用到这几步：
details-depends-on-no-other = ；不依赖别的步骤。
details-can-t-be-worked = 现在算不出来。
details-timing = 时序
details-state = 状态
details-settings-2 = 设置
details-records = 记录
details-pins = 引脚
details-interrupts = 中断
details-priority = { $get }  优先级 { $get2 }
details-no-step-uses-yet = 还没有步骤用到它。
details-via = 经由
details-attached = 挂着
details-requirements = 需求（{ $count }）
details-version = 第 { $version } 版
details-item-by-item-review = 逐条验收 { $passed }/{ $total }
details-n-r =
    {""}
    另有 { $r } 条
details-acceptance-conditions = 验收条件
details-not-dispatched-yet = 还没有派工。
details-version-2 = 第 { $version } 版 · { $titled }
details-task-dispatched-from-version = 按第 { $version } 版派出的任务
details-view-task = 查看任务
details-view-task-2 = 查看任务：{ $name }，{ $state }
details-open-questions = 待答问题（{ $count }）
details-answer-sent = 已提交回答
details-related-map-proposals-waiting = 相关待批地图差异提案（{ $count }）
details-proposal-handled = 提案已处理
details-code-changed-so-old = 代码改过，旧结果已过期，不算通过；重新跑测试并导入后才会变回红或绿。
details-some-bound-tests-failed = 绑定的测试中有失败或错误，本次不通过。
details-all-bound-tests-pass = 绑定的测试在当前代码下全部通过。
details-state-no-results-imported = 状态：绑定的测试尚未导入结果。
details-review = 验收{ $result }：{ $checkLabel } · { $reason }
details-claimed-agent-says = 认领（Agent 说）：
details-latest-progress-agent-says = 最新进度（Agent 说）：
details-code-changed-so-old-2 = 代码改过，旧结果不算通过；重新跑测试并导入后才会变回红或绿。
details-no-results-imported-yet = 绑定的测试还没有导入结果。
details-latest-review = 最近一次验收
details-no-agent-says-s = 没有 Agent 说它在做这一步。
details-past-decisions = 历史决策（{ $count }）
details-q = 问：
details-options = 选项：
details-text-4 = 答：
details-your-note = 你的记录
details-question = 提问
details-asked = { $provider } 提问
details-asked-in-task = 在任务「{ $named }」里问的
details-asked-in-task-2 = 在一个任务里问的
details-also-on = 也挂在 { $join }
details-how-are-these-criteria = 怎么用这些标准？
details-they-re-written-on = 写在这一步上，随地图保存。验收时逐条判定通过、不通过或无法判定；没写标准的步骤按通用的交付标准验收。
details-save-acceptance-criteria = 保存验收标准
details-there-are-changes-not = 有没写进地图的修改。
details-map-changed-or-step = 地图已经换了，或者这一步已不在地图里，没有保存。已填的内容还在。
details-writing-map = 正在写进地图…
details-written-map-stays-after = 已写进地图，重新打开后仍在。
details-not-saved-what-you = 没有保存，已填的内容还在：
details-reload-press-save =
    {""}
    地图重新读取（可按 F5）后再按一次保存。
details-no-tests-bound-yet = 还没绑定测试。绑定 JUnit 报告里的用例后，导入的结果按步骤显示红、绿或过期。
details-count-3 = 绑定了 { $count } 个用例：任一失败为红，全部通过为绿；代码改过后旧结果标成过期，不算通过。
details-bound-tests-one-per = 绑定的测试（每行一个，写 JUnit 里的 classname::name）
details-save-bindings = 保存绑定
details-import-test-results = 导入测试结果
details-junit-xml-file-in = 工作区里的 JUnit XML，如 build/test-results.xml
details-import = 导入
details-written-map = 已写进地图。
details-importing = 正在导入…
details-imported-refreshing-red-green = 已导入，正在刷新图上红绿状态。
details-not-imported = 没有导入：
details-saved-with-time-was = 按挂上的时间保存，原样显示。
details-open-code = 打开代码 { $a }
details-open = 打开 { $fullPath }
details-copy-code-location = 复制代码位置 { $a }
details-code-location-copied = 已复制代码位置
details-copy-code-location-2 = 复制代码位置
details-anchors = 还有 { $anchors } 处
details-count-4 = { $count } 项 · { $join }
details-one-continuous-run = {" "}· 连续的一段
details-code-count = 代码（{ $count } 个文件）
details-trace-along-data-control = 沿数据和控制流追踪
details-text-5 = { $text } { $n } 处
details-trace-n = 追踪{ $text }，{ $n } 处
details-what-changing-would-reach = 改这里会波及哪里（D）
details-what-depends-on-u = 这里依赖什么（U）
details-downstream = 下游
details-upstream = 上游
details-level = 第 { $key } 层：{ $join }{ $ids }
details-in-all = {" "}等 { $count } 处

## Map data
mapdata-model = ，模型 { $modelText }。
mapdata-claude-code-sends-list = Claude Code 经 Proxy Guard 把清单和执行所需的项目内容发给 Anthropic
mapdata-gemini-agy-sends-list = Gemini（agy）把清单和执行所需的项目内容发给 Google（不经过 Claude Proxy Guard）
mapdata-codex-sends-list-project = Codex 把清单和执行所需的项目内容发给 OpenAI
mapdata-runs-list = { $displayName } 执行清单
mapdata-claude-code-sends-plan = Claude Code 经 Proxy Guard 把方案和执行所需的项目内容发给 Anthropic
mapdata-gemini-agy-sends-plan = Gemini（agy）把方案和执行所需的项目内容发给 Google（不经过 Claude Proxy Guard）
mapdata-codex-sends-plan-project = Codex 把方案和执行所需的项目内容发给 OpenAI
mapdata-carries-out-plan = { $displayName } 执行方案
mapdata-text = { $label }（{ $agentName }）
mapdata-map-empty = 地图是空的

## Change orders: how to change, and what for
action-optimize = 优化这一段
action-change = 改做法
action-before = 在前面加一步
action-after = 在后面加一步
action-config = 改接口配置
action-remove = 去掉
action-ask = 先问清楚
goal-accurate = 更准
goal-faster = 更快
goal-cheaper = 更省钱
goal-steadier = 更稳
goal-lighter = 更省资源
goal-maintainable = 更好维护

## Tasks
tasks-read-tasks-again = 重新读取任务
tasks-phases = 阶段
tasks-you = 你
tasks-pick-task = 选择一个任务
tasks-task-s-progress-its = 这里会显示任务的进展、证据和需要你决定的事。
tasks-no-tasks-yet = 还没有任务
tasks-in-do-list-tick = 在待办清单勾选条目，点“审阅并派工”。确认后，任务会出现在这里。
tasks-open-do-list = 打开待办清单
tasks-couldn-t-read-tasks = 任务读取失败：{ $error }
tasks-project-has-no-tasks = 这个项目还没有任务。
tasks-text = { $count } 个任务
tasks-waiting-for-you = 待你决定（{ $count }）
tasks-in-progress = 进行中
tasks-waiting-for-you-2 = 等你处理
tasks-finished = 已结束
tasks-older-task = 旧版任务
tasks-record-only = 只能查看记录
tasks-requirement = 需求：{ $goal }{ $wanted }
tasks-round = 第 { $n } 轮
tasks-text-2 = { $title }（还有 { $more } 件）
tasks-text-3 = { $id } { $card }{ $origin }
tasks-waiting-for-you-3 = ，待你决定：{ $title }
tasks-text-4 = ，还有 { $more } 件
tasks-back-task-list = 返回任务列表
tasks-round-2 = 第 { $attempt } 轮
tasks-open-task-worktree-in = 用 VS Code 打开任务工作树
tasks-open-in-file-explorer = 在资源管理器中打开
tasks-worktree-folder-no-longer = 工作树文件夹已不存在。
tasks-copy-worktree-path = 复制工作树路径
tasks-worktree-path-copied = 已复制工作树路径
tasks-task-questions-map-proposals = 任务提问、地图提案与函数归类
tasks-hand-over-phase = 阶段接力…
tasks-send-back-start-new = 退回并新开一轮…
tasks-copy-task-summary = 复制任务摘要
tasks-external-tracker-reference = 外部台账引用…
tasks-past-task-records = 历史任务记录
tasks-more-task-actions = 更多任务操作
tasks-from-requirement-version = 来自需求 · 第 { $version } 版
tasks-task-does = 这个任务做：
tasks-older-task-2 = 这是旧版任务
tasks-you-can-see-its = 可以查看它的记录和当前差异，不能在这里继续执行。
tasks-now = 现在
tasks-no-new-action-yet = 还没有收到新的动作
tasks-step-quick-runs-end = 这一步很快，需要完整执行，不能中途停止。
tasks-what-do-now = 现在该做的事
tasks-who-s-next-which = 下一步该谁、按哪个按钮，都写在这里。每一步都要你点头才会往下走。
tasks-stopping = 正在停止…
tasks-stop-keep-worktree = 停止并保留工作树
tasks-check-unfinished-runs = 核对未结束的执行
tasks-start-new-round = 新开一轮…
tasks-review-what-will-be = 审阅合入内容
tasks-revert-merge = 撤回这次合入…
tasks-first-prepares-revert-commit = 先准备一个还原提交给你审，你确认后才会改动目标分支
tasks-go = 转到 { $next }
tasks-start = 启动 { $provider }
tasks-start-independent-review = 启动独立验收
tasks-review-by-hand = 人工验收
tasks-review-by-hand-2 = 进行人工验收
tasks-phase-s-usage = 这个阶段的用量：{ $text }
tasks-review-you = 验收：你
tasks-review = 验收：{ $job }（{ $checker }）
tasks-review-2 = 验收：{ $checker }
tasks-phase = 阶段 { $role } { $state }，{ $duty }
tasks-text-5 = { $role }：{ $duty }
tasks-changed-files = 改动文件
tasks-no-changes = 没有改动
tasks-text-6 = { $n } 个文件
tasks-none-out-bounds = { $files }，没有越界
tasks-some-out-bounds = { $files }，有越界
tasks-running = 执行中
tasks-not-yet = 还没有
tasks-passed = 通过
tasks-sent-back = 退回
tasks-waiting-for-your-review = 等你验收
tasks-not-reviewed-yet = 还没验收
tasks-progress = 进展
tasks-check = 核对
tasks-setup = 设置
tasks-activity = 活动流
tasks-no-records-yet = 还没有记录
tasks-pages = 共 { $pages } 页
tasks-text-7 = { $log } 条
tasks-delivery-note = 交付单
tasks-delivered = 已交付
tasks-not-delivered-yet = 还没交付
tasks-review-evidence = 验收证据
tasks-red-lines = 红线
tasks-text-8 = { $total } 条都通过
tasks-passed-2 = { $total } 条里 { $passed } 条通过
tasks-check-failed = 核对失败
tasks-checking = 核对中
tasks-not-checked-yet = 待核对
tasks-required-tests = 必需测试
tasks-text-9 = { $count } 项
tasks-item-by-item-review = 逐条验收
tasks-steps-compared = 步骤对照
tasks-not-compared-yet = 还没对照
tasks-comparing = 对照中
tasks-outside-plan = { $count } 步在计划外
tasks-all-within-plan = 都在计划内
tasks-frozen-settings = 冻结参数
tasks-set-at-dispatch-they = 派工时定下，不再变化
tasks-not-passed = 未通过
tasks-not-relevant-phase = 与本阶段无关
tasks-can-t-be-verified = 无法核验
tasks-no-verdict-yet = 还没有结论
tasks-needs-reason-at-sign = 签收时要写理由
tasks-reason-written = 已写理由
tasks-verdict-missing = 还缺结论
tasks-text-10 = { $count } 条都已核对
tasks-checked = { $count } 条里 { $done } 条已核对
tasks-task-has-no-item = 这条任务没有逐条验收：它来自手写的待办、技术计划或升级之前的版本。签收只看各阶段的验收结论。
tasks-when-does-item-pass = 怎么算通过？
tasks-item-passes-when-at = 至少一个阶段判为通过，并且没有阶段判为不通过，这一条才算通过。各阶段都判为无关或无法核验的，签收时要写明理由。
tasks-item = 第 { $key } 条
tasks-no-phase-has-given = 还没有阶段给出结论。
tasks-text-11 = { $role }：{ $verdictLabel }{ $v }
tasks-after-delivery-compares-steps = 交付以后，这里对照计划要动和实际动到的步骤。
tasks-comparing-steps-actually-changed = 正在对照实际动到的步骤…
tasks-find-step-on-map = 在地图上找到这一步
tasks-none = 没有。
tasks-clear-marks-on-map = 取消地图上的标记
tasks-see-these-steps-on = 到地图上看这些步骤
tasks-what-if-steps-outside = 计划外会怎样？
tasks-steps-changed-outside-plan = 计划外动到的步骤只是提示，不会拦下签收；改了不该改的文件，仍然按红线处理。
tasks-item-2 = 第 { $key } 条：{ $text }
tasks-why-item-can-be = 为什么这一条可以不经验证就签收
tasks-these-items-weren-t = 这几条没有经过验证，签收要写理由
tasks-write-reason-sign-off = 写好理由并签收
tasks-every-phase-judged-not = 各阶段都判为与本阶段无关或无法核验。写明理由后才能签收，理由会记进任务记录。
tasks-latest = 最新记录
tasks-newer = 较新记录
tasks-older = 较早记录
tasks-earliest = 最初记录
tasks-page = 第 { $page } 页，共 { $pages } 页
tasks-waiting-for-first-action = 正在等待第一条动作记录
tasks-text-12 =
    {""}
    另有 { $moreFiles } 个文件
tasks-see-raw-data = 查看原始数据 { $facts }
tasks-only-first-2-000 = 仅显示前 2000 字。
tasks-read-worktree-changes = 读取工作树差异
tasks-see-phase-s-changes = 查看阶段差异
tasks-files-phase-delivered = 这个阶段交付的文件
tasks-changes-are-read-once = 执行结束后会读取改动。
tasks-reading-actual-changes-since = 正在读取和派工时相比的实际改动…
tasks-no-changes-2 = 没有改动。
tasks-text-13 = 另有 { $changes } 个文件
tasks-phase-hasn-t-delivered = 这个阶段还没有交付。
tasks-text-14 = { $count } 个改动文件
tasks-passed-3 = 已通过
tasks-sent-back-2 = 已退回
tasks-round-3 = { $who } · 第 { $attempt } 轮
tasks-phase-hasn-t-been = 这个阶段还没有验收。
tasks-reason-for-passing-or = 验收或退回理由
tasks-say-what-you-checked = 写清核对了什么，或者要改什么
tasks-i-ve-checked-under = 我已核对“改动文件”里的 { $t } 个文件
tasks-choose-verdict = 选择结论
tasks-verdict-for-item = 第 { $key } 条的结论
tasks-basis-what-you-looked = 依据：看了什么、怎么判断的
tasks-basis-for-item = 第 { $key } 条的依据
tasks-mark-rest-as-passed = 其余各条判为通过，依据用上面的理由
tasks-pass-by-hand = 人工通过
tasks-send-back-by-hand = 人工退回
tasks-read-worktree-changes-first = 先读取工作树差异。人工验收只对你看过的内容有效。
tasks-check-changes-first-then = 先核对改动，再勾选上面一项。
tasks-every-acceptance-condition-needs = 每一条验收条件都要选结论、写依据。
tasks-fill-in-reason-first = 先填写理由。
tasks-one-item-was-judged = 有一条判为未通过，这个阶段只能退回。
tasks-checking-task-s-evidence = 正在核对任务证据…
tasks-red-lines-are-checked = 这一步做完后核对红线。
tasks-no-required-tests-were = 派工时没有设置必需测试。
tasks-tests-can-be-seen = 这一步做完后可以查看和运行测试。
tasks-couldn-t-read-test = 没能读到测试结果。
tasks-reading-test-results = 正在读取测试结果…
tasks-exit-code = 退出码 { $code }
tasks-report = 报告 { $getFileName }
tasks-archmap-s-own-map = 这是程序自带的地图核对，验收时会自动运行，不需要填写命令。
tasks-saved-command-contains-credentials = 已保存的命令包含凭据，这里不显示。可以执行原命令，或输入完整的新命令替换。
tasks-program = 程序
tasks-for-example-python = 例如 python
tasks-arguments = 参数
tasks-for-example-m-pytest = 例如 -m pytest -q
tasks-time-limit-in-seconds = 最长秒数
tasks-program-2 = 程序（{ $name }）
tasks-arguments-2 = 参数（{ $name }）
tasks-time-limit-in-seconds-2 = 最长秒数（{ $name }）
tasks-save-run = 保存并执行
tasks-enter-program-s-name = 请填写程序名，或者程序的完整路径。
tasks-can-t-find-program = 找不到程序“{ $name }”。请写它的完整路径，或者先把它装好。
tasks-arguments-have-unmatched-quote = 参数里有没配对的引号，请检查一下。
tasks-at-most-512-arguments = 参数不能超过 512 个，每个不能太长，也不能含有空字符。
tasks-run-again = 再执行一次
tasks-tests-can-only-run = 测试只能直接运行 .exe 程序。像 npm 这样的 .cmd 脚本，请把程序写成 node，参数写它要运行的脚本。
tasks-program-must-be-inside = 程序的路径要在项目文件夹里面，或者写完整路径。
tasks-text-15 = { $provider } · { $reviewModel } · { $s }
tasks-role = 角色
tasks-implementation = 实施
tasks-text-16 = { $provider } · { $model } · { $s }
tasks-review-3 = 验收
tasks-delivered-first = 先交付
tasks-allowed-files = 允许文件
tasks-frozen-at-dispatch-they = 派工时冻结，执行中不会变化。
tasks-see-frozen-prompt-settings = 查看冻结提示词与参数
tasks-update-note = 更新说明
tasks-commit-message = 提交说明
tasks-apply-map-update = 应用地图更新
tasks-apply-confirmed-map-update = 应用已确认的地图更新
tasks-commit-merge-update-external = 提交合入，并更新外置地图
tasks-commit-fast-forward-merge = 提交并快进合入
tasks-confirm-commit-fast-forward = 确认提交并快进合入
tasks-fill-in-message-first = 先填写说明。
tasks-target-branch = 目标分支 { $target }
tasks-merges-only-what-was = 只合入已经验收的内容
tasks-applies-only-confirmed-map = 只应用已经确认的地图更新
tasks-text-17 = { $count } 个变动文件
tasks-external-map-updated-too = 外置地图会一起更新
tasks-external-map = 外置地图
tasks-original-backed-up-task = 原件会先备份到任务目录。
tasks-see-map-changes = 查看地图差异
tasks-cancel-merge = 取消合入
tasks-revert-merge-2 = 撤回这次合入
tasks-can-t-revert-now = 现在不能撤回
tasks-text-18 = { $when }　{ $subject }
tasks-these-files-were-changed = 这些文件在合入之后又被改过。先处理好这些改动，再来撤回。
tasks-changes-target-branch = 会改动目标分支
tasks-revert-commit-added-on = 会在目标分支上加一个还原提交，把下面这些文件恢复到合入之前。工作区里没有提交的改动不会被碰。
tasks-merge-put-back-before = 会把这次合入恢复到合入之前。工作区里没有提交的改动不会被碰。
tasks-put-back = { $count } 个文件会恢复
tasks-external-map-also-goes = 外置地图也会恢复到合入之前的那一版，现在的文件会先另存一份。
tasks-revert-commit-will-say = 还原提交会写：
tasks-revert-commit-ordinary-commit = 还原提交是一个普通提交。以后需要时，可以用 Git 把它再还原回来。
tasks-why-you-re-reverting = 撤回的原因（记进任务日志）
tasks-for-example-after-release = 例如：上线后发现退款页显示错了
tasks-why-you-re-reverting-2 = 撤回的原因
tasks-confirm-reverting-merge = 确认撤回这次合入
tasks-merge-was-reverted = 已撤回这次合入
tasks-write-why-you-re = 先写撤回的原因。
tasks-usage = 用量：{ $line }
tasks-why-start-new-round = 为什么要新开一轮
tasks-say-what-needs-change = 写清哪里要改。这段话会交给下一轮的 Agent。
tasks-send-back-start-new-2 = 退回并新开一轮
tasks-new-round = 新开一轮
tasks-worktree-its-changes-are = 工作树和已有改动会保留。上一轮的交付和验收只作为记录，要重新交付和验收。
tasks-limits-for-new-round = 新一轮的上限：不动就沿用，改了就按新的算，清空就是不限。
tasks-no-limit = 不限
tasks-leave-empty-for-no = 留空表示不限
tasks-most-actions = 最多动作数
tasks-most-minutes = 最多分钟数
tasks-agent-hand-over = 接力 Agent
tasks-model-hand-over = 接力模型
tasks-reasoning-effort = 推理强度
tasks-model-default = 模型默认
tasks-why-hand-over = 交接原因
tasks-hand-over-phase-2 = 阶段接力 · { $role }
tasks-confirm-hand-over = 确认接力
tasks-pass-phase-another-agent = 把这个阶段交给另一个 Agent 继续。原因和交接内容会写入任务记录，验收方式不变。
tasks-tracker-name = 台账名称
tasks-task-number-or-link = 任务编号或链接
tasks-or-paste-reference-json = 或者粘贴引用 JSON
tasks-external-tracker-reference-2 = 外部台账引用
tasks-save-reference = 保存引用
tasks-import-json = 导入 JSON
tasks-reference-kept-only-on = 只在本机保存引用，不会联网同步。验收结论始终以 Coevon 的记录为准。
tasks-task-record = 任务记录
tasks-copy = 复制
tasks-copied-what-s-shown = 已复制所示内容
tasks-reading = 正在读取…
tasks-text-19 = {" "}等 { $count } 条
tasks-default-effort = 默认强度

## Kit
kit-working = 正在处理
kit-by-hand = 人工
effort-minimal = 最低
effort-low = 低
effort-medium = 中
effort-high = 高
effort-xhigh = 极高
effort-max = 最高
kit-you-implement = 你实施
kit-implements = { $who } 实施
kit-you-review = 你验收
kit-reviews = { $who } 验收
kit-job-reviews = { $job }（{ $checker }）验收
kit-duty-sep = ，
# Words a role's name holds, to pick its icon: the back end, design or the front end, the user.
role-word-backend = 后端
role-word-design = 设计
role-word-user = 用户
# The built-in roles (assets/team.json), shown in the person's language; a project that renames one keeps its words.
team-role-backend = 后端
team-role-design = 总设计、前端
team-duty-backend = 后端和实现：业务代码、测试、构建，验收通过后的部署和部署记录。不改前端，不替用户做产品取舍。严谨用在证明、修复、留记录上：检查发现问题默认修好或带标记放行，只在发出去收不回的地方拦，不为“万一”加关卡。改完用 touched、record 记到地图；段、步骤、接口的划分要变时在交付单里提，由总设计改地图结构。
team-duty-design = 整体结构和步骤划分（架构地图）、前端界面、给后端的交接文档，验收后端的每次交付，结果只有“通过”或“退回，附改动单”。不直接改后端代码：发现后端要改的，写成改动单交给后端。

## Run overlay
run-workspace = 本工作区
run-task = 任务「{ $named }」
run-task-2 = 一个任务
run-text = { $join }：{ $text }
run-in-plan-changed = 计划内，已动到
run-in-plan-not-changed = 计划要动，未动到
run-changed-outside-plan = 计划外动到
run-workspace-2 = { $agent } · 本工作区
run-task-3 = { $agent } · 任务「{ $of }」
run-reading = 读取
run-waiting-for-review = 待验收
run-not-passed = 不通过
run-can-t-tell = 无法判定
run-tests-pass = 测试通过
run-tests-fail = 测试失败
run-tests-expired = 测试过期
run-running = 运行中
run-waiting = 等待中
run-sent-back-redo = 退回待重做
run-passed-review = 已通过验收
run-done = 已完成
run-ran-end-no-verdict = 执行完，没有结论
run-stopped = 已停止
run-failed = 失败
run-merged = 已合入
run-running-2 = 运行
run-done-2 = 完成
run-waiting-2 = 等待
run-created = 已创建
run-inputs-outputs = 输入输出
run-what-takes-in-hands = 收什么、交出什么，格式和边界
run-invariants = 不变量
run-conditions-must-hold-at = 任何时候都必须成立的条件
run-performance-budget = 性能预算
run-limits-on-time-memory = 耗时、内存、调用次数的上限
run-things-must-never-do = 绝对不能做的事
run-approved-difference = 已批准差异{" "}
run-general-delivery-standard = { $key } · 通用交付标准
run-new-step-stage = 新步骤 { $id }（{ $field } 段）：{ $field2 }
run-new-interface-module = 新接口模块 { $id }：{ $field }
run-retire-step-moved = 退役步骤 { $id }，去向 { $field }
run-stage-s-handoff-becomes = { $field } 段的交接改为：{ $field2 }
run-text-2 = { $flag }{ $field } { $field2 } → { $field3 }
run-text-3 = ：{ $label }
run-kind = 类型 { $kind }
run-group = 分组 { $group }
run-code = 代码{" "}
run-modules = 模块{" "}
run-via = 经由{" "}
run-depends-on = 依赖{" "}
run-proposal-needs-at-least = 提案至少需要一条差异
run-difference-has-no-key = 有一条差异没有编号
run-difference-key-has-spaces = 差异编号 { $key } 含有首尾空格
run-difference-key-used-twice = 重复差异编号 { $key }
run-operation-in-change-isn = 改动 { $key } 里的操作“{ $op }”认不出来
run-change-has-content-isn = 改动 { $key } 里有认不出的内容：{ $join }
run-difference-has-no-id = 差异 { $key } 缺少编号 id
run-difference-s-id-has = 差异 { $key } 的编号含有首尾空格
run-difference-in-use-or = 差异 { $key }：{ $id } 已使用或已退役
run-difference-isn-t-valid = 差异 { $key }：无效的段或步骤编号 { $id }
run-difference-has-no-title = 差异 { $key } 缺少标题 title
run-difference-has-no-what = 差异 { $key } 缺少说明 what
run-difference-new-step-needs = 差异 { $key }：新步骤需要代码位置
run-difference-isn-t-valid-2 = 差异 { $key }：无效的模块编号 { $id }
run-difference-has-no-name = 差异 { $key } 缺少名称 name
run-difference-code-location-can = 差异 { $key }：代码位置不能为空
run-difference-code-location-must = 差异 { $key }：代码位置应在源码根内（{ $reference }）
run-difference-doesn-t-say = 差异 { $key } 缺少要退役的步骤编号 id
run-difference-step-can-t = 差异 { $key }：步骤 { $id } 不能退役
run-difference-handoff-refers-stage = 差异 { $key }：交接引用不存在的段
run-difference-has-no-handoff = 差异 { $key } 缺少交接内容 label
run-difference-needs-both-ends = 差异 { $key } 缺少流向两端 from、to
run-difference-remove-must-be = 差异 { $key }：remove 需要是或否
run-difference-unknown-kind-flow = 差异 { $key }：未知的流向种类 { $group }
run-difference-several-differences-change = 差异 { $key }：多条差异修改同一流向
run-difference-depends-on-must = 差异 { $key }：depends_on 需要非空文字列表
run-difference-refers-difference-doesn = 差异 { $key } 引用的差异不存在
run-difference-retirement-destination-doesn = 差异 { $key }：退役去向不存在或已退役
run-difference-via-must-be = 差异 { $key }：via 需要非空文字列表
run-difference-modules-must-be = 差异 { $key }：modules 需要非空文字列表
run-difference-refers-interface-module = 差异 { $key } 引用的接口模块不存在
run-difference-flow-refers-something = 差异 { $key }：流向引用不存在或已退役的对象
run-difference-flow-remove-doesn = 差异 { $key }：要删除的流向不存在
run-remove = 删除
run-add = 新增
run-loop = 回环
run-jump = 跳转

panels-step-by-step-review = 逐步验收

## Run panels
panels-agent-says = { $agent }（Agent 说）
panels-asked = { $who } 问 · { $join }
panels-task = {" "}· 任务「{ $of }」
panels-or-write-your-own = 或者自己写回答
panels-write-answer = 写回答
panels-answer-write-into-map = 回答，写进地图历史
panels-you-picked-option-also = 同时选了选项和写了回答，提交时以自己写的为准；清空输入框则用所选选项。
panels-pick-option-first-or = 先选一个选项，或者自己写回答。
panels-open-map-first = 请先打开地图。
panels-writing-map-history = 正在写进地图历史…
panels-map-history = 地图历史
panels-map-history-task = 任务「{ $of }」的地图历史
panels-written-from-now-on =
    已写进{ $where }：{ $answer }
    以后用 where 查 { $join }，以及重做时，都能看到这条决策。
panels-not-written-map = 没有写进地图：
panels-edit-as-form = 改表单
panels-edit-json = 改 JSON
panels-difference-key-key = 差异编号（key）
panels-keys-differences-depends-on = 依赖的差异编号（可选，每行一个）
panels-stage-stage = 所在段（stage）
panels-step-id-id = 步骤编号（id）
panels-title-title = 标题（title）
panels-what-does-what = 说明（what）
panels-code-locations-one-per = 代码位置（每行一个）
panels-modules-involved-optional-one = 涉及模块（可选，每行一个）
panels-module-id-id = 模块编号（id）
panels-name-name = 名称（name）
panels-kind-optional-kind = 类型（可选，kind）
panels-group-optional-group = 分组（可选，group）
panels-what-does-optional-what = 说明（可选，what）
panels-code-locations-optional-one = 代码位置（可选，每行一个）
panels-via-modules-optional-one = 经由模块（可选，每行一个）
panels-step-id-retire-id = 要退役的步骤编号（id）
panels-moved-destination = 去向（destination）
panels-kind-flow-group = 流向种类（group）
panels-from-from = 起点（from）
panels-text = 终点（to）
panels-label-label = 说明（label）
panels-remove-existing-flow-remove = 删除原流向（remove）
panels-entry-empty = 这一条是空的
panels-entry-has-undefined-operation = 这一条包含未定义操作或特殊字段，请继续在 JSON 模式修改。
panels-json-can-t-be = JSON 读不懂，先修好再切回表单：{ $message }
panels-use-entry = 用这一条
panels-entry-can-t-be = 这一条读不懂，没有改：{ $message }
panels-map-difference-proposal = 地图差异提案 { $name }
panels-version = {" "}· 第 { $version } 版
panels-submitted-on = { $who } 提交 · 挂在 { $join }
panels-approve = 批准
panels-reject = 驳回
panels-restore-original-proposal = 恢复原提案
panels-reading-map-proposal-s = 正在读取提案所在任务的地图…
panels-can-t-approve = 不能批准：
panels-every-difference-has-been = 当前已删空所有差异条目，可点“恢复原提案”或“驳回”。
panels-text-2 = { $key }　{ $describe }
panels-edit = 改
panels-delete = 删
panels-edit-entry = 改这一条
panels-take-entry-out-proposal = 从这次提案里去掉这一条
panels-entry-edited-dashed-lines = 已改第 { $index } 条，地图虚线已同步更新；批准时按改过的内容。
panels-entry = 第 { $index } 条：{ $err }
panels-one-entry-taken-out = 已去掉一条，地图虚线已同步更新；批准时不含它。
panels-approving = 正在批准…
panels-rejecting = 正在驳回…
panels-sent-waiting-for-result = 已提交，正在等待写入结果…
panels-not-sent-what-you = 没有提交，已填的内容还在。
panels-approved-proposal-added-do = 已批准提案 { $name }（{ $count } 条），已加入待办清单；验收时逐条核对是否落实。
panels-rejected-proposal-version-won = 已驳回提案 { $name }，这一版不会进入待办清单。
panels-not-approved = 没有批准：
panels-not-rejected = 没有驳回：
panels-can-t-read-map = 读不到提案所在任务的地图：
panels-proposal-s-original-content = 已恢复提案原内容，地图虚线已同步恢复。
panels-log = 日志
panels-call-trace = 调用链路
panels-serial = 串口
panels-can-capture = CAN 抓包
panels-write-file-path-first = 先写文件路径。
panels-file-must-be-in = 文件要在工作区 { $repo } 里。
panels-path-can-t-contain = 路径不能带 ..。
panels-no-evidence-attached-yet = 还没有挂上证据。
panels-from = 来源 { $who }
panels-not-known-which-commit = {" "}· 不知道对应哪次提交
panels-attach-evidence-file = 挂上证据文件
panels-file-in-workspace-such = 工作区里的文件，如 logs/run.log
panels-kind = 类型
panels-attach = 挂上
panels-map-no-longer-has = 地图里已经没有模块 { $module }。
panels-attaching = 正在挂上…
panels-attached-refreshing-evidence-list = 已挂到 { $module }，正在刷新证据列表。
panels-not-attached = 没有挂上：
panels-text-3 = { $count } 项全部通过。
panels-items-didn-t-pass = { $count } 项里 { $failed } 项不通过或无法判定，这次交付不算全部通过
panels-steps-didn-t-pass = ；没通过的步骤在全图和流程图上标红。
panels-content-changed = 内容变了
panels-moved = 挪了位置
panels-can-t-be-found = 找不到了
panels-ambiguous-needs-confirming = 有歧义，需要确认
panels-needs-another-check = 待复核
panels-out-scope = 超出范围
panels-map-changes = 地图差异
panels-check-again = 重新核对
panels-work-out-again-from = 按任务工作树当前的代码再算一次
panels-task-s-map-compared = 这个任务的地图，和派工时相比
panels-code-locations-all-still = 代码位置都还对得上。
panels-changed-code-locations = 变了的代码位置（{ $count }）
panels-implementation-changed = 实现变了
panels-signature-changed = 签名变了
panels-calls-changed = 调用关系变了
panels-moved-2 = 位置移动
panels-text-4 = { $ownerId }{ $anchorId }　{ $anchorStatus }
panels-steps-modules-changed = 动到的步骤和模块：
panels-out-scope-these-files = 超出范围：这些文件不在圈定的允许范围里 —— { $join }
panels-no-new-functions-off = 没有不在图上的新函数。
panels-new-functions-off-map = 不在图上的新函数（{ $count }）
panels-into-step = 收进步骤…
panels-write-function-into-chosen = 把这个函数写进所选步骤的代码位置（写在任务地图里，随交付合入）
panels-not-part-flow = 不属于流程
panels-mark-as-not-part = 标成不属于流程：之后的地图差异和 touched 都不再列出它
panels-marking-as-not-part = 正在把 { $code } 标成不属于流程…
panels-adding = 正在把 { $code } 收进 { $step }…
panels-marked-as-not-part = 已标成不属于流程：{ $code }。之后的地图差异和 touched 不再列出它。
panels-added-s-in-task = 已收进 { $step }：{ $code }。写在任务地图里，随交付合入。
panels-not-written-task-s = 没有写进任务地图：
panels-checking-task-worktree = 正在核对任务工作树…
panels-couldn-t-read-map = 没有读到地图差异：

## Chat
chat-ask = 问答
chat-technical-plan = 技术计划
chat-requirement = 业务需求
chat-show-every-conversation-in = 显示这个项目的全部对话
chat-new-conversation = 新对话
chat-message-draft = 对话草稿
chat-add-project-file-or = 添加项目文件，也可以直接输入 @路径
chat-open-commands-or-type = 打开命令，也可以在空白草稿里输入 /
chat-see-what-will-be = 查看会发送哪些内容
chat-what-agent-gets-time = 这次提供给 Agent 的内容
chat-send = 发送
chat-send-read-only-ctrl = 只读发送（Ctrl+Enter）
chat-stop = 停止
chat-conversation = 对话内容
chat-say-how-plan-should = 写清方案要怎么改
chat-ask-about-project-answers = 问这个项目的问题，回答只读，不会改动文件
chat-say-how-you-d = 说明想怎么改，会生成一份技术计划
chat-in-your-own-words = 用自己的话写：谁要完成什么事
chat-text = { $providerName } · { $c } · { $effortName }
chat-choose-model = { $providerName } 选择模型 · { $effortName }
chat-model-settings = 模型设置：{ $full }
chat-choose-read-only-agent = 选择只读 Agent、模型和推理强度
chat-neighbors = 上下游
chat-past-decisions = 历史决策
chat-file = 文件
chat-other = 其他
chat-what-agent-gets-time-2 = 这次提供给 Agent 的内容：{ $count } 项，{ $size }
chat-gets-what-s-listed = { $who } 会收到下面列出的内容和这次对话。它还能读这个仓库里的文件，但改不了。
chat-gets-only-what-s = { $who } 只收到下面列出的内容和这次对话，读不了文件，也不能运行命令。
chat-once-you-pick-steps = 选好步骤或文件后，这里会列出每一项和它的大小。
chat-looks-like-secret = 疑似密钥
chat-no-steps-or-files = 没有选中的步骤或文件。
chat-in-all-limit-over = 合计 { $size }，上限 { $size2 }。超过上限不会截断，而是不发送。
chat-message-body-draft-last = 对话的正文是：草稿和同一对话最近四轮的问答；修改方案时附上一版；业务需求还附可用角色和地图的编号、名称。
chat-attachment-looks-like-holds = 附件里有疑似密钥
chat-has-what-looks-like = { $join } 里有看起来像密钥或密码的内容。发给 Agent 以后收不回来。确定要发送吗？
chat-send-anyway = 仍要发送
chat-start-new-conversation = 开始新对话？
chat-reply-being-written-will = 正在生成的回复会停止。旧对话和没有发送的草稿都会保留。
chat-stop-start = 停止并开始
chat-remove-from-context = 从上下文中移除 { $step }
chat-remove-file = 移除文件 { $file }
chat-add-selected-steps-context = 把当前选中的步骤加入上下文
chat-revising-current-plan-write = 正在修改当前方案，请填写反馈。
chat-cancel-feedback = 取消反馈
chat-path-within-project = 项目相对路径
chat-project-file = 项目文件
chat-pick-file-map-knows = 选择地图登记过的文件，或者输入项目里的其他路径。
chat-read-only-agent = 只读 Agent
chat-model = 模型
chat-refresh-models = 刷新模型
chat-waiting-for-reply = 正在等待回复
chat-ask-about-project = 问问这个项目
chat-answers-look-only-at = 回答时只看你给它的内容，不会改动任何文件。
chat-see-plan-first-then = 先看计划，再决定要不要改
chat-pick-steps-add-them = 选中步骤并加入上下文，计划可以直接转入待办。
chat-start-from-business-goal = 从业务目标开始
chat-you-ll-see-goal = 你会先看到目标、流程和验收条件。确认之后才会派工。
chat-earlier = 较早
chat-later = 较新
chat-asked-for = 请求 { $requested }
chat-dispatched = 已派出
chat-text-2 = { $name } { $state }{ $task }
chat-model-service-says-round = 模型服务说这一轮用的型号
chat-chose = 选的是 { $requested }
chat-model-service-didn-t = 模型服务没有说实际用的型号，这里是你选的型号
chat-not-finished = 未完成
chat-version = { $t } · 第 { $version } 版
chat-copy-original-text = 复制原文
chat-original-text-copied = 已复制原文
chat-business-goal = 业务目标
chat-how-people-will-use = 用户会怎么用
chat-what-counts-as-done = 怎样算做好
chat-past-versions-are-for = 历史版本仅供查阅。
chat-round-s-usage = 这一轮的用量：{ $line }
chat-give-feedback = 提反馈
chat-move-do = 转入待办
chat-plan-has-no-work = 这份方案还没有分到角色的工作项，没有可以转入待办的内容。
chat-technical-breakdown = 技术分解
chat-alternatives = 备选方案
chat-differences-between-versions = 版本差异
chat-what-was-sent = 发送范围
chat-requested-model = 请求模型 { $requested } · { $t }
chat-selected-steps = 所选步骤　
chat-attachments = 附件　
chat-run-evidence = 执行证据
chat-records-looked-at = 查阅记录
chat-find-on-map = 在全图中定位 { $id }
chat-item-isn-t-tied = 这一项还没有关联地图步骤。
chat-after-adding-do-list = 加入待办后，请填写允许修改的文件。
chat-add-only-item-do = 只把这一项加入待办
chat-version-same = 此版内容相同。
chat-choose-model-2 = 选择模型
chat-default-reasoning-effort = 默认推理强度
chat-current-plan = 当前方案
chat-past-plan = 历史方案
chat-effort = 推理强度{ $name }

## Map layout
layout-main-path = 主路
layout-off-main-path = 主路之外
layout-interface-modules = 接口模块
layout-used-by-no-step = 没有步骤用到

## Map
graph-exit = 出口
graph-text = { $kind }：{ $label }
graph-used-by =
    { $name }（{ $kind }）
    { $what }
    { $count } 个步骤用到
graph-run-evidence-attached-see =
    {""}
    挂着 { $evidenceCount } 份运行证据，在属性窗格或接口页查看
graph-draft-worked-out-from =
    {""}
    草图：由代码推出，还没有人审过
graph-click-select-whole-stage =
    {""}
    点击选中整段
graph-state = 状态：
graph-review = 验收{ $resultLabel }：{ $checkLabel } · { $reason }
graph-not-passed-in-all = （共 { $failedCount } 项未通过）
graph-code-changed-so-old = ：代码改过，旧结果不算通过
graph-click-question-mark-answer = { $count } 个待答问题，点问号回答
graph-link = 连接
graph-text-2 = { $laneLabel } · { $count } 步
graph-parallel = {" "}· 并行
graph-draft-not-reviewed-yet = {" "}· 草图，还没人审
graph-progress = 进度：
graph-progress-agent-says = 进度（Agent 说）：
graph-step-has-uncommitted-changes = 工作区里这一步有还没提交的改动，点一下看改了哪些函数
graph-changed = 有改动
graph-click-answer = { $id } · { $count } 个待答问题，点击回答
graph-expired = 过期
graph-open-questions = { $id } { $title } · 待答问题
graph-map-difference-proposal-waiting = 待批地图差异提案 { $name }
graph-version = {" "}· 第 { $ver } 版
graph-with-unapproved-edits = （含未批准修改）
graph-submitted-by = 提交：{ $who }
graph-fix-before-can-be = 有 { $issues } 处问题，改好才能批准；点开看原因
graph-click-edit-approve-or = 点击删改、批准或驳回
graph-new-step-invalid-stage = 新步骤（段无效）
graph-new-interface = 新接口 { $id }
graph-retired-moved = 退役，去向 { $field }
graph-handoff-becomes = 交接改为：{ $field }
graph-new-loop = 新回环
graph-new-jump = 新跳转
graph-text-3 = ：
graph-via = {" "}· 经由 { $short }
graph-shared = {" "}· 公共 { $used } 步
graph-text-4 = {" "}· { $used } 步
graph-receive-read = 收 / 读
graph-write = 写
graph-call = 调用
graph-configure = 配置
graph-changed-2 = 改过
graph-not-passed = 没通过
graph-waiting-for-you = 等你决定
graph-not-dispatched-yet = 还没派工
graph-not-finished = 没做完
graph-reverted = 已撤回
graph-state-unknown = 状态未知
graph-requirement = 需求：{ $goal }
graph-version-2 = 第 { $version } 版
graph-step-also-part = 这一步还涉及另外 { $more } 条需求
graph-click-see-step-s =
    {""}
    点一下看这一步的历史
graph-open-questions-2 = 待答问题
graph-claimed-agent-says = 认领（Agent 说）
graph-proposals-waiting-for-approval = 待批提案
graph-preview-reach = 预演波及
graph-only-outside-agents-in = 只看本工作区的外部 Agent
graph-only-task = 只看任务「{ $named }」
graph-only-one-task = 只看一个任务
graph-requirement-2 = 需求：

## Main window
main-search = 搜索
main-clear-search-trace-selection = 清除搜索、追踪和选择
main-map-flow-interfaces-do = 全图、流程、接口、待办清单、改动，打开严格流程时还有任务中心
main-repo-group-s-repositories = 仓库组里的第几个仓库
main-find-in-repo-group = 在仓库组里找：所有仓库的段、步骤、接口
main-back-previous-or-next = 回到上一张、下一张打开过的地图，跨仓库也算；下钻时回上一层
main-move-between-steps = 在步骤之间移动
main-open-or-close-current = 展开或收起当前页面的标签
main-shift-arrow-keys-shift = Shift+方向键 / Shift+点击
main-select-run-flow = 选一段流程
main-ctrl-click-ctrl-space = Ctrl+点击 / Ctrl+空格
main-add-selection-one-at = 逐个加选
main-select-whole-stage = 选中整段
main-trace-downstream-upstream = 追踪下游 / 上游
main-add-do-list-in = 加入待办清单；在对话里是发送
main-copy-ticked-do-items = 复制勾选的待办清单
main-show-or-hide-right = 显示或收起右栏
main-open-another-map = 打开另一张地图
main-read-map-again = 重新读取地图
main-move-between-search-content = 在搜索、内容和右栏之间切换
main-shift-f10-menu-key = Shift+F10 / 菜单键
main-context-menu = 右键菜单
main-map-drag-wheel = 全图：拖动 / 滚轮
main-pan-shift-wheel-sideways = 平移（Shift+滚轮横向）
main-map-ctrl-wheel-0 = 全图：Ctrl+滚轮、+ / -、0
main-zoom-fit-window = 缩放、适应窗口
main-map-double-click-empty = 全图：双击空白处
main-fit-window = 适应窗口
main-zoom-fit-window-2 = 缩放 { $text }，适应窗口
main-reading-again-failed-so = 重新读取失败，这里还是上一次的内容：{ $message }
main-map-updated = 地图更新于 { $version }
main-map-version = 地图版本 { $version }
main-match-code = ⚠ { $count } 处和代码对不上
main-map-file-changed-was = 地图文件有变化，已重新读取。
main-pick-folder-with-code = 选代码所在的文件夹
main-see-sample-project = 看看示例项目
main-open-map-file-kept = 打开单独存放的地图文件…
main-start-from-project = 从一个项目开始
main-pick-folder-with-code-2 = 选代码所在的文件夹：已经有地图就直接打开；没有就从代码起草一张，不调用模型，由你来审。
main-map-can-t-be = 这张地图打不开
main-file-wasn-t-changed = 文件没有被改动。修好后点“重新读取”，或者打开另一个项目。
main-open-another-project = 打开另一个项目…
main-project = 项目：{ $folderName }
main-copy-map-file-s = 复制地图文件的位置
main-map-file-location-copied = 已复制地图文件的位置
main-reason = 原因：{ $problem }
main-text = { $traceName } { $count } 处
main-no = 没有{ $traceName }
main-text-2 = 搜索到 { $count } 处
main-no-2 = { $join }{ $sel } 没有{ $traceName }。
main-copied-change-order-for = 已复制 { $label } 的改动单，粘贴给 Agent 即可。
main-file-not-found = 找不到文件：{ $path }
main-can-t-open = 打不开：{ $message }
main-trace-downstream = 追踪下游
main-trace-upstream = 追踪上游
main-add-do-list = 加入待办清单
main-copy-ids = 复制编号
main-copied = 已复制：{ $label }
main-how-use = 怎么用…
main-add-new-project = 加到新项目…
main-open-code = 打开代码
main-show-in-flow = 在流程中显示
main-show-on-map = 在全图中显示
main-show-in-interfaces = 在接口中显示
main-select-use = 选中用到它的 { $count } 个步骤
main-code-repository =
    { $label }
    代码仓库 { $repo }
main-others = {" "}等

## Interfaces
modules-text = { $name }，{ $kind }
modules-run-evidence-latest = 运行证据 { $count } 份 · 最近 { $formatLabel } { $time }
modules-run-evidence = { $title }（{ $id }）· 运行证据（{ $count } 份）
modules-pick-module-in-list = 先在列表里选一个模块，再查看或挂上证据。
modules-run-evidence-kept-by = { $title }（{ $id }）的运行证据：按时间和对应提交留存，点开可看文本内容。
modules-module-run-evidence = 模块运行证据
modules-text-2 = { $count } 个引脚
modules-interrupts = 中断 { $join }
modules-dma = DMA { $join }
modules-via = 经由 { $join }
modules-text-3 = { $count } 个步骤：{ $join }{ $users }
modules-id-required = ID（必填）
modules-for-example-uart-debug = 如 uart-debug、payment-api
modules-module-id-required = 模块 ID，必填
modules-name-required = 名称（必填）
modules-for-example-debug-serial = 如 调试串口、支付接口
modules-module-name-required = 模块名称，必填
modules-kind-optional = 类型（可选）
modules-for-example-serial-port = 如 串口、API 服务、数据库
modules-module-kind-optional = 模块类型，可选
modules-group-optional = 分组（可选）
modules-for-example-leave-empty = 如 { $join }；留空归入“其他”
modules-leave-empty-for-other = 留空归入“其他”
modules-module-group-optional = 模块分组，可选
modules-what-does-optional = 说明（可选）
modules-what-module-offers-who = 这个模块对外提供什么、谁在用它
modules-module-description-optional = 模块说明，可选
modules-code-locations-optional-one = 代码位置，可选，每行一个相对地图源码根的路径或 文件:符号
modules-paths-relative-map-s = 相对地图源码根（这张地图就是仓库根目录）的路径，可写成 文件 或 文件:符号。
modules-paths-relative-map-s-2 = 相对地图源码根 { $root }/ 的路径，可写成 文件 或 文件:符号；如 drivers/uart.c 指 { $root }/drivers/uart.c。
modules-related-steps-optional = 相关步骤（可选）
modules-related-steps-pick-any = 相关步骤，可多选
modules-related-steps-optional-picked = 相关步骤（可选，已选 { $count } 个）
modules-map-has-no-steps = 地图里还没有步骤。
modules-add-module = 添加模块
modules-add = 添加
modules-adding = 正在添加…
modules-map-s-open-has = 当前打开的地图已经换了，这个表单不会再写入。请关闭后在新地图里重新添加。
modules-enter-module-id = 请填写模块 ID。
modules-module-id-can-t = 模块 ID 不能包含空格。
modules-map-already-has-module = 地图里已经有 ID 为 { $id } 的模块或步骤，请换一个。
modules-enter-module-name = 请填写模块名称。
modules-code-locations-must-be = 代码位置要写相对地图源码根的路径，不能是绝对路径或带 ..：{ $trim }
modules-not-added = 没有添加：{ $message }

## Drill
drill-lines-are-calls-worked = 线是从代码推断出来的调用，没有人审过。
drill-where-you-are = 所在位置
drill-reading-code-again = {" "}· 正在重新读代码
drill-couldn-t-read-level = 没能读到这一层
drill-try-again = 再试一次
drill-reading-code = 正在读代码…
drill-first-time-takes-few = 第一次要几秒钟；之后在各层之间走，都是马上出来。
drill-text = { $join } · { $at }
drill-agent-changing = Agent 正在改
drill-function = 函数 { $shortName }，{ $where }
drill-text-2 = ，{ $changed }
drill-enter-see-what-calls = 。进入看它调用了谁
drill-lines =
    { $str }
    { $str2 } 第 { $int }–{ $int2 } 行
drill-uses-interfaces =
    {""}
    用到接口：{ $modules }
drill-text-3 = { $str }　{ $where }
drill-enter = 进入 { $str }
drill-lines-are-calls-worked-2 = 线是从代码推断出来的调用，没有人审过
drill-glow-agent-changing = 光环：Agent 正在改
drill-green-frame-uncommitted-changes = 绿框：有还没提交的改动
drill-no-functions-found = 没有找到函数
drill-worked-out-from-code = { $n } 个函数 · 由代码推断
drill-from = 从 { $id }
drill-previous-step-enter = 上一步 { $id } { $title }，进入它
drill-text-4 = 交给 { $id }
drill-next-step-enter = 下一步 { $id } { $title }，进入它
drill-whole-file = 整个文件 · { $int } 个函数
drill-file-enter = 文件 { $fileName }，{ $int } 个函数，进入它
drill-function-can-t-be = 代码里找不到这个函数
drill-function-can-t-be-2 = { $title }：代码里找不到这个函数，地图上的这个位置要更新
drill-with-name = { $title }：同名的有 { $count } 个
drill-functions-are-named-pick = { $title } 同名的有 { $count } 个，选一个进入
drill-text-5 = { $count } 个函数
drill-text-6 = { $files } 个文件
drill-step-has-no-code = 这一步没有写代码位置
drill-worked-out-from-code-2 = {" "}· 由代码推断
drill-more-not-drawn = ，另有 { $more } 个没画出来
drill-stage-has-not-drawn = 这一段还有 { $more } 个函数没画出来；进入其中一步能看到它的全部函数。
drill-file-has-not-drawn = 这个文件还有 { $more } 个函数没画出来；从调用它们的函数进去能找到。
drill-step-has-no-code-2 = 这一步没有写到函数的代码位置。
drill-no-step-uses-yet = 还没有步骤用到它
drill-used-by-worked-out = { $list } 步用到它 · { $total } 个函数 · 由代码推断
drill-calls = 调用它
drill-common = 常用：{ $names }{ $common }
drill-called-from-many-places = 它调用的常用函数 { $count } 个：被很多地方调用，收起来了。打开选一个进入
drill-calls-2 = 它调用
drill-library-functions-or-code = 另有 { $outside } 处调用库函数或这个项目之外的代码，没有画出来。
drill-who-calls = 谁调用它
drill-nobody-found-calling = 没有找到谁调用它
drill-what-calls = 它调用谁
drill-calls-no-function-in = 它没有调用这个项目里的函数
drill-uses = 用到 { $name }
drill-enter-interface-see-functions = 进入接口 { $name }，看用到它的函数
drill-function-has-no-recorded = 这个函数没有调用关系的记录，只能看它的代码。
drill-code-only-no-calls = 只有代码，没有调用关系
drill-called-from-calls-worked = 被 { $callerCount } 处调用 · 调用 { $calleeCount } 个 · 由代码推断
drill-tests = 测试 · { $count } 处
drill-folded-open-pick-one = { $verb }的测试 { $count } 处，收起来了。打开选一个进入
drill-or = {" "}或{" "}
drill-maybe = 可能是 { $names }
drill-function-may-be-code = { $verb }的函数可能是 { $names }，代码里有同名的几个，选一个进入
drill-more-not-drawn-2 = 还有 { $more } 个没画出来。
drill-brief-more = 还有 { $more } 个
drill-brief-outside-calls = 另有 { $outside } 处调用库函数或项目外代码
drill-more = {" "}等 { $count } 个

## Dispatch review
review-back-do = 返回待办
review-dispatch-review-sheet = 派工终审单
review-branch = { $count } 条待办 · { $count2 } 个角色 · 分支 { $branch }
review-checking-permissions-on-computer = 正在本机核验权限…
review-check-again = 重新检查
review-confirm-create-tasks = 确认并创建任务
review-limits-for-each-round = 每一轮的上限
review-what-happens-at-limit = 到了上限会怎样？
review-when-one-reached-round = 用到其中一个，这一轮就停下来交给你：再给一轮、按现在的样子验收，或者停止。不填就不限。每个 Agent 都按动作数和分钟数算。
review-deal-with-first = 有 { $count } 个问题要先处理
review-checking-permissions-on-computer-2 = 正在本机核验权限
review-step-sends-no-model = 这一步不会发送模型请求。
review-permission-check-passed-on = 本机权限检查通过
review-freezing-only-creates-separate = 冻结只会创建独立工作树，不会启动模型。实施和验收都由你在任务中心启动。
review-scope-complete = 范围已经齐全
review-checking-permissions-on-computer-3 = 马上检查本机权限，这一步不会发送模型请求。
review-items-picked = 所选条目
review-agent-can-t-implement = 这个 Agent 不能实施
review-how-review-works = 验收方式说明
review-implementing-agent = 实施 Agent
review-how-s-reviewed = 验收方式
review-review-model = 验收模型
review-review-effort = 验收强度
review-who-reviews = 由谁验收
review-you = 你自己
review-reviewing-role = { $name } 验收角色
review-choose-or-type-model = 选择或输入型号
review-order = 先后顺序
review-what-s-sent = 发送内容
review-role-may-change-only = 这个角色只能修改勾选的文件，越界会被红线拦下。
review-no-files-pick-go = 没有可选文件。请回到待办，给这条内容补充允许修改的文件。
review-no-required-tests-add = 没有必需测试。需要时在这里补充，执行命令在任务中心设置。
review-test-name-for-example = 测试名称，例如 billing-check
review-add-required-test = { $name } 补充必需测试
review-only-one-role-so = 只有一个角色，不用安排先后。
review-once-ticked-role-starts = 勾选后，要等那个角色交付，这个角色才能启动。
review-implementation = 实施 · { $provider } · { $model }
review-at-start-gets-work = 开始时发给它：要做的事、允许改的文件、角色、步骤和上一阶段的交付单。它只在这个任务自己的工作树里改。
review-see-implementation-prompt-will = 查看将冻结的实施提示词
review-copy-prompt = 复制提示词
review-prompt-copied = 已复制提示词
review-review-by-hand = 验收 · 人工
review-you-look-at-delivery = 由你在这台电脑上看交付单、改动和必需测试的结果。不会发给模型。
review-review = 验收 · { $provider } · { $reviewModel }
review-at-review-gets-phase = 验收时发给它：阶段目标、步骤、代码、交付单和必需测试的结果。
review-looks-at-code-directly = 直接看代码：Codex 读当前的代码；开始前，后台服务已经确认它改不了。
review-sees-only-what-s = 只看发去的内容：另外附上业务目标、允许改的文件和实际改动（包括选中的地图改动），它打不开代码目录。

## Map entry
entry-repository-already-has-map = 这个仓库已经有地图，已经打开。
entry-read-code-draft-map = 读代码，起草地图
entry-open-map = 打开地图
entry-make-map-for-repository = 给仓库建地图
entry-repository-reads-code-only = 仓库：{ $repo }。只读代码，不调用模型；地图放在程序自己的数据目录里，不往仓库里写文件。
entry-another-dialog-still-open = 另一个对话框还开着，关掉它再建地图。
entry-text = 正在{ $names }
entry-something-unexpected-happened-didn = 出了意外，没有完成。原因已经记录在日志里。
entry-background-service-isn-t = 后台服务没有连上，暂时建不了地图。重新连接后再试。
entry-stopped-no-map-was = 已经停下，没有建地图。
entry-stopping = 正在停下…
entry-stopped-word = 已停下
entry-read-again = 再读一次
entry-stage-now = 正在{ $stage } · 已用 { $time }
entry-stage-listing = 清点文件
entry-stage-reading = 读代码
entry-stage-unreadable = 找出读不了的文件
entry-stage-relating = 整理函数和调用
entry-stage-drafting = 起草地图
entry-stage-checking = 核对地图
entry-stage-unreadable-why = 读代码的组件在一个文件上出错了，正在找出是哪一个。找到后跳过它，下次直接跳过。
entry-background-service-disconnected-map = 后台服务断开了，地图没有建成。重新连接后再试。
entry-map-wasn-t-made = 地图没有建成。
entry-map-wasn-t-made-2 = 地图没有建出来，原因已记在消息里。
entry-map-was-made-but = 地图建好了，但没能打开。可以从“打开地图”里打开它。
entry-keep-in-background = 在后台继续
entry-can-keep-working = 可以收起它继续用窗口。画好后不会切走你正在看的项目，会在窗口顶部提示。
entry-drafting-pill = 正在起草地图
entry-show-progress = 展开
entry-draft-ready-pill = 地图画好了
entry-draft-empty-what = { $name } · 代码里没有找到能画的函数，地图还没有步骤
entry-draft-failed-pill = 没有建成
entry-draft-ready-announce = { $name } 的地图画好了，可以从窗口顶部打开。
entry-drafting-what = { $name } · { $stage }
entry-draft-ready-what = { $name } · { $stages } 段、{ $steps } 步
entry-from-map-you-can = ，从地图能走到项目自己的 { $files } 个源文件中的 { $covered } 个
entry-draft-made-was-worked = 草图建好了：{ $stages } 段、{ $steps } 步{ $share }。它是由代码推出来的，还没有人审过。
entry-no-function-in-code = 代码里没有找到能画进地图的函数。
entry-map-with-no-steps = { $why }已经建了一张还没有步骤的地图，可以让 Agent 来画。
entry-not-made-reason-in = 没有建成。原因在窗口下方的消息里。
entry-didn-t-succeed = 没有成功
entry-text-2 = { $name }　{ $word }
entry-draw-architecture-map-was = “画架构地图”已加入待办清单。
entry-have-agent-draw-map = 让 Agent 画地图
entry-map-has-no-steps = 这张地图还没有步骤
entry-draft-from-code-or-agent = 可以从代码直接起草，不调模型，一般几十秒，大项目要几分钟；也可以让 Agent 来画。
entry-draft-from-code = 从代码起草
entry-agent-reads-code-architecture = 让 Agent 按架构地图的方法读代码，画出各段、步骤和接口。画好以后作为一份地图更新给你审，审过才生效。
entry-map-drawing-work-in = 画地图的工作在待办清单里
entry-once-you-review-dispatch = 审阅并派工以后，Agent 开始画。画好以后作为一份地图更新给你审，各段和步骤就会出现在这里。
entry-map-being-drawn = 地图正在画
entry-once-agent-finishes-you = Agent 画完、你审过之后，各段和步骤就会出现在这里。
entry-see-progress = 去看进度
entry-background-service-isn-t-2 = 后台服务没有连上，暂时派不了。重新连接后再试。
entry-nothing-fix-yet-have = 没有可以补的地方。让 Agent 先把地图画出来。
entry-map-drawing-work-already = 画地图的工作已经在做，去看进度
entry-map-fixing-work-already = 补地图的工作已经在做，去看进度
entry-have-agent-fix-map = 让 Agent 补地图
entry-update-map-was-added = “更新地图”已加入待办清单，只改和代码对不上的这些步骤。
entry-more =
    {""}
    ……还有 { $shown } 处
entry-see-which-ones = 看是哪几处
entry-match-code = { $count } 处地图和代码对不上
entry-usually-function-was-renamed = 通常是函数改了名、挪了文件或被删掉。让 Agent 只改这些步骤，改完作为地图更新给你审。

## Sample project
sample-sample-project-click-try = 这是示例项目，可以随便点、随便试。下次打开会恢复原样。
sample-sample-project-couldn-t = 示例项目没能打开：{ $message }

## Activity
activity-can-t-read-task = 读不到任务地图：{ $message }
activity-window-has-closed-open = 这个窗口已经关闭，请重新打开。
activity-changed-functions-not-on = 未归图的变动函数
activity-no-changed-functions-are = 当前没有未归图的变动函数。
activity-put-each-function-into = 把每个函数归到一个步骤，或者明确它不属于任何步骤。结果写在任务地图里，随交付合入。
activity-no-open-questions-map = 没有待答问题、地图提案或需要归类的函数。
activity-task-s-own-map = 这个任务自己的地图
activity-current-project-s-map = 当前项目的地图
activity-checking-current-content = 正在核对当前内容…
activity-read-only = 只读
activity-waiting-for-your-answer = 等你回答
activity-asked = { $agent } 问 · { $join }
activity-write-your-own-answer = 自己写回答
activity-waiting-for-approval = 待审批
activity-reading-map-proposal = 正在读取提案所在的地图…
activity-for-now-can-only = 现在只能查看，不能审批。
activity-approved = 已批准
activity-rejected = 已驳回
activity-state = 状态 { $kind }
activity-s-in-do-list = 已在待办清单里。
activity-add-do-list-again = 重新加入待办
activity-choose-where-belongs = 请选择归属…
activity-belongs-no-step = 不属于任何步骤
activity-where-belongs = { $code } 的归属
activity-confirm = 确认归属
activity-confirm-where-belongs = 确认 { $code } 的归属
activity-confirm-belongs-no-step = 确认它不属于任何步骤？
activity-once-confirmed-map-stops = 确认后，地图不再提醒归类这个函数。
activity-worth-look = 需要留意

## Roles and agents
team-new-dispatches-use-these = 新的派工会先用这些设置。派工终审时还可以单独修改，已经冻结的任务不受影响。
team-restore-default = 恢复默认
team-go-back-map-s = 恢复成地图里的设置
team-restore-default-2 = { $name } 恢复默认
team-couldn-t-read-activity = 活动读取失败：{ $message }
team-refresh = 刷新
team-workspace-has-no-agent = 这个工作区还没有 Agent 活动。
team-task = 任务「{ $of }」
team-steps = 步骤　
team-actual-model-can-t = 实际型号　没法核对
team-model-agent-reports = Agent 说的型号　{ $reportedModel }
team-model-configured = 配置模型　{ $configuredModel }
team-unverified = 未核验

## Activity
activity-unknown-source = 未知来源

## Map updates
mapupdate-copied-order-for-agent = 已复制给 Agent 的单子。Agent 改好交来以后，改动会一条条列在地图上方，由你决定要哪些。
mapupdate-map-update-agent-handed = Agent 交来的地图更新没有通过核对
mapupdate-drop = 不要它
mapupdate-delete-map-update-map = 删掉这份地图更新，地图不变
mapupdate-agent-handed-in-map = Agent 交来了地图更新：{ $count } 处改动
mapupdate-look-before-deciding-which = 看过再决定要哪些；不接受的不会改到地图上。接受以后地图仍要能通过核对。
mapupdate-be-accepted = 有 { $count } 处接受不了：{ $refused }
mapupdate-go-through-them = 逐条看
mapupdate-accept-all = 全部接受
mapupdate-accept-every-change = 接受全部改动
mapupdate-drop-all = 全部不要
mapupdate-keep-none-them-map = 一处都不要，地图不变
mapupdate-map-update = 地图更新
mapupdate-all-map-updates-are = 地图更新都处理完了。
mapupdate-agent-withdrew-map-update = Agent 收回了这份地图更新。
mapupdate-none = （没有）
mapupdate-before = 原来
mapupdate-after = 改成
mapupdate-accept = 接受
mapupdate-accept-2 = 接受：{ $title }
mapupdate-drop-2 = 不要
mapupdate-drop-3 = 不要：{ $title }

## Drilling in
drillin-lines = 第 { $int }–{ $int2 } 行
drillin-line = 第 { $int } 行
drillin-reply-being-written-ask = 正在生成回复。等它结束或停止后，再就这个函数提问。
drillin-about-function = 关于函数 { $str }（{ $str2 } { $lines }）：
drillin-copied-change-order-for = 已复制 { $str } 的改动单，粘贴给你的 Agent 即可。
drillin-function-isn-t-in = 这个函数不在地图的任何一步里，加不进待办；可以复制改动单直接交给 Agent。
drillin-function = 函数 { $str }（{ $str2 } { $lines }）：{ $note }
drillin-added-do-list = 已加入待办。
drillin-path-too-long-click = 这条路径太长了。点路径条回到前面的某一层，再往下走。
drillin-file-can-t-be = 找不到这个文件了，可能挪了位置。

## Drafts
draft-aside-tests = 测试
draft-aside-examples = 示例
draft-aside-others = 第三方
draft-aside-docs = 文档
draft-aside-generated = 生成的
draft-aside-build = 构建脚本
draft-left-root = （仓库根目录）
draft-unreadable-root = 仓库根目录
draft-whole-map-marked-as = 整张地图标为看过了，不再标草图。
draft-stages-marked-as-reviewed = { $join } 段标为看过了。
draft-map-s-steps-reach = 从地图上的步骤能走到项目自己的 { $files } 个源文件中的 { $covered } 个（{ $files2 }%，测试、示例和第三方库不算）。
draft-not-reviewed-yet = 还有 { $count } 段没看过。
draft-draft-worked-out-from = 草图：由代码推出，还没有人审过
draft-open-step-see-its = { $left }{ $reach }点进步骤能看到它的函数和源码。
draft-where-doesn-t-reach = 没走到的地方
draft-see-which-code-map = 看哪些代码地图没走到，哪些作为测试和示例放在了地图外
draft-have-agent-improve = 让 Agent 改好
draft-copy-order-for-your = 复制一张单子给你的 Agent：起中文名、写说明、调整分段；改完一条条给你审
draft-all-reviewed = 全部看过了
draft-mark-whole-map-as = 整张地图标为看过了，不再标草图
draft-about-draft = 草图说明
draft-map-s-steps-reach-2 = 地图上的步骤能走到全部源文件。
draft-files-calls-don-t = 顺着调用走不到的文件
draft-text = { $dir } · { $files } 个文件
draft-not-listed = 还有 { $count } 个文件夹没列出。
draft-not-drawn-into-map = 没画进地图的
draft-text-2 = { $why } { $files } 个文件
draft-draw-them-in-add = 要把它们画进来，可以在地图上加步骤，或者让 Agent 改好这张图。
draft-place = { $top } 的 { $name }
draft-inventory = 按项目源文件清单统计。{ $indexed } 个文件有可下钻函数，其中 { $anchored } 个在步骤中直接列出，另有 { $via } 个可沿直接调用到达。
draft-without-functions = 未识别到可下钻函数的文件（{ $count }）
draft-unreached-functions = 有函数但还走不到的文件（{ $count }）
draft-reach-counts = 百分比只算项目自己写了函数的源文件，表示其中有多少能从地图上的步骤走到。测试、示例、第三方库、文档、生成的代码和构建脚本不算，读不了的文件也不算。
draft-unreadable-in = { $top } { $count } 个
draft-unreadable = 读代码时有 { $count } 个文件读不了，先跳过了，不算在内（{ $where }）。
draft-unreadable-title = 读不了、先跳过的文件
draft-unreadable-why = 读代码的组件一读到这些文件就出错，所以地图先不包括它们。文件本身没有改动。

## Background service
hostui-draft-still-running = 还在给 { $name } 起草地图
hostui-closing-stops-draft = 关闭会停下起草，没画完的地图不会保存。
hostui-copied = 已复制
hostui-checked = { $fromUnixTimeMilliseconds } 核对
hostui-not-checked-yet = 还没有核对
hostui-click-check-again = 点击重新核对
hostui-check-again = { $text }，重新核对
hostui-can-t-watch-agent = 无法监听 Agent 活动，切回窗口时仍会刷新：{ $message }
hostui-added-do-list-in = 已加入待办清单（共 { $host } 条）。
hostui-reply-being-written-ask = 正在生成回复。等它结束或停止后，再就选中的部分提问或提需求。
hostui-nothing-waiting-for-you = 没有等你决定的事
hostui-when-something-needs-your = 有事要你决定时，会列在这里。
hostui-still-running = 还有 { $count } 个任务在运行
hostui-reply-still-being-written = 还有一条回复在生成
hostui-close-anyway = { $what }，要关闭吗？
hostui-closing-stops-agents-first = 关闭时会先停止 Agent。任务文件和已有改动会保留，以后可以新开一轮继续。
hostui-stop-close = 停止并关闭

## Flow
flow-requirement = { $id } { $title }，需求：{ $reqText }
flow-text = { $count } 个问题
flow-tests-expired-code-changed = 测试过期：代码改过，旧结果不算通过
flow-tests-failed-some-bound = 测试失败：绑定的测试中有失败或错误
flow-tests-passed-all-bound = 测试通过：绑定的测试在当前代码下全部通过
flow-parallel = 并行
flow-hands-out = 交出 { $handoff }
flow-off-main-path = （主路之外）

## Selection
selection-ask-about-selection-read = 就选中的部分提问，只读，不会产生任务
selection-raise-requirement = 提需求
selection-raise-requirement-about-selection = 就选中的部分提一条需求，Agent 会给出可以派工的方案
selection-add-do-list-ctrl = 加入待办清单（Ctrl+Enter）
selection-copy-change-order-ctrl = 复制改动单（Ctrl+C）
selection-clear-selection = 清除选择
selection-actions-on-selection = 选中内容的操作
selection-trace = 追踪{ $text }

## Activity strip
strip-task-activity = 任务动态
strip-background-service-disconnected = 后台服务断开了
strip-reconnect = 重新连接
strip-reconnect-then-check-tasks = 重新连接后再核对任务状态
strip-stop-keep = 停止并保留
strip-stop-round-changes-so = 停止这一轮，已有改动会保留
strip-running = { $count } 个任务运行中
strip-waiting-for-you = { $count } 个任务等你处理
strip-switch-task = { $text }，切换任务

## Engine
engine-installation-incomplete-archmap-exe = 安装不完整，缺少 coevon.exe。请重新安装。
engine-reading-map-failed-engine = 读取地图失败，引擎返回了空数据。
engine-map-data-can-t = 地图数据读不懂：{ $message }
engine-map-switched = 地图已切换，请重新打开。
engine-unknown-map-edit = 未知的地图编辑操作
engine-open-map-workspace-question = 请先打开问题所在工作区的地图。
engine-open-map-workspace-proposal = 请先打开提案所在工作区的地图。
engine-map-file-not-found = 找不到地图文件：{ $mapPath }
engine-map-engine-can-t = 无法启动地图引擎。
engine-map-operation-failed-exit = 地图操作失败（退出码 { $exitCode }）

## Background service link
host-installation-incomplete-archmap-host = 安装不完整，缺少 coevon-host.exe。请重新安装。
host-background-service-can-t = 后台服务启动不了。关掉窗口重新打开；还不行就重新安装。
host-background-service-isn-t = 后台服务没有响应。关掉窗口重新打开。
host-window-background-service-are = 窗口和后台服务的版本不一致，请重新安装。
host-background-service-quit-as = 后台服务一启动就退出了。关掉窗口重新打开；还不行就重新安装。
host-background-service-disconnected-s = 后台服务断开了，不知道这一步做没做成。重新连接后看一下任务的状态。
host-background-service-quit = 后台服务退出了：{ $detail }
host-background-service-quit-2 = 后台服务退出了。
host-background-service-isn-t-2 = 后台服务没有连上，请重新连接。
host-background-service-disconnected-so = 后台服务断开了，这一步没有发出去。重新连接后再试。

## Changes view
diff-previous-page-changes = 上一页差异
diff-next-page-changes = 下一页差异
diff-only-first-48-kib = 只显示前 48 KiB 差异。完整内容请在 VS Code 中查看。
diff-from-line = 第 { $value } 行起
diff-new-file = （新文件）
diff-deleted = （已删除）
diff-was = （原名 { $line }）
diff-binary-file-content-not = 二进制文件，不显示内容

## Rich text
markdown-long-so-only-first = 内容很长，这里只显示前 { $maxLines } 行。可以复制原文查看全部。
markdown-image-not-loaded = 〔图片：{ $alt }，没有加载〕
markdown-text = { $text }（{ $target }）
markdown-open-link-in-browser = 在浏览器中打开这个链接？
markdown-copy-code = 复制代码
markdown-code-copied = 已复制代码

## Waiting for you
decisions-task = 任务
decisions-agent-question = Agent 提问
decisions-map-proposal = 地图提案
decisions-plan = 方案
decisions-limit-reached = 到了上限
decisions-deal-with = 待处理
decisions-involves = 涉及{" "}
decisions-more = {" "}等 { $count } 步

## Tags
tags-pinned = 已固定
tags-open = 已展开
tags-closed = 已收起
tags-alt = { $open }（Alt+{ $index }）
tags-close = 收起
tags-open-2 = 展开
tags-unpin = 取消固定{ $name }
tags-pin-so-stays-open = 固定{ $name }，打开其他标签时它也不收起

## Notifications
notify-waiting-for-you-new = 待你决定，新来 { $count } 项，共 { $count2 } 项
notify-waiting-for-you = 待你决定，{ $count } 项
notify-waiting-for-you-nothing = 待你决定，暂无
notify-something-new-waiting-for = 新来一件事等你决定（共 { $count } 件）
notify-new-things-are-waiting = 新来 { $count } 件事等你决定（共 { $count2 } 件）
notify-open-archmap-see = 打开 Coevon 查看

## Tips
tips-click-step-try = 点一个步骤看看
tips-right-pane-says-what = 右边会写出它做什么、代码在哪、改了会波及哪里。
tips-once-selected = 选中以后
tips-you-can-ask-what = 可以问一问它在做什么，或者为它提一个业务需求。

## App
app-something-went-wrong-in = 界面出错了，任务不受影响。原因已经记录在日志里，可以继续使用；如果反复出现，请重启 Coevon

## Pane splitter
splitter-resize-right-pane = 调整右栏宽度

## Rich text
markdown-no-description = 无说明

## Words named in XAML
pane-chat = 对话与方案
pane-close = 收起右栏
pane-close-tip = 收起右栏（Ctrl+I）
zoom-out = 缩小
zoom-out-tip = 缩小（-）
zoom-fit-tip = 适应窗口（0）
zoom-in = 放大
zoom-in-tip = 放大（+）
flow-answer-tip = 点开回答
flow-changed-tip = 工作区里这一步有还没提交的改动
modules-tab = 模块
modules-pins-tab = 引脚表
modules-attach-evidence = 挂上证据
modules-attach-evidence-tip = 把日志、调用链路、串口或 CAN 抓包挂到选中的模块上
modules-add-module-tip = 手动把一个接口模块写进地图
modules-evidence-tip = 选中模块即可在下方和属性窗格查看证据内容
modules-pin = 引脚
modules-signal = 信号
modules-mode = 模式
modules-module = 模块
modules-none-yet = 还没有接口模块
modules-none-said = 程序碰到的外设、外部服务和数据库会列在这里。可以先手动添加一个。

## How a step relates to a module (the map's own words)
how-receive = 收
how-read = 读
how-write = 写
how-configure = 配置
how-use = 用
how-interrupt = 中断

## Next steps
guide-stopping-waiting-for-wrap = 正在停止，等它收尾
guide-wait-for-finish-you = 等它做完，需要时可以停止
guide-wait-for-step-finish = 等这一步做完
guide-activity-log-follows-every = 活动记录会持续更新每个动作。执行期间不能修改任务。
guide-first-check-run-didn = 先核对没有正常结束的那次执行
guide-program-running-has-quit = 执行它的程序已经退出，工作树里可能有半成品。核对以后，再决定是否新开一轮。
guide-you-can-start = 可以启动{ $after }
guide-once-started-agent-can = AI 会在副本里工作。越界改动不能合入。你可以随时停止，保留已有改动。
guide-next-start = 下一步是启动{ $after }
guide-choose-phase-then-start = 选择这个阶段，再启动实施。
guide-review = 验收{ $after }
guide-look-at-red-lines = 先看红线、交付单和差异，再进行验收。
guide-next-review = 下一步是验收{ $after }
guide-choose-phase-then-review = 选择这个阶段，再进行验收。
guide-write-reason-start-new = 写清理由，新开一轮
guide-after-stopping-round-can = 停止后不能接着原来的轮次执行，工作树里的改动会保留。
guide-see-why-was-sent = 看退回的原因，新开一轮
guide-review-evidence-says-what = 验收证据里写着哪里没过。写清要改什么，再新开一轮。
guide-review-what-will-be = 审阅要合入的内容
guide-every-phase-passed-review = 各阶段都已通过验收。审阅时会先核验一次回执；你确认之前，不会提交。
guide-nothing-committed-target-branch = 你确认之前，不会提交，也不会改动目标分支。
guide-deal-with-reason-then = 处理原因，再审阅一次
guide-not-merged-into-target = 还没有合入目标分支。按下面的原因处理后，可以重新审阅并确认同一份内容。
guide-see-what-was-found = 查看合入后发现的异常
guide-code-already-on-target = 代码已经在目标分支上。请查看原因并尽快处理。
guide-nothing-for-you-do = 没有要你做的事了
guide-revert-has-been-checked = 还原内容已核对，可以在活动记录中回看这次撤回。
guide-records-evidence-are-kept = 记录和证据会一直保留，可以随时回看。

## Activity log
tl-service = 后台
tl-action-background-service-recorded = 后台服务记录的动作
tl-actual-changes-background-service = 后台服务用 Git 核对的实际改动
tl-compiler = 编译器
tl-what-compiler-reported = 编译器给出的结果
tl-action-you-confirmed = 你确认的操作
tl-agent-says = Agent 说
tl-what-agent-said-about = Agent 自己说的，后台服务没有核对
tl-unnamed-action = 未命名动作
tl-running-command = 正在执行命令
tl-ran-command = 执行命令
tl-changing-files = 正在改动文件
tl-calling-tool = 正在调用工具
tl-called-tool = 调用工具
tl-used-tool = 使用工具
tl-searching-web = 正在联网搜索
tl-searched-web = 联网搜索
tl-model-working = 模型正在处理
tl-tool-request-blocked = 已拦截工具请求
tl-refused = 已拒绝
tl-succeeded = 成功
tl-failed-exit-code = 失败 · 退出码 { $code }
tl-run-s-usage = 本次运行用量
tl-limit-reached-round-stopped = 已到上限，本轮停止
tl-round-s-phase-limits = 已更新本轮阶段上限
tl-dispatch-confirmed-scope-prompts = 确认派工，范围和提示词已冻结
tl-required-test-command-saved = 保存必需测试命令
tl-implementation-started = 启动实施
tl-checked-changed = 核对到 { $files_count } 个文件有改动
tl-phase-delivered = 阶段已交付
tl-review-done = 验收完成
tl-review-interrupted = 验收中断
tl-required-test-started = 开始必需测试
tl-required-test-finished = 必需测试结束
tl-didn-t-pass-exit = 没通过 · 退出码 { $code }
tl-no-result = 没有结果
tl-required-test-expired = 必需测试已过期
tl-required-test-interrupted = 必需测试中断
tl-review-results-confirmed = 确认验收结果
tl-ready-merge = 可合入
tl-item = 第 { $as_str } 条：{ $as_str2 }
tl-per-item-sign-off = 已记录逐条签收理由
tl-task-stopped-worktree-kept = 任务已停止，工作树保留
tl-last-run-didn-t = 上次执行没有正常结束
tl-phase-handed-over = 阶段接力给 { $to }
tl-external-tracker-references-updated = 更新外部台账引用
tl-actual-model = 实际型号
tl-claimed-steps = 认领步骤
tl-reported-progress = 报告进度
tl-asked-question = 提出问题
tl-proposed-map-change = 提出地图变更
tl-sent-report = 发来报告
tl-checkpoint-recorded = 记录检查点
tl-merge-confirmed = 确认合入
tl-reverting-merge-confirmed = 确认撤回合入
tl-merge-reverted = 合入已撤回
tl-revert-refused = 撤回被拒绝
tl-revert-record-not-verified = 未核验的撤回记录
tl-merged-into-target-branch = 已合入目标分支
tl-merged-check-afterwards-found = 已合入，复核发现异常
tl-needs-attention = 需处理
tl-external-map-updated = 外置地图已更新
tl-applied = 已应用
tl-task-committed-not-merged = 任务已提交，目标分支还没有合入
tl-waiting-merge = 待合入
tl-merge-refused = 合入被拒绝
tl-s = { $ms }.{ $ms2 } 秒
tl-min-s = { $minutes } 分 { $ms } 秒

## Service calls
calls-do-item-has-changed = 这条待办已经变化，请核对后再操作。
calls-map-was-switched-refresh = 地图已切换，请刷新活动。
calls-map-s-activity-list = 地图活动清单不完整，请重新读取。
calls-map-being-made-for = 正在处理上一次起草，请等它结束后再试。
calls-repository-isn-t-in = 仓库组里没有这个仓库，或者这台电脑上没有它
calls-added-from = 加了 { $repo } 的 { $step }
calls-changed-how-used = 改了 { $step } 怎么用
calls-repository-isn-t-in-2 = 仓库组里没有这个仓库，或者它不在这台电脑上。
calls-path-too-long-go = 这条路径太长了，回到全图重新进入。
calls-record-has-no-source = 这条记录没有可以打开的源码位置。
calls-only-items-business-plan = 只有业务方案的条目可以补充文件。
calls-dispatch-review-sheet-has = 派工终审单已关闭。
calls-role-can-t-be = 找不到这个角色。
calls-role-s-settings-can = 找不到角色配置。
calls-phase-depends-on-isn = 依赖的阶段无效。
calls-enter-test-name = 请填写测试名称。
calls-review-sheet-changed-before = 终审单在你确认前有变化，请重新核对。
calls-project-s-roles-are = 项目角色分工已保存。
calls-choose-codex-claude-or = 请选择 Codex、Claude 或 Gemini。
calls-step-no-longer-on = 这个步骤已不在地图里。
calls-choose-task-first = 请先选择任务。
calls-task-or-round-has = 任务或轮次已经变化，请核对后再操作。
calls-enter-review-reason = 请填写验收理由。
calls-what-will-be-merged = 合入内容已经变化，请重新审阅。
calls-enter-message = 请填写说明。
calls-confirm-external-map-s = 请先确认外置地图的更新。

## Chat (service)
hchat-looking-up-client-s = 正在查询客户端模型目录…
hchat-model-list-connection-closed = 模型目录连接已关闭
hchat-model-list = { $provider } 模型目录：{ $e }
hchat-model-connection-closed = 模型连接已关闭
hchat-plan-can-t-go =
    {""}
    {""}
    方案无法进入派工：{ $e }
hchat-file-must-be-inside = @文件须位于项目内。
hchat-file-can-t-be = 找不到文件或没有读取权限。
hchat-project-folder-can-t = 项目目录不可读。
hchat-file-isn-t-in = 文件不在项目中。
hchat-no-permission-read = 没有读取权限。
hchat-attachment-s-size-can = 无法读取附件大小。
hchat-attachment-bytes-over-64 = 单个附件为 { $size } 字节，超过 64 KiB 上限。
hchat-attachment-must-be-utf = 附件须为 64 KiB 内的 UTF-8 文本。
hchat-conversation-already-running = 已有对话在执行。
hchat-open-map = 请打开地图
hchat-enter-question-actual-model = 请填写问题和实际模型 ID。
hchat-unknown-agent = 未知 Agent
hchat-read-only-access-hasn = 当前系统未验证此模型的只读权限。
hchat-version-plan-doesn-t = 方案版本不存在。
hchat-there-s-newer-version = 已有新版方案，请在新版上反馈。
hchat-there-s-newer-version-2 = 已有新版方案，请使用新版。
hchat-version-has-no-business = 这一版没有业务方案。
hchat-plan-has-no-such = 方案中没有这一项。
hchat-plan-s-record-has = 方案记录已变化，请移除原待办后重新加入。
hchat-linked-existing-do-item = 已关联原待办 · { $title }
hchat-already-in-do-list = “{ $title }”已在待办清单中。
hchat-added-do-list = 已加入待办 · { $step }
hchat-for-business-plan-add = 业务方案请在“技术分解”里把各项加入待办。
hchat-round-was-question-there = 这一轮是问答，没有可以转入待办的计划。
hchat-plan-isn-t-tied = 这份计划没有关联步骤。请加入上下文步骤后重新生成。
hchat-plan-in-do-list = 方案已进入待办。
hchat-plan-in-do-list-2 = 方案已进入待办，保留了你写的改动单：{ $join }
hchat-chosen-can-t-be = { $status }。当前选择的 { $model } 现在不能用，请改选
hchat-claude-s-official-list = Claude 官方目录有 { $usable_count } 个可选型号
hchat-these-can-t-confirm = 。这些没法确认实际用的型号，先不提供：{ $join }
hchat-returned = { $provider } 返回 { $live_count } 个模型
hchat-read = 已读取 · { $display } · { $bytes }
hchat-read-2 = 已读取 · { $display }

## Service views
view-workspace-clean = 工作区干净
view-text = 有 { $dirty } 处未提交改动
view-nothing-committed-yet = 还没有提交
view-not-on-branch = 没有在分支上 { $hint }
view-not-in-git = 项目不在 Git 中
view-can-t-check-workspace = 无法核对工作区
view-checking-workspace = 正在核对工作区…
view-text-2 = { $text }（{ $detail }）
view-text-3 = { $a }、{ $b }
view-more = { $a }、{ $b } 等 { $titles_count } 步
view-task = 这个任务
view-text-4 = 「{ $title }」
view-can-be-checked-once = 所有阶段通过验收后才能核验
view-interrupted = 已中断
view-expired = 已过期
view-not-run-yet = 还没执行
view-no-command-set-yet = 还没设置命令
view-stopped-as-asked-didn = 已按要求停止，没有跑完
view-over-time-limit-stopped = 超过时间上限，已停止
view-round-command-or-files = 执行之后轮次、命令或文件有变化，需要重新执行
view-merged-check-found-problem = 已合入，复核异常
view-external-map-applied-code = 外置地图已应用，代码分支没有变化
view-merge-refused = 合入已拒绝
view-task-committed-not-merged = 任务已提交，目标分支尚未合入
view-workspace-integrity = 工作区完整性
view-role-scope = 角色/范围
view-read-only-review = 只读验收
view-code-locations = 代码位置
view-business-review = 业务验收
view-not-verified = 未验证
view-not-applicable = 不适用
view-took = 用时 { $took }

## Activity work
aw-task-folder-missing = 任务目录缺失
aw-task-doesn-t-belong = 任务不属于当前项目工作树。
aw-map-has-no-file = 地图没有文件名
aw-task-map-isn-t = 任务地图不在该项目的隔离目录。
aw-task-s-git-worktree = 任务 Git 工作树或分支已切换。
aw-changed-files = 变动文件
aw-places-reached = 波及位置
aw-functions-not-confirmed = 没能确认函数
aw-place-not-on-map = 不在地图上的位置
aw-code-location-needs-checking = 需要核对代码位置
aw-task-has-passed-review = 任务已经验收，此页只读。
aw-original-task-has-passed = 原版任务已验收或合入，此页只读。
aw-map-or-task-changed = 读取期间地图或任务内容已变化，请重新核对。
aw-map-changed-after-was = 地图自展示后已变化，请重新核对。
aw-question-doesn-t-match = 问题与本次核对不符
aw-answer-was-written-into = 已将回答写入所示地图历史。
aw-proposal-doesn-t-match = 提案与本次核对不符
aw-proposal-approved-its-differences = 已批准提案并登记差异。
aw-proposal-rejected = 已驳回提案。
aw-changed-functions-can-only = 只能在任务工作树内归类变动函数
aw-function-no-longer-waiting = 这个函数已经不在待归类的列表里了，请重新核对。
aw-task-s-content-changed = 任务内容已变化，请重新核对。
aw-placed-in-task-map = 已在任务地图归类 { $code }
aw-refresh-isn-t-write = 刷新不是写操作
aw-older-task-s-content = 旧版任务内容或状态已变化，请重新核对。
aw-check-current-content-first = 请先核对当前内容
aw-checking-please-wait = 正在核对，请稍候。
aw-window-has-closed = 这个窗口已经关闭。
aw-approved-proposal-can-t = 找不到这条已批准的提案，请重新核对。
aw-checking-thread-has-ended = 核对工作线程已结束
aw-checking-current-state-failed = { $note } 核对当前状态失败：{ $e }
aw-map-change = 地图变更

## Task actions
ha-implementing = 实施中
ha-independent-review-running = 独立验收中
ha-submitting-your-review = 提交你的验收
ha-checking-review-results = 核对验收结果
ha-starting-new-round = 新开轮次
ha-preparing-merge-review = 准备合入审阅
ha-merging = 合入中
ha-preparing-revert-review = 准备撤回审阅
ha-reverting-merge = 撤回合入中
ha-reading-test-results = 读取测试结果
ha-saving-test-command = 保存测试命令
ha-running-required-tests = 执行必需测试
ha-handing-over-next-phase = 交给下一阶段
ha-exporting-summary = 导出摘要
ha-updating-external-tracker = 更新外部台账
ha-wait-for-current-action = 请等待当前操作结束
ha-task-has-nothing-running = 这个任务没有正在执行的操作。
ha-task-doing-another-step = 这个任务正在做另一步，等它做完再试。
ha-reference-material-over-64 = 引用资料超过64 KiB
ha-external-reference-json-isn = 外部引用 JSON 无效：{ $e }
ha-test = { $name }的测试{ $known }
ha-stopped-as-asked = { $name }已按要求停止 · { $e }
ha-step-was-interrupted-unexpectedly = 这一步意外中断了，请再试一次。
ha-copied-s-summary-references = 已复制{ $name }的摘要及引用
ha-added = { $name }已添加 { $count } 条外部台账引用
ha-updated = { $name }已更新
ha-reverted-s-merge = 已撤回{ $name }的合入
ha-committed-but-not-merged = { $name }已提交，但还没有合入目标分支 · { $reason }
ha-s-external-map-updated = { $name }的外置地图已更新，{ $if }。原件已备份到任务目录
ha-code-merged-into-target = 代码已合入目标分支
ha-target-branch-didn-t = 目标分支没有变化
ha-merged-into-target-branch = { $name }已合入目标分支
ha-merged-into-target-branch-2 = { $name }已合入目标分支 · { $reason }

## Task view
tv-task-s-worktree-moved = 任务的工作树换了位置，请刷新任务后再打开。
tv-worktree-can-t-be = 没法在 VS Code 里打开这个工作树。
tv-worktree-path-can-t = { $id } 工作树路径无法核验
tv-git-baseline-isn-t = { $id } 的 Git 基线无效
tv-external-map-applied = 外置地图已应用
tv-review-passed = 验收通过
tv-delivered-waiting-for-review = 已交付，待验收
tv-run-didn-t-finish = 执行未结束，待核对
tv-assigned = 已指派
tv-committed-waiting-merge = 已提交，待合入
tv-review-confirmed-waiting-merge = 验收已确认，待合入
tv-waiting-for-review-be = 待确认验收
tv-waiting-run = 等待执行
tv-some-phases-delivered = 部分阶段已交付
tv-red-line-checking-thread = 红线核对线程已结束
tv-phase-has-no-delivery = 缺少该阶段的交付
tv-past-delivery-has-no = 该历史交付没有记录阶段差异
tv-changes-when-phase-delivered =
    这个阶段交付时的改动
    { $body }
tv-every-change-since-dispatch =
    和派工时相比的全部改动
    { $from_utf8_lossy }
tv-candidate-changes-external-map =
    {""}
    外置地图的候选改动
    {""}
tv-worktree-changed-while-reading = 读取期间工作树变化，请重新查看差异。

## Task actions
ha-code-merged = 代码已合入目标分支
ha-target-unchanged = 目标分支没有变化

## Chat (service)

## Assembly (service)
asm-new-project-s-map = 新项目的地图读不了：{ $e }
asm-new-project-s-map-2 = 新项目的地图格式不对：{ $e }
asm-map-has-be-in = 地图要放在一个文件夹里
asm-new-project-s-folder = 新项目的文件夹建不了：{ $e }
asm-folder-already-has-map = 这个文件夹里已经有地图了。要往里加模块，直接打开它。
asm-new-project = 新项目
asm-new-project-put-together = 用现成模块拼的新项目。每一步写着来自哪个仓库、怎么用；代码放进来以后就算落地。
asm-has-no-map-yet = { $source } 还没有地图。先打开它画一张。
asm-s-map-has-no = { $source } 的地图上没有 { $step }
asm-there-s-no-assembly = 没有可以撤销或重做的组装操作。
asm-map-couldn-t-be = 地图没能写回：{ $e }
asm-step-other-steps-in = 这一步是 { $iter }，新项目里别的步骤是 { $iter2 }：语言不同，建议选“只参考”，或者通过接口连起来。
asm-new-project-s-map-3 = 新项目的地图不在 docs 文件夹里。
asm-repository-has-no-map = 这个仓库还没有地图。
asm-code-reading-thread-ended = 读代码的线程意外结束
asm-assembly-order-thread-ended = 写组装单的线程意外结束
asm-new-project-s-map-4 = 新项目的地图上还没有从别的仓库加来的步骤。
asm-source-isn-t-in = 仓库组里找不到来源 { $name }，先把它加回来。
asm-has-no-map = { $name } 没有地图

## Project maps
pmaps-interface-modules-couldn-t = 没能从项目配置里读出接口模块，Agent 画地图时会补
pmaps-choose-repository-folder = 请选择一个仓库目录
pmaps-repository-folder-has-no = 仓库目录缺少名称
pmaps-repository-already-has-map = 这个仓库已经有地图，请直接打开它
pmaps-can-t-check-whether = 无法核实仓库里是否已有地图
pmaps-can-t-find-archmap = 无法定位程序数据目录
pmaps-can-t-read-repository = 无法读取仓库目录名
pmaps-there-s-already-file = 目标位置已有文件，请选择其他位置
pmaps-map-in-repository = 这张地图在仓库里；从代码起草只给放在 Coevon 自己文件夹里的地图用，不往仓库里写。
pmaps-map-has-steps-now = 这张地图已经有步骤了，没有覆盖它。
pmaps-choose-where-map-file = 请选择地图文件的位置
pmaps-can-t-find-map = 无法定位地图目录
pmaps-choose-place-in-archmap = 请选择程序数据目录中、仓库以外的位置
pmaps-can-t-find-project = 无法定位项目偏好
pmaps-place-keeps-project-preferences = 这个位置用于保存项目偏好，请选择其他位置
pmaps-can-t-make-map = 无法创建地图目录
pmaps-can-t-make-map-2 = 无法创建地图草稿
pmaps-can-t-write-map = 无法写入地图草稿
pmaps-can-t-save-map = 无法保存地图草稿

## Repo group (service)
rgroup-repository-set-map-only = 这个仓库设成了只看地图：不读代码，所以这里看不到。在“仓库组”里取消“只看地图”就行。
rgroup-repo-group-couldn-t = 仓库组没能保存：{ $e }
rgroup-repo-group-file-couldn = 仓库组文件没能保存：{ $e }
rgroup-repo-group-file-can = 读不了这个仓库组文件：{ $e }
rgroup-repository-isn-t-in = 仓库组里没有这个仓库
rgroup-repository-has-no-git = 这个仓库没有记下 Git 地址，只能自己找到它再添加文件夹。
rgroup-folder-already-has-folder = 那个文件夹里已经有同名的文件夹了，换一个位置。
rgroup-doesn-t-look-like = 这不像一个 Git 地址。
rgroup-choose-two-four-steps = 选两到四步来比较。
rgroup-repository-isn-t-in-2 = 仓库组里没有这个仓库。
rgroup-isn-t-on-computer = { $name } 不在这台电脑上，先克隆它。
rgroup-has-no-map-yet = { $name } 还没有地图。
rgroup-s-map-can-t = { $name } 的地图读不了。
rgroup-system-map-needs-at = 系统图要至少两个有地图的仓库。先在仓库组里加仓库，没有地图的先打开它画一张。
rgroup-system-map-thread-ended = 画系统图的线程意外结束
rgroup-s-map-can-t-2 = { $name } 的地图读不了：{ $e }
rgroup-s-map-isn-t = { $name } 的地图格式不对：{ $e }
rgroup-system-map-couldn-t = 系统图没能保存：{ $e }

## Usage
usage-min-s = { $minutes } 分 { $seconds } 秒
usage-s = { $seconds } 秒
usage-took = 用时 { $time }
usage-text = { $actions } 个动作
usage-text-2 = { $calls } 次调用
usage-tokens-in-from-cache = 输入 { $token_count } token（其中 { $token_count2 } 来自缓存）
usage-tokens-in = 输入 { $token_count } token
usage-tokens-from-cache = { $token_count } token 来自缓存
usage-tokens-out = 输出 { $token_count } token
usage-min = { $minutes } 分钟
usage-h = { $hours } 小时
usage-h-min = { $hours } 小时 { $minutes } 分
usage-about-tokens = 约 { $about } token

## Source links
srcl-source-file-can-t = 找不到源码文件 { $file }
srcl-line-number-too-large = 行号太大
srcl-line-number-outside-current = 行号不在当前文件范围内。
srcl-setting-defined-in-several = 配置项有多处定义，无法确定源行。
srcl-setting-can-t-be = 当前文件中找不到该配置项。
srcl-file-outside-worktree = 文件已越出工作树
srcl-symbol-matches-in-current = 符号 { $symbol } 在当前文件匹配 { $rows_count } 处。
srcl-function-s-place-in = 找不到这个函数在代码里的位置。
srcl-code-changed-while-finding = 定位的时候代码变了，请再试一次。
srcl-vs-code-can-t = 找不到 VS Code。装好 VS Code 后再试。
srcl-finding-current-source = 正在定位当前源码…
srcl-source-finding-thread-has = 源码定位线程已关闭
srcl-source-file-has-been = 源码文件已移除
srcl-copied = 已复制 { $location }
srcl-opened = 已打开 { $location }

## Pre checks
hchecks-agent = 这个 Agent
hchecks-can-t-change-code = { $name } 还不能在这台电脑上改代码：它的文件隔离还没有验证通过，检查会拦下。请改用 Codex 实施。
hchecks-claude-code-looks-only = Claude Code 只看发给它的交付单、差异和测试结果，不打开代码目录。这台电脑要已登录 Claude，并开着 Claude 安全代理（Claude Proxy Guard）。
hchecks-gemini-looks-only-at = Gemini 只看发给它的交付单、差异和测试结果，不能用任何工具，也不打开代码目录。
hchecks-checking-permissions-on-computer = 正在核验本机权限。
hchecks-check-permissions-on-computer = 请先检查本机权限。
hchecks-treview-by-person = { $role }	验收 · 由人验收
hchecks-t-no-agent-set = { $role }	{ $part } · 没有配置 Agent
hchecks-tsees-only-what-s = { $role }	只看发去的内容 · { $actual } · 只发交付说明、所选步骤、这个角色的改动和必需测试的结果，不能用工具
hchecks-tthis-kind-review-can = { $role }	这种验收现在用不了：{ $e }
hchecks-version-unknown = 版本未取得
hchecks-t-usable-t = { $role }	{ $part } · { $name } { $model } · 可用	{ $version } · { $detail }
hchecks-t-blocked-t = { $role }	{ $part } · { $name } { $model } · 受阻：{ $detail }	{ $version }
hchecks-preview-thread-was-interrupted = 预演线程中断
hchecks-pre-check-thread-has = 预检线程已关闭。

## Session
hsession-older-project-preferences-couldn = 旧版项目偏好读取失败：{ $e }
hsession-project-preferences-couldn-t = 项目偏好读取失败：{ $e }
hsession-map-activity-waiting-for = 无法读取待审地图活动：{ $e }
hsession-recent-projects-couldn-t = 最近项目未能保存：{ $e }
hsession-project-preferences-couldn-t-2 = 项目偏好未能保存：{ $e }
hsession-task-can-t-be = 找不到这个任务，请刷新任务列表。
hsession-project-s-tasks-couldn = 未能读取项目任务，请刷新后重试
hsession-current-map-couldn-t = 未能读取当前地图
hsession-map-has-changed-open = 地图已变化，请重新打开后再补地图
hsession-map-do-item-couldn = 地图待办保存失败，请重试
hsession-what-you-selected-no = 选中的内容已不在地图里，请重新选择。
hsession-frozen-waiting-for-you = { $task_name }已冻结，等你启动。

## Workspace agents
hagents-what-agent-said-about = Agent 自己说的，没有核对
hagents-submitted-map-proposal = 已提交地图提案
hagents-reported-interface-evidence = 已报告接口证据
hagents-reported-test-results = 已报告测试结果
hagents-earlier-record-not-checked = 以前的记录，现在没有核对
hagents-round = 第 { $round } 轮

## Service: task_info
task-info-task-root-folder-can = 找不到任务根目录
task-info-older-task-isn-t = 旧任务不在当前项目中
task-info-task-reading-thread-has = 任务读取线程已结束。
task-info-frozen-prompt-settings = { $stage_name } · 冻结提示词与参数
task-info-task-s-round-has = 任务轮次已经变更，请重新打开。
task-info-phase-can-t-be = 找不到这个阶段，请刷新任务。

## Service: dispatch/review
dispatch-review-file-isn-t-among = 这个文件不在可选范围内。
dispatch-review-several-phases-picked-map = 多个阶段都选中了这张地图，请从其他阶段移除地图或分别派工
dispatch-review-project-has-uncommitted-changes = 项目里有未提交的改动。请先提交或撤销，再派工。
dispatch-review-choose-agent-implements = { $role }：请选择实施用的 Agent。
dispatch-review-choose-how-s-reviewed = { $role }：请选择验收方式。
dispatch-review-enter-review-model-or = { $role }：请填写验收模型，或改成人工验收。
dispatch-review-review-implementation-use-same = { $role }：验收和实施用了同一个模型，不算独立验收。请换一个验收模型，或改成人工验收。
dispatch-review-tick-at-least-one = { $name }：请至少勾选一个允许修改的文件。

## Service: next
next-round-has-already-passed = 这一轮已经通过验收
next-phase-has-already-delivered = 这个阶段已经交付
next-run-didn-t-end = 还有一次执行没有正常结束，请先点“核对未结束的执行”
next-task-has-stopped-start = 任务已停止，需要新开一轮才能继续
next-finish-phase-depends-on = 先完成它依赖的阶段
next-can-be-reviewed-once = 所有阶段都交付后才能验收

## Service: map_updates
map-updates-map-update-agent-handed = Agent 交来的地图更新里有 Coevon 认不出的写法。让 Agent 运行核对、改到通过再交。
map-updates-no-map-update-waiting = 没有等着审的地图更新
map-updates-after-accepting-map-check = 接受以后地图核对不过：{ $first }
map-updates-map-update-agent-handed-2 = Agent 交来的地图更新不是完整的 JSON，第 { $line } 行附近有错。让 Agent 改好再交。
map-updates-what-agent-handed-in = Agent 交来的不是一张地图：里面没有段的列表。让 Agent 按单子复制地图再改。
map-updates-map-update-agent-handed-3 = Agent 交来的地图更新没有通过核对（{ $found_count } 处），例如：{ $first }。让 Agent 运行核对、改到通过再交。

## Service: dispatch/scope
dispatch-scope-file-scope-must-be = 文件范围须为不含父路径的仓库相对文件。
dispatch-scope-parent-folder-missing = 缺少父目录
dispatch-scope-new-file-s-parent = 新增文件的父目录必须存在且可核实
dispatch-scope-new-file-s-parent-2 = 新增文件的父目录在仓库外。
dispatch-scope-work-can-t-be = 不可派发至此目录。
dispatch-scope-file-name-missing = 缺少文件名
dispatch-scope-code-scope-has-absolute = 代码范围含绝对路径或父路径。
dispatch-scope-code-location-outside-repository = 代码位置在仓库外
dispatch-scope-code-location-can-t = 不可派发的代码位置 { $name }

## Service: dispatch/freeze
dispatch-freeze-scope-map-covers-has = 地图涉及的范围变了，请重新审阅。
dispatch-freeze-roles-have-changed-review = 分工变了，请重新审阅。
dispatch-freeze-some-files-weren-t = 有文件没在终审单上给你看过，请重新审阅。
dispatch-freeze-required-tests-set-by = 地图指定的必需测试不能去掉。要改就先改地图。
dispatch-freeze-do-items-roles-branch = 待办、分工、分支或地图已变化，请重新审阅。
dispatch-freeze-review-sheet-doesn-t = 终审单和现在的情况对不上，请重新审阅后再派工。
dispatch-freeze-worktree-kept-at = { $e }。工作树已保留在 { $folder }

## Service: decisions
decisions-phase = 这个阶段
decisions-question-waiting-for-your = 有问题等你回答
decisions-agent-asked-question-needs = Agent 已提出问题，需要你补充信息。
decisions-map-differences-waiting-for = 地图差异等待审阅
decisions-check-proposal-s-changes = 请核对提案中的改动，再决定是否批准。
decisions-version-plan-has-work = 方案第 { $version } 版的工作项已在待办清单，等你审阅并派工
decisions-version-plan-isn-t = 方案第 { $version } 版还没有加入待办

## Service: drill/layers
drill-layers-step-no-longer-on = 地图上已经没有这一步了。回到全图看看。
drill-layers-stage-no-longer-on = 地图上已经没有这一段了。回到全图看看。
drill-layers-interface-no-longer-on = 地图上已经没有这个接口了。回到全图看看。
drill-layers-not-on-map = 不在地图上
drill-layers-function-can-t-be = 代码里已经找不到这个函数了，可能改了名或挪了位置。回到上一层看看。
drill-layers-level-isn-t-recognized = 不认识这一层。回到全图再试。

## Service: code_facts
code-facts-code-reading-component-installed = 找不到随程序安装的读代码组件。重新安装后再试。
code-facts-project-s-code-folder = 无法读取项目的代码目录。请检查所选目录和 Git 仓库的访问权限。
code-facts-code-folder-has-index = 代码目录里有别的工具留下的索引，先删掉它再试。
code-facts-reading-code-was-cancelled = 读代码被取消了。
code-facts-reading-code-timed-out = 读代码超时了。项目很大时会这样，稍后再试。
code-facts-code-couldn-t-be = 没能读完代码，稍后再试。

## Service: chat/proposals
chat-proposals-version-plan-doesn-t = 方案版本不存在
chat-proposals-there-s-newer-version = 已有新版方案，请重新审阅。
chat-proposals-business-plan-missing = 缺少业务方案
chat-proposals-add-steps-context-make = 请加入上下文步骤并生成新版技术计划，再审阅派工。
chat-proposals-question-doesn-t-lead = 问答不提供派工。

## Service: map_watch
map-watch-outside-change-can-t = 无法重新读取外部更改，仍显示上次读取的地图。{ $e }
map-watch-outside-change-switched-map = 外部更改切换了地图的工作区绑定，请重新打开项目确认。
map-watch-loaded-map-changed-outside = 已载入外部修改的地图。
map-watch-map-activity-waiting-for = 待审地图活动暂时未能刷新。

## Service: project/legacy
project-legacy-older-map-difference = 旧版地图差异 { $d }
project-legacy-older-do-item = 旧版待办

## Service: extensions
extensions-no-such-extension = 没有这个扩展
extensions-extension-settings-couldn-t = 扩展的设置没能保存：{ $e }

## Service: task_view/compare
task-view-compare-step-comparison-was-interrupted = 步骤对比中断。
task-view-compare-steps-actually-changed-can = 暂时无法核对实际改动的步骤，请刷新任务重试。

## Service: roles
roles-project-has-no-role = 项目里没有角色 { $id }。
roles-roles-were-updated-from = 分工已由其他窗口更新，请取消并重新打开。

## Service: dispatch/roles
dispatch-roles-no-team-roles = 无团队角色
dispatch-roles-role-has-no-id = 角色缺少 id

## Service: repo_status
repo-status-git-status-thread-has = Git 状态线程已结束

## Service: main
main-unrecognized-request = 无法识别的请求：{ $e }

## Service: creating
creating-code-reading-thread-ended = 读代码的线程意外结束。

## Service: first_map
first-map-summary = 由代码推出的草图：{ $stages } 段、{ $steps } 步，还没有人审过。
first-map-summary-reviewed = 由代码推出的地图：{ $stages } 段、{ $steps } 步，已经看过。
first-map-version = 草图
first-map-stage-and-more = { $name } 等
first-map-title-in = { $title }（{ $place }）
first-map-list-sep = 、
first-map-lane-main = 主程序
first-map-lane-isr = 中断
first-map-lane-task = 任务和线程
first-map-lane-timer = 定时
first-map-lane-frame = 帧循环
first-map-lane-host = 宿主扩展点
first-map-context-entry = 入口
first-map-context-isr = 中断
first-map-context-callback = 中断回调
first-map-context-task = 任务/线程
first-map-context-timer = 定时
first-map-context-frame = 帧循环
first-map-context-host = 宿主扩展点
first-map-more-files = { $file } 等 { $count } 个文件
first-map-more-files-detail = 从 { $names } 可分别下钻到这些文件。每个文件列出一个函数，排列顺序不代表调用关系。
first-map-step-where = 在 { $file } 第 { $line } 行。
overview-choose-folder = 选择目录以打开子图
overview-folder-only = 此步骤只包含当前目录下的文件。可以从代码位置打开文件。
overview-no-index = 目录总览不生成函数索引。请打开子图查看函数和变更。
overview-summary = 源码树包含 { $dirs } 个目录、{ $files } 个文件。连线表示 Kbuild 的构建规则。打开子目录可继续查看。
overview-summary-folders = 这个文件夹有 { $dirs } 个子目录、{ $files } 个文件。打开一个子目录可以继续看。
overview-empty-folder = 这个文件夹里没有可以画到地图上的文件。
overview-count = 包含 { $files } 个文件。
overview-lane = 源码目录
overview-root = 顶层文件
overview-core = 启动与内核核心
overview-memory = 内存管理与基础库
overview-storage = 文件系统与 I/O
overview-network = 网络协议栈
overview-devices = 设备驱动与音频
overview-arch = 处理器架构与虚拟化
overview-security = 安全与加密
overview-interfaces = 接口与示例
overview-tools = 构建与开发工具
overview-docs = 文档与许可
first-map-direct-call = 直接调用
first-map-step-callers-none = 没有找到调用它的地方
first-map-step-callers = 被 { $count } 处调用
first-map-step-callers-outside = 被 { $count } 处调用，其中 { $outside } 处在别的段
first-map-step-calls-none = ；不调用这个项目里的别的函数。
first-map-step-calls = ；调用 { $names }。
first-map-step-calls-more = ；调用 { $names } 等 { $count } 个。
first-map-step-scanned = 扫描认出它是{ $kinds }。
first-map-module-found = 扫描在代码里认出它，有 { $count } 处用到；还没有人审过。
first-map-nothing-to-draw = 代码里没有找到能放进地图的函数：可能都是测试、示例或者不支持的语言。
first-map-malformed = 草图格式不对：{ $problem }
first-map-unchecked = 草图没有通过核对：{ $problems }
first-map-problems-sep = ；
first-map-none-passed = 代码里的函数都没能通过地图核对，草图建不出来。
first-map-still-problems = 草图核对了三次仍有问题

## Service: dispatch/prepare
dispatch-prepare-steps = 步骤
dispatch-prepare-files = 文件
dispatch-prepare-another-task = 另一个任务
dispatch-prepare-task-still-holds-finish = 任务 { $task } 还占用{ $join }。请先完成或停止它，或者去掉重叠的范围。
dispatch-prepare-and = 和
dispatch-prepare-map-has-changed-open = 地图已变化，请重新打开后审阅。
dispatch-prepare-choose-at-least-one = 请选中至少一条待办。
dispatch-prepare-plan-s-record-has = 方案记录已变化，请重新加入待办。
dispatch-prepare-original-approval-record-missing = 缺少原批准记录
dispatch-prepare-difference-has-no-approval = 差异缺少批准凭据
dispatch-prepare-plan-s-history-doesn = 方案历史不存在
dispatch-prepare-refers-older-plan-review = { $step } 引用较旧的方案，请重新审阅最新版。
dispatch-prepare-drawing-map-fixing-map = 画图和补图的改动范围不同，请分别派工
dispatch-prepare-source-root-outside-worktree = 源码根超出工作树
dispatch-prepare-reviewed-business-plan-missing = 缺少已审核业务方案
dispatch-prepare-roles-goal-or-map = 角色、目标或地图动作已变化，请重新审阅业务方案。
dispatch-prepare-work-item-isn-t = 此工作项未授权修改地图。
dispatch-prepare-can-t-be-found = 地图中找不到 { $id }
dispatch-prepare-has-no-code-scope = { $step } 无可冻结的代码范围，请先在地图绑定位置。
dispatch-prepare-couldn-t-be-confirmed = 没能确认会不会和别的任务改到同一处：{ $join }。稍后再试。
dispatch-prepare-chosen-steps-or-files = 所选的步骤或文件已被另一项任务占用，请等它结束后再派工

## Round limits
limits-reached-actions = 用到了你设的上限：{ $limit } 个动作
limits-reached-minutes = 用到了你设的上限：{ $limit } 分钟

## Runtime: run_host/redlines
redlines-checked-task-worktree-target = 已核对任务工作树、目标分支和原地图
redlines-worktree-changed-during-read = 只读验收期间工作树发生变化
redlines-waiting-for-independent-review = 等待独立验收
redlines-review-snapshot-doesn-t = 验收快照与当前内容不一致
redlines-worktree-snapshots-before-after = 验收前后的工作树快照一致
redlines-waiting-for-business-verdict = 等待业务结论
redlines-business-verdict-for-earlier = 业务结论对应先前快照
redlines-independent-review-passed = 独立验收已通过
redlines-independent-review-sent-back = 独立验收已退回
redlines-phase-has-no-frozen = 此阶段没有冻结的必需测试
redlines-checked-host-s-report = 已核验宿主报告和退出码
redlines-required-test-ended-with = 必需测试以非零退出码结束
redlines-test-report-command-round = 测试报告、命令、轮次或工作树快照已变化
redlines-test-running = 测试正在运行
redlines-test-was-interrupted-without = 测试中断，没有完整结果
redlines-candidate-map-will-be = 将在验收时核对候选地图
redlines-command-saved-waiting-run = 已保存命令，等待执行
redlines-checked-host-test-report = 已核对验收绑定的宿主测试报告
redlines-snapshot-or-test-report = 验收绑定的快照或测试报告已变化
redlines-existing-test-evidence-has = 既有测试证据已过期
redlines-host-test-evidence-missing = 缺少宿主测试证据
redlines-task-s-content-changed = 核对期间任务内容已变化，请刷新任务中心。
redlines-review-verdict-for-earlier = 验收结论对应先前快照
redlines-phase-didn-t-pass = 有阶段未通过
redlines-waiting-for-phases-review = 等待阶段验收结论
redlines-waiting-for-sign-off = 等待人工填写签收理由
redlines-signed-off-with-reason = 已凭人工理由签收
redlines-item = 第 { $key } 条：{ $text }。{ $detail }
redlines-checked-frozen-role-scope = 已核对冻结角色范围和 { $changes_count } 个净变更
redlines-outside-frozen-scope = 超出冻结范围：{ $into_iter }
redlines-problem-found-in-check = 合入后复核异常
redlines-checked-at-final-review = 最终验收与合入时已核对
redlines-checked-at-final-review-2 = 最终验收时已核对

## Runtime: run_host/mod
mod-frozen-phase-missing = 缺少冻结阶段
mod-scope-drawing-or-fixing = 建图或补图的范围已变化，请重新终审
mod-acceptance-conditions-numbers-or = 验收条件的编号或内容不一致，请重新审阅。
mod-task-root-folder-missing = 任务根目录缺失
mod-task-worktree-s-record = 任务工作树登记与派工确认记录不符
mod-task-s-round-has = 任务轮次已经变化，请核对后再操作。
mod-not-valid-task-folder = 无效任务目录
mod-task-was-reverted = 任务已撤回
mod-external-map-was-applied = 外置地图已应用，任务已结束
mod-task-merged = 任务已合入 { $as_str }
mod-original-map-changed-after = 确认后原地图已变化，请重新审阅：{ $original }
mod-phase-isn-t-in = 阶段 { $id } 不在冻结方案中
mod-task-has-passed-review = 任务已经验收，不能修改已验收内容。
mod-task-worktree-changed-since = 任务工作树自展示后已变化，请重新核对。
mod-material-review-session = 材料审阅会话 { $session_id }
mod-round-has-already-passed = 此轮已经验收。请重新审阅合入内容，无需重新启动实施
mod-task-has-stopped-current = 任务已停止，保留当前工作树
mod-worktree-changed-while-recording = 记录阶段差异期间工作树发生变化
mod-task-map-isn-t = 任务地图无效：{ $e }
mod-map-from-before-fix = 未能读取补图前的地图
mod-original-map-isn-t = 原地图无效
mod-candidate-map-isn-t = 候选地图无效
mod-not-every-approved-map = 已批准的地图差异未全部落实：{ $json }
mod-item-content-changed-review = 第 { $key } 条：内容已变化，请重新验收。
mod-frozen-phase-input-missing = 缺少冻结的阶段输入
mod-content-differs-from-proof = 内容与用户已审阅的 proof 不同
mod-worktree-changed-during-review = 验收期间工作树发生变化
mod-review-receipt-missing = 缺少验收回执

## Runtime: run_host/revert
revert-revert-form-changed-prepare = 撤回表单已变化，请重新准备
revert-revert-content-in-temporary = 无法核对临时工作树中的还原内容
revert-target-branch-couldn-t = 目标分支未能快进，请检查签出后重新准备
revert-revert-content-in-target = 目标签出的还原内容需要复核
revert-revert-commit-has-landed = 还原提交已落到目标分支，撤回尚待复核。{ $reason }
revert-task-s-merge-record = 无法读取任务的合入记录
revert-task-s-commit-record = 无法核对任务的提交记录
revert-merge-didn-t-land = 这次合入没有落到目标分支，不需要撤回
revert-task-has-no-merge = 这个任务还没有合入记录
revert-merge-has-already-been = 这次合入已经撤回
revert-checkable-merge-commit-missing = 缺少可核对的合入提交
revert-merge-record-doesn-t = 合入记录与派工目标不符
revert-external-map-s-merge = 无法读取外置地图的合入确认记录
revert-map-check-record-applied = 缺少当时应用的地图校验记录
revert-external-map-doesn-t = 外置地图与合入确认记录不符
revert-map-backup-from-before = 缺少合入前的地图备份
revert-target-branch-s-current = 目标分支的当前历史中没有这次合入提交
revert-earlier-revert-confirmation-can = 无法核对之前的撤回确认
revert-task-has-another-action = 这个任务正有其他操作，请稍后再准备撤回
revert-landed-revert-commit-s = 无法读取已落地的还原提交说明
revert-revert-commit-has-landed-2 = 还原提交已落到目标分支，目标签出的文件内容需要复核
revert-task-has-another-action-2 = 这个任务正有其他操作，请稍后再确认撤回
revert-revert-confirmation-couldn-t = 撤回确认未能记入任务日志
revert-revert-has-landed-but = 还原已落地，但结果未能记入任务日志。请重新准备并核对
revert-reason-for-refusing-couldn = { $reason }。拒绝原因未能记入任务日志

## Runtime: integration
integration-target-branch-or-head = 目标分支或 HEAD 已变化。预期 { $target } @ { $expected }，实际 { $branch } @ { $head }
integration-target-workspace-has = 目标工作区有 { $paths_count } 个未提交路径。{ $names }
integration-path-outside-scope = 越界路径
integration-file-type-or-content = 无法在工作树内核对文件类型或内容
integration-current-review-receipt-missing = 缺少当前验收回执
integration-task-target-branch-or = 任务、目标分支或验收轮次不符
integration-review-receipt-has-expired = 验收回执已过期
integration-external-map-has-no = 外置地图缺少冻结授权或原件已变化
integration-task-folder-missing = 缺少任务目录
integration-another-merge-under-way = 另一个合入操作正在进行
integration-review-sheet-changed-or = 终审单已变化或缺少提交说明
integration-task-branch-changed = 任务分支已变化
integration-review-tick-confirm-external = 请单独审阅并勾选确认外置地图差异
integration-there-are-no-changes = 没有可合入的改动
integration-external-map-s-review = 外置地图验收已过期
integration-task-branch-has-moved = 任务分支已偏离冻结基线
integration-worktree-changed-before-committing = 提交前工作树发生变化
integration-files-changed-after-staging = 暂存后文件发生变化，请重新审阅
integration-commit-hook-changed-content = 提交钩子改变了内容，需重新验收
integration-committed-but-task-worktree = 已提交，但任务工作树仍有变化
integration-git-checkout-filter-would = Git 签出过滤器会改变 { $file } 的已验收内容，请按目标签出格式重新验收
integration-target-workspace-s-file = 目标工作区文件内容需要复核。{ $path }
integration-code-merged-external-map = 代码已合入，外置地图尚未更新。{ $reason }

## Runtime: run_host/revert/checkout
revert-checkout-commit-history-can-t = 无法核对提交历史
revert-checkout-commit-history-in-repository = 无法在仓库中核对提交历史
revert-checkout-current-checkout-isn-t = 当前签出不在这次合入的目标分支上
revert-checkout-target-workspace-can-t = 无法核对目标工作区
revert-checkout-target-workspace-has = 目标工作区有 { $dirty_count } 个未提交的文件
revert-checkout-target-branch-s-current = 无法核对目标分支的当前提交
revert-checkout-files-revert-touches-can = 无法读取还原涉及的文件
revert-checkout-file-name-can-t = 文件名无法显示，无法确认撤回
revert-checkout-revert-s-temporary-folder = 无法创建撤回临时目录
revert-checkout-temporary-worktree-s-path = 无法读取临时工作树路径
revert-checkout-revert-s-temporary-worktree = 无法创建撤回临时工作树
revert-checkout-merge-commit-doesn-t = 合入提交与派工基线不符
revert-checkout-external-map-s-merge = 外置地图的合入基线无法核对
revert-checkout-merge-commit-can-t = 无法核对合入提交
revert-checkout-merge-s-range-can = 无法核对合入范围
revert-checkout-merge-s-linear-commit = 无法核对这次合入的线性提交范围
revert-checkout-revert-commit-couldn-t = 未能生成还原提交，请核对还原内容和本机提交设置
revert-checkout-files-revert-touches-can-2 = 无法核对还原涉及的文件
revert-checkout-revert-conflicts-with-later = 还原与后来的改动有冲突，请核对冲突文件
revert-checkout-revert-commit-can-t = 无法核对还原提交
revert-checkout-later-commits-conflicting-files = 无法核对冲突文件的后续提交
revert-checkout-conflicting-files-commit-record = 冲突文件的提交记录不完整

## Runtime: lib
lib-task-baseline-or-implementing = 缺少任务、基线或实施角色
lib-phase-or-role-settings = 缺少阶段或角色配置
lib-implementing-role-can-t = 实施角色不能独立验收自己
lib-dispatch-scope-must-use = 派工范围必须使用仓库相对文件名
lib-phase-dependencies-have-cycle = 阶段依赖含环或引用未知阶段
lib-unknown-phase = 未知阶段
lib-task-isn-t-ready = 任务未就绪或工作树已有写入者
lib-dependency-hasn-t-delivered = 依赖尚未交付
lib-no-matching-active-phase = 没有匹配的活动阶段或交付证据
lib-what-was-actually-written = 实际写入超出本阶段范围
lib-stop-current-writer-first = 先停止当前写入者
lib-all-implementation-handovers-must = 必须先完成全部实施与交接
lib-review-identity-read-only = 验收身份、只读快照或证据不符
lib-reviews-aren-t-all = 验收未齐全
lib-net-changes-go-outside = 净变更越界
lib-review-didn-t-pass = 验收未通过、已过期或缺少必要测试

## Runtime: run_host/map_work
map-work-there-s-already-map = 已经有一项画地图的工作
map-work-there-s-already-map-2 = 已经有一项补地图的工作
map-work-draw-architecture-map = 画架构地图
map-work-update-map-match-code = 更新地图：{ $steps_count } 步和代码对不上
map-work-delivery-includes-steps-outside = 交付包含这次补图范围以外的步骤
map-work-map-has-no-stages = 地图缺少段
map-work-step-has-no-id = 步骤缺少编号
map-work-fixing-map-must-keep = 补图必须保留步骤编号，删掉的步骤需要说明去向
map-work-step-change-no-longer = 要改的步骤已不在候选地图上
map-work-map-s-retirement-record = 地图的退役记录无效
map-work-deleted-step-must-move = 删掉的步骤需要移到退役记录并说明去向
map-work-map-fix-goes-beyond = 补图改动超出了列出的步骤

## Runtime: run_host/worktask
worktask-not-valid-checkpoint-number = 无效检查点编号
worktask-task-round-has-no = 当前任务轮次没有这个检查点
worktask-checkpoint-file-missing = 缺少检查点文件
worktask-checkpoint-file-changed = 检查点文件已变化
worktask-worktree-changed-while-taking = 检查点采集期间工作树变化
worktask-not-valid-checkpoint-file = 无效检查点文件
worktask-checkpoint-numbers-are-used = 检查点序号耗尽
worktask-unknown-watch-state = 未知观察状态
worktask-read-path-outside-task = 读取路径超出任务工作树
worktask-worktree-changed-while-watching = 观察期间工作树变化
worktask-worktree-changed-while-checking = 验收核查期间工作树变化

## Runtime: run_host/handoff
handoff-hand-over-needs-new = 接力需填写新模型与交接说明
handoff-only-stopped-task-or = 只有已停止或该阶段被退回的任务才能接力
handoff-unknown-implementation-phase = 未知实施阶段
handoff-model-effort-haven-t = 模型与强度没有变更，请使用继续执行
handoff-hand-over-runner-same = 接力执行器与冻结的独立验收模型相同
handoff-no-delivery-yet = 尚无交付
handoff-frozen-task-missing = 缺少冻结任务
handoff-hand-over-file-name = 交接文件名无效
handoff-hand-over-settings-path = 接力配置路径无效
handoff-hand-over-settings-don = 接力配置与冻结回执不符

## Runtime: acceptance
acceptance-review-verdict-includes-items = 验收结论包含本阶段范围以外的条目。
acceptance-item-verdict-given-twice = 第 { $key } 条：结论重复。
acceptance-item-enter-review-reason = 第 { $key } 条：请填写验收理由。
acceptance-item-review-verdict-missing = 第 { $key } 条：缺少验收结论。
acceptance-each-acceptance-condition-can = 每条验收条件只能填写一次签收理由。
acceptance-phase-judged-not-passed = 已有阶段判为未通过。
acceptance-phase-still-has-no = 还有阶段缺少验收结论。
acceptance-every-phase-judged-not = 各阶段均判为无关或无法核验，请填写签收理由。
acceptance-passed-no-sign-off = 已通过，无需另填签收理由。
acceptance-signed-off-reason-recorded = 已签收，理由已记录。
acceptance-item = 第 { $key } 条：{ $problem }
acceptance-sign-off-reasons-include = 签收理由中含有本任务以外的条目。

## Runtime: run_host/external
external-external-map-mark-doesn = 此外置地图标记不属于当前项目
external-external-map-over-material = 外置地图超出本次材料上限，请拆分或人工编辑任务副本
external-external-map-delivery-over = 外置地图交付超出大小上限
external-external-map-delivery-s = 外置地图交付 JSON 无效。{ $e }
external-external-map-delivery-s-2 = 缺少外置地图交付说明
external-external-map-delivery-missing = 外置地图交付缺少约定的补丁对象
external-external-map-patch-can = 外置地图补丁不能改变工作区或格式版本
external-external-map-copy-changed = 外置地图副本已变化

## Runtime: run_host/exchange
exchange-external-system-s-name = 外部系统名称无效
exchange-enter-external-task-number = 请输入外部任务编号或网页链接
exchange-external-link-isn-t = 外部链接格式有误
exchange-external-link-must-be = 外部链接须为不含凭据和查询参数的任务页地址
exchange-external-number-has-characters = 外部编号包含无效字符
exchange-external-reference-isn-t = 外部引用未绑定当前项目任务或超过数量限制
exchange-each-task-keeps-at = 每项任务最多保留64条外部引用

## Runtime: limits
limits-enter-whole-number-from = 上限请填写 1 至 4294967295 的整数，留空表示不限。
limits-enter-whole-number-above = 上限请填写大于零的整数，留空表示不限。

## Runtime: run_host/diff
diff-not-valid-phase-file = 无效阶段文件
diff-not-valid-phase-changes = 无效阶段差异文件
diff-phase-s-changes-don = 阶段差异与宿主回执不符

## Runtime: run_host/review/required
review-required-map-check-run-by = 地图核对由宿主执行，无需设置命令
review-required-result-required-test-has = 必需测试 { $name } 的结果已过期：执行以后工作树又有改动。请重新执行这项测试，再启动验收。
review-required-required-test-has-no = 必需测试 { $name } 还没有可用的结果。请先执行这项测试，再启动验收。

## Runtime: run_host/review
review-phase-s-changes-for = 材料审阅的本阶段差异超过 96 KiB，请拆分阶段或选择可以实际查看工作树的验收方式
review-external-map-s-differences = 外置地图差异超出材料上限，请人工审阅或拆分阶段
review-give-valid-verdict-reason = 请为本阶段的每条验收条件给出有效的结论和理由。

## Runtime: run_host/integrate
integrate-writing-task-log-failed = { $err }；任务日志写入失败：{ $store }
integrate-git-operation-done-but = { $reason }；Git 操作已完成，任务日志写入失败：{ $error }
integrate-external-map-updated-backup = 外置地图已更新，备份 { $backup }；日志写入失败：{ $error }

## Runtime: integration/proof
integration-proof-file-path-isn-t = 非 UTF-8 文件路径

## Map check
check-needs-list-text = { $k } 需要文字列表
check-needs-non-empty-text = { $k } 需要非空文字
check-outside-source-root = { $id }：越出源码范围 { $file }
check-file-not-found = { $id }：找不到文件 { $file }
check-can-t-be-found = { $id }：{ $file } 里找不到 { $join }（{ $anchor }）
check-criteria-accepts-only-io = criteria 仅接受 io, invariants, budget, red_lines
check-needs-file-symbol = 需要 文件:符号 · { $r }
check-function-both-belongs-flow = 函数同时属于流程并标记为流程外：{ $r }
check-decision-needs-valid-step = 决策需要有效的步骤编号
check-map-has-no-steps = 地图上还没有步骤
check-role-agent-can-only = 分工 { $id }：agent 只能是 codex、claude、gemini
check-role-hand-over-document = 分工 { $id }：交接文档 { $brief } 不存在
check-project-project-name-missing = 缺少 project（项目名）
check-code-root-doesn-t = 代码根目录不存在：{ $root }
check-module-id-can-use = 模块编号 '{ $id }' 只能用小写字母、数字和连字符
check-module-id-used-twice = 模块编号 { $id } 重复
check-module-has-no-name = 模块 { $id } 缺少 name
check-stage-id-must-be = 段编号 '{ $sid }' 要用一到两个大写字母
check-stage-id-used-twice = 段编号 { $sid } 重复
check-stage-has-no-name = 段 { $sid } 缺少 name
check-stage-s-isn-t = 段 { $sid } 的 { $k } { $shown } 不在 { $group } 里
check-step-id-must-start = 步骤编号 '{ $id }' 要以所在段的字母 { $sid } 开头、后面跟数字
check-step-id-used-twice = 步骤编号 { $id } 重复
check-step-id-retired-can = 步骤编号 { $id } 已经退役（retired），不能再用
check-has-no = { $id } 缺少 { $k }
check-has-no-code-location = { $id } 没有写代码位置 code
check-module-which-refers-isn = { $id } 引用的模块 { $mid } 不在 modules 里
check-in-isn-t-stage = { $k } 里的 { $end } '{ $id }' 不是段、步骤或模块编号
check-module-s-via-isn = 模块 { $id } 的 via '{ $v }' 不是模块编号
check-history-entry-needs-object = 历史条目需要对象和编号列表
check-in-change-record-isn = 改动记录 { $txt } 里的 { $id } 不在地图上
check-module = 模块 { $id }
check-settings-source-outside-source = settings_source 越出源码范围：{ $file }
check-file-in-settings-source = settings_source 里的文件不存在：{ $file }
check-setting-can-t-be = { $id }：设置 { $k } 在 { $files } 里找不到
check-structure-check-passed-older =
    结构检查通过。旧版 code 采用兼容检查，未验证的锚点可用 anchors status 查看。
    {""}
check-map-code-don-t =
    地图和代码对不上：
    {""}

## Map updates (service)
update-text = { $label }：{ $shown }
update-cleared = { $label }：（清空）
update-name = 名字
update-where = 在哪
update-handoff = 交接
update-handoff-note = 交接说明
update-tag = 标签
update-what-does-now = 现在怎么做
update-subheading = 小标题
update-what-does = 做什么
update-group = 分组
update-project-name = 项目名
update-one-line-summary = 一句话说明
update-text-2 = { $text } { $text2 }：{ $steps } 步{ $as_bool }
update-main-path = （主路）
update-text-3 = 连接 { $count } 条，回路 { $count2 } 条，出口 { $count3 } 条；接口 { $modules } 个
update-new-stage = 新加 { $text } 段「{ $text2 }」
update-stage-renumbered-as = { $text } 段「{ $text2 }」改编号为 { $text3 }
update-order-steps-in-stage = { $text } 段「{ $text2 }」里步骤的先后换了
update-stage-changed = { $text } 段「{ $text2 }」的 { $k } 改了
update-stage-removed = 去掉 { $text } 段「{ $text2 }」
update-new-step-in-stage = 新加步骤「{ $text }」在 { $sid } 段，代码 { $key }
update-step-moved-from-stage = 步骤「{ $text }」从 { $was_sid } 段「{ $stage_name }」移到 { $sid } 段「{ $stage_name2 }」
update-step-code-locations-changed = 步骤「{ $text }」的代码位置改了
update-step-interfaces-used-changed = 步骤「{ $text }」用到的接口改了
update-step-removed-was-in = 去掉步骤「{ $text }」（原在 { $sid } 段）
update-new-interface = 新加接口「{ $text }」
update-interface-how-s-recognized = 接口「{ $text }」的认法或经由改了
update-interface-removed = 去掉接口「{ $text }」
update-links = 连接
update-loops = 回路
update-exits = 出口
update-lanes = 执行线
update-systems = 系统
update-start = 起点
update-changed = { $label }改了
update-text-4 = 还有 { $more } 处
update-how-stages-steps-are = 分段和步骤的安排
update-map-s-name-summary = 地图的名字和说明
update-stage-name-description = { $text } 段「{ $text2 }」：名字和说明
update-step-name-description = 步骤 { $text }「{ $text2 }」：名字和说明
update-interface-name-description = 接口「{ $text }」：名字和说明
update-map-update-isn-t = 地图更新不是一张地图
update-stage-no-longer-on = 地图上没有这一段了
update-stage-no-longer-in = 地图更新里没有这一段了
update-step-no-longer-in = 地图更新里没有这一步了
update-step-no-longer-on = 地图上没有这一步了
update-interface-no-longer-in = 地图更新里没有这个接口了
update-interface-no-longer-on = 地图上没有这个接口了
update-map-update-entry-isn = 认不出这一条地图更新

## Library: proposal
proposal-each-difference-needs-object = 每条差异需要对象
proposal-difference-key-has-spaces = 差异编号含有首尾空格
proposal-map-change-has-operation = 地图改动 { $key } 里有认不出的操作或内容
proposal-id-has-spaces-at = 编号含有首尾空格
proposal-in-use-or-retired = { $id } 已使用或已退役
proposal-isn-t-valid-stage = 无效的段或步骤编号 { $id }
proposal-new-step-needs-code = 新步骤需要代码位置
proposal-not-valid-module-id = 无效模块编号
proposal-code-location-must-be = 代码位置应在源码根内
proposal-step-can-t-be = 步骤不能退役 { $id }
proposal-handoff-refers-stage-doesn = handoff 引用不存在的段
proposal-remove-needs-true-or = remove 需要布尔值
proposal-unknown-kind-flow = 未知流向类别
proposal-several-differences-change-same = 多条差异修改同一流向 { $slot }
proposal-difference-refers-doesn-t = 引用的差异不存在
proposal-retirement-destination-doesn-t = 退役去向不存在或已退役
proposal-interface-module-refers-doesn = 引用的接口模块不存在
proposal-flow-refers-something-doesn = 流向引用不存在或退役的对象
proposal-flow-remove-doesn-t = 要删除的流向不存在
proposal-proposal-key-missing = 缺少提案编号
proposal-workspace-path-must-be = 工作区路径需要 UTF-8
proposal-needs-approve-or-reject = 需要 approve 或 reject
proposal-map-changed-after-review = 地图自审阅后已变化，请重新核对
proposal-proposal-s-version-changed = 提案版本已变化或已处理
proposal-proposal-doesn-t-belong = 提案不属于所审阅的项目及工作区

## Library: module_edit
module-edit-file-not-found = 找不到文件 { $file }
module-edit-outside-source-folder = 越出源码目录
module-edit-enter-full-symbol-name = 请填写完整的符号名：{ $raw }
module-edit-outside-worktree = 越出工作树
module-edit-repo-only-for-checking = --repo 只用于核对和查看。添加模块时请用 --map 选择要写入的地图。
module-edit-module-added = 已添加模块 { $trim }
module-edit-module-id-must-start = 模块 ID 必须以小写英文字母或数字开头，只能包含小写英文字母、数字和连字符。
module-edit-map-already-has-id = 地图上已存在 ID { $id }，请换一个模块 ID。
module-edit-module-id-retired-use = 模块 ID { $id } 已经退役，请使用新 ID。
module-edit-related-step-can-t = 找不到关联步骤 { $step }，请刷新地图并重新选择。
module-edit-modules-needs-list = modules 需要列表
module-edit-stages-missing = 缺少 stages
module-edit-nodes-missing = 缺少 nodes
module-edit-step-not-found = 找不到步骤
module-edit-code-needs-non-empty = code 需要非空文字
module-edit-file-not-found-2 = 找不到文件 { $f }
module-edit-choose-function = 请选择一个函数
module-edit-outside-source-root = 越出源码范围
module-edit-function-already-on-map = 函数已在地图上
module-edit-code-reference-missing = 代码引用缺失
module-edit-function-can-t-be = 函数：{ $file } 里找不到 { $join }（{ $projection }）
module-edit-anchors-needs-list = anchors 需要列表
module-edit-new-style-symbol-anchor = 新式符号锚点需要源码复核
module-edit-code-needs-list = code 需要列表
module-edit-excluded-functions-needs-list = excluded_functions 需要列表

## Library: worktree/external
worktree-external-map-was-changed-again = 地图在合入后又改过
worktree-external-map-backup-from-before = 合入前的地图备份无法核对
worktree-external-map-backup-from-before-2 = 合入前的地图备份无法读取
worktree-external-original-map-s-binding = 无法核对原地图的绑定
worktree-external-map-backup-from-before-3 = 合入前的地图备份与派工记录不符
worktree-external-external-map-can-t = 无法锁定外置地图
worktree-external-map-from-before-revert = 无法另存撤回前的地图
worktree-external-restoring-map-backup-can = 无法准备恢复地图备份
worktree-external-map-backup-can-t = 无法恢复地图备份
worktree-external-restored-map-can-t = 无法核对恢复后的地图
worktree-external-restored-map-s-content = 恢复后的地图内容需要复核
worktree-external-map-folder-missing = 缺少地图目录
worktree-external-external-map-changed-during = 比对期间外置地图发生变化
worktree-external-map-difference-output-missing = 缺少地图差异输出
worktree-external-external-map-comparison-failed = 外置地图对照失败或内容已变动
worktree-external-map-name-missing = 缺少地图名
worktree-external-external-map-s-binding = 外置地图绑定已变化
worktree-external-external-map-s-review = 外置地图终审单过期，请重新审阅
worktree-external-external-map-s-content = 外置地图内容与确认单不符
worktree-external-original-map-changed-before = 保存前原地图已变更

## Library: board
board-archmap-task-root-must = ARCHMAP_TASK_ROOT 必须是绝对路径
board-task-folder-can-t = 任务目录不可用
board-task-folder-must-be = 任务目录必须在原工作区外
board-dispatch-lock-path-out = 派工锁路径越界
board-another-dispatch-review-being = 另一个派工终审正在确认，请重试：{ $e }
board-waiting-for-phase-start = 等待阶段启动
board-run-state-recorded-current = 已记录运行状态，当前进程尚未核验
board-self-reported-activity-current = 自报活动，当前进程尚未核验
board-task-map-missing = 缺少任务地图
board-task-workspace-missing = 缺少任务工作区
board-task-folder-can-t-2 = 无法读取任务目录：{ $e }
board-task-folder-can-t-3 = 任务目录不可访问：{ $e }
board-task-entry-can-t = 无法读取任务条目：{ $e }
board-text = { $id }：{ $e }
board-task-folder-s-link = 任务目录联接越界
board-task-metadata-out-bounds = 任务元数据越界
board-task-map-isn-t = 任务地图不在登记工作树
board-task-round-file-out = 任务轮次文件越界

## Library: context
context-bytes = { $label } { $bytes } 字节
context-what-would-be-sent = 要发出的内容共 { $total } 字节，超过了 { $LIMIT } 字节的上限（{ $breakdown }）。少选几个步骤或文件再试。
context-attachment-looks-like-holds = 附件“{ $join }”含有疑似密钥，请确认后再发送。
context-text = ”、“
context-untitled = 未命名
context-selected-map-steps-are = 选中的地图步骤已失效
context-text-2 = { $from } 的{ $direction } · { $id } { $title }
context-attachment = { $label }（附件 { $index }）
context-attachment-can-t-be = 附件“{ $label }”无法读取：{ $error }

## Library: map_edit
map-edit-path-can-t-be = 路径不能表示为 UTF-8
map-edit-user-data-folder-can = 找不到用户数据目录
map-edit-workspace-mismatch-task-bound = WORKSPACE_MISMATCH: 任务只绑定本工作树
map-edit-workspace-mismatch-edit-commands = WORKSPACE_MISMATCH: 编辑命令只绑定当前任务地图
map-edit-workspace-mismatch-only-task = WORKSPACE_MISMATCH: 只能写任务地图
map-edit-needs-non-empty-text = { $label } 需要非空文字
map-edit-needs-list-text = { $label } 需要文字列表
map-edit-map-needs-object = 地图需要对象
map-edit-history-needs-list = history 需要列表
map-edit-question-already-has-another = 问题已有其他回答
map-edit-map-was-switched-or = 地图已切换或已变更，请重新打开
map-edit-map-path-has-no = 地图路径无父目录
map-edit-map-changed-while-editing = 地图在编辑期间已变更

## Library: proposal/approval
proposal-approval-task-map-missing = 任务地图缺失
proposal-approval-task-worktree-missing = 任务工作树缺失
proposal-approval-approval-record-from-current = 找不到当前工作区签发的批准记录
proposal-approval-proposal-has-newer-version = 提案已有新版或已撤回，请重新审阅
proposal-approval-do-difference-doesn-t = 待办差异与原批准条目不符
proposal-approval-do-target-doesn-t = 待办目标与批准范围不符
proposal-approval-map-has-no-stages = 地图缺少 stages
proposal-approval-object-or-its-stage = 对象或所在段不符
proposal-approval-differs-from-what-was = { $field } 与批准内容不同
proposal-approval-approved-relation-missing = 缺少批准的 { $field } 关系 { $text }
proposal-approval-step-still-in-use = 步骤仍在使用或退役去向不符
proposal-approval-stage-handoff-doesn-t = 段交接内容不符
proposal-approval-flow-differs-from-what = 流向与批准内容不同
proposal-approval-unknown-approval-operation = 未知批准操作
proposal-approval-checked = 已核对

## Library: anchors
anchors-source-check-didn-t = 源码复核未找到文件
anchors-settings-format-has-no = 配置格式缺少适配器
anchors-setting-repeated-or-doesn = 配置项重复或不存在
anchors-checked-file-location-or = 已核对文件位置或配置键
anchors-not-enough-coverage-confirm = 覆盖不足，未能确认定义
anchors-several-definitions-match = 多个定义符合条件
anchors-candidate-has-no-separate = 候选缺少独立移动或重命名证据
anchors-original-signature-gone-overload = 原签名已消失，需要确认重载身份
anchors-language-or-fingerprint-version = 语言或指纹版本不一致
anchors-fingerprint-baseline-used-missing = 缺少基线使用的指纹
anchors-only-definition-was-found = 仅定位定义，未确认实现一致
anchors-checked-against-definition-available = 已按定义和可用指纹核对
anchors-older-code-location-not = { $c } · 旧版代码位置，尚未迁移
anchors-anchors-must-be-array = anchors 必须是数组
anchors-repeated-anchor-or-code = 重复锚点或 code 与 anchors 投影冲突

## Library: evidence
evidence-workspace-file-can-t = 无法定位工作区文件
evidence-needs-non-empty-text = { $key } 需要非空文字
evidence-junit-xml-isn-t = JUnit XML 格式错误：{ $e }
evidence-needs-junit-testsuite-testsuites = 需要 JUnit testsuite/testsuites
evidence-testcase-name-needs-non = testcase.name 需要非空文字
evidence-evidence-file-doesn-t = 证据文件不存在
evidence-interface-module-doesn-t = 接口模块不存在
evidence-not-valid-kind-evidence = 无效证据类型
evidence-source-changed-while-reading = 读取证据时源码已变化
evidence-map-changed-check-module = 地图已变更，请重新核对模块。
evidence-question-isn-t-in = 问题不在此工作区
evidence-decision-record-can-t = 找不到决策记录

## Library: worktree
worktree-dispatch-needs-clean-git = 派工需要干净的 Git 工作区，请先提交或 stash。
worktree-git-merge-or-rebase = Git 合并或变基仍在进行
worktree-needs-root-folder-git = 需要 Git 工作区根目录
worktree-map-isn-t-committed = 地图未提交
worktree-task-folder-must-be = 任务目录必须位于工作区外
worktree-map-path-has-no = 地图路径没有文件名
worktree-original-branch-changed-during = 派工期间原分支变化，工作树保留在 { $folder }
worktree-git-snapshot-failed = Git 快照失败：{ $from_utf8_lossy }
worktree-task-folder-path-isn = 任务目录路径不是 UTF-8
worktree-not-valid-git-object = 无效的 Git 对象编号

## Library: preview
preview-proposal-s-target-stage = 提案目标段不存在
preview-nodes-needs-list = nodes 需要列表
preview-flow-needs-list = 流向需要列表
preview-unknown-proposal-operation = 未知提案操作
preview-task-map-path-missing = 任务地图路径缺失
preview-approved-proposal-version-can = 找不到已批准的提案版本
preview-file-has-no-function = 此文件没有可核验的函数定义
preview-static-call-graph-covers = 静态调用图覆盖有限，运行时分派和外部定义可能缺失
preview-preview-includes-unknown-id = 预演包含未知编号

## Library: repo_group/git
repo-group-git-already-exists-choose-another = { $into } 已经有了，换一个文件夹。
repo-group-git-branch-name-isn-t = 分支名不对。
repo-group-git-git-can-t-be = 找不到 Git：{ $e }
repo-group-git-cloning-didn-t-succeed = 克隆没有成功：{ $from_utf8_lossy }
repo-group-git-checking-for-updates-didn = 检查更新没有成功：{ $from_utf8_lossy }
repo-group-git-git-s-answer-can = 看不懂 Git 的回答：{ $counts }
repo-group-git-you-have-uncommitted-changes = 你有还没提交的改动，先提交再拉取。
repo-group-git-branch-has-no-remote = 这个分支没有对应的远程分支，没有地方可拉。
repo-group-git-both-sides-have-new = 两边都有新提交，要在 Git 里合并。Coevon 不替你合并。

## Library: board/native
board-native-task-record-out-bounds = 任务记录越界
board-native-original-map-path-missing = 缺少原地图路径
board-native-worktree-path-missing = 缺少工作树路径
board-native-task-worktree-or-map = 任务工作树或地图越界
board-native-not-valid-task-number = 无效任务编号
board-native-dispatch-number-or-role = 派工编号或角色记录无效

## Library: overlay
overlay-outside-agent = 外部 Agent
overlay-works-in-workspace-as = 在这个工作区里协作（Agent 自己说的）
overlay-active-in-workspace = 本工作区活动中
overlay-has-open-question-waiting = 有待答问题，等待确认

## Library: repo_group/system
repo-group-system-maybe = 可能是：{ $kind } { $key }
repo-group-system-system-map = 系统图
repo-group-system-system-map-links-between = { $parts_count } 个仓库的系统图：{ $join }。仓库之间的连接由代码推断，写着“可能是”的不确定。

## Library: agents/catalog
agents-catalog-model-list-too-large = 模型列表过大
agents-catalog-looking-up-model-list = 模型目录查询失败 { $status }
agents-catalog-claude-didn-t-answer = Claude 未返回模型控制响应
agents-catalog-model-list-isn-t = 模型列表格式错误
agents-catalog-client-returned-no-models = 客户端没有返回可选模型

## Library: app_state
app-state-older-version-s-data = 旧版本数据目录必须是绝对路径
app-state-older-version-s-local = 找不到旧版本本机数据目录
app-state-older-project-preferences-need = 旧版项目偏好需要 JSON 对象
app-state-older-recent-projects-list = 旧版最近项目列表无效

## Library: lib
lib-workspace-mismatch-source-folder = WORKSPACE_MISMATCH: 源码目录越出绑定的工作树

## Library: agents/mod
agents-mod-role-uses-read-only = 此角色使用工作树只读权限
agents-mod-external-task-map-must = 外置任务地图必须是独立任务目录下的宿主副本

## Library: change_diff/batch
change-diff-batch-git-path-incomplete = Git 路径不完整
change-diff-batch-new-path-rename-missing = 缺少重命名的新路径

## Library: anchors/confirm
anchors-confirm-chosen-anchor-couldn-t = 未能验证选中的锚点

## Library: anchors/bind
anchors-bind-enter-full-symbol-name = 请填写完整的符号名

## Library: redact
redact-credentials-hidden = 〔凭据已隐去〕

## Library: repo_group/file
repo-group-file-repository = 仓库

## Library: repo_group/compare
repo-group-compare-step-no-longer-on = 这一步已经不在地图上了。

## Library: change_diff
change-diff-parsing-was-cancelled = 解析取消

## Library: assembly/take
assembly-take-isn-t-on-map = 地图上没有 { $id }

## Library: assembly/plan
assembly-plan-new-project-s-map = 新项目的地图格式不对
assembly-plan-there-s-no-such = 没有这一段
assembly-plan-only-ways-use-are = 处理方式只有原样用、改造、只参考三种
assembly-plan-new-project-s-map-2 = 新项目的地图上没有 { $step }
assembly-plan-wasn-t-added-from = { $step } 不是从别的仓库加来的

# Team collaboration
menu-team = 分工协作
nav-team = 团队
nav-team-tip = 配置团队并查看运行
collab-config = 团队配置
collab-runs = 运行记录
collab-template = 模板
collab-template-plan = 规划 + 实施 + 审查
collab-template-lead = 一个带头 + 两个执行
collab-template-cross = 实施 + 交叉审查
collab-template-solo = 单人
collab-apply = 套用模板
collab-replace = 替换团队？
collab-replace-said = 这会覆盖当前团队及未保存的编辑。
collab-import = 导入团队
collab-export = 导出团队
collab-save = 保存团队
collab-validate = 检查配置
collab-add-member = 加成员
collab-add-edge = 加关系
collab-member = 成员
collab-name = 名字
collab-role = 职务说明
collab-role-plan = 规划与总结
collab-role-implement = 实施
collab-role-review = 审查
collab-role-second = 实施第二项任务
collab-client = Agent
collab-model = 模型
collab-effort = 思考档位
collab-default = 默认
collab-permission = 权限
collab-ro = 只读
collab-ws = 可改
collab-read-only-reason = Claude 和 Antigravity 只读，只看 Coevon 交给它们的材料；只有 Codex 能在隔开的副本里改文件。
collab-allow = 可改范围（每行一项）
collab-deny = 禁改范围（每行一项）
collab-maxseconds = 时长上限（秒）
collab-maxtokens = 额度上限（token，可空）
collab-maxactions = 操作上限（可空）
collab-entry = 入口
collab-set-entry = 设为入口
collab-delete-member = 删成员
collab-map-scope = 按地图圈范围
collab-relation = 关系类型
collab-from = 从
collab-to = 到
collab-assign = 分派
collab-handoff = 交接
collab-review = 审查
collab-rework = 返工
collab-reverse = 反转
collab-delete-edge = 删关系
team-send = 交给团队

# Team validation and runs
collab-issue-empty = 这一项不能为空。
collab-issue-scope = 可改成员需要至少一项未被禁止的可改范围。
collab-issue-positive = 上限必须为正数。
collab-issue-path = 请使用仓库内的相对路径或通配规则。
collab-issue-unreachable = 这个成员无法从入口到达，请添加关系。
collab-issue-member = 请选择存在的成员。
collab-issue-writer = 入口必须能到达至少一个可改成员。
collab-issue-edge = 关系不能指向自己或重复。
collab-issue-review = 此成员需要一条审查关系。
collab-issue-invalid = 团队配置有误，请检查所标记的项目。
collab-file-error = 无法读写团队文件。
collab-no-runs = 尚无运行记录
collab-ready = 准备中
collab-running = 进行中
collab-awaitingconfirmation = 等待确认
collab-merging = 正在合入
collab-merged = 已合入
collab-blocked = 卡住
collab-failed = 失败
collab-stopped = 已停下
collab-stop = 停止
collab-merge = 合入…
collab-merge-confirm = 确认合入？
collab-merge-said = 确认后才会把候选改动合入你的分支。
collab-accepted = 本轮接收的改动
collab-rejected = 越界改动已退回
collab-directory-changed = 跑的过程中你的目录有过变化
collab-pair-limit = 来回次数到上限，交回成员处理
collab-usage = 用量
collab-input-tokens = 输入 token
collab-output-tokens = 输出 token
collab-unknown = 未知
collab-hidden = （已隐藏）
collab-summary = 候选改动汇总
collab-map-steps = 地图上动到的步骤

# Team error messages
collab-team-client-unavailable = 这家 Agent 现在用不了：没装、没登录或检查没通过。
collab-team-config-invalid = 团队配置有误
collab-team-disabled = 分工协作扩展未开启
collab-team-busy = 团队正在处理另一项操作
collab-team-brief-empty = 请先选择待办或填写简报
collab-team-project-required = 请先打开项目
collab-team-candidate-moved = 候选改动已变化，请重新检查
collab-team-checkout-dirty = 你的目录有未处理的改动，不能合入
collab-team-confirmation-mismatch = 确认单已失效，请重新确认
collab-team-target-moved = 目标分支已变化，不能合入
collab-team-not-awaiting-confirmation = 这次运行尚不可确认合入
collab-team-action-limit = 操作次数达到上限
collab-team-token-limit = 额度达到上限
collab-team-member-timeout = 成员时长达到上限
collab-team-deadline = 团队总时长达到上限
collab-team-handoff-limit = 总交接次数达到上限
collab-team-pair-limit = 来回次数达到上限
collab-team-stopped = 运行已停止
collab-team-agent-blocked = 成员遇到阻碍
collab-team-agent-error = 成员执行出错
collab-team-agent-failed = 成员未能完成任务
collab-team-handoff-invalid = 交接单格式有误
collab-team-route-invalid = 交接不符合团队关系
collab-team-review-required = 改动需要审查
collab-team-interrupted = 运行被意外中断
collab-team-git-error = 仓库操作未成功
collab-team-io-error = 无法读写团队数据
collab-team-store-error = 团队记录存储失败
collab-team-isolation-unverified = 无法确认工作副本已隔开，未开始运行。
collab-team-round-changed = 本轮工作目录意外变化
collab-team-session-mismatch = 无法接着成员上次的工作。
collab-team-state-invalid = 运行状态不符合当前操作
collab-team-redacted = 内容已隐藏
collab-team-server = 团队服务未能完成操作

# Team editing feedback
collab-run-label = 运行
collab-require-review = 完成后必须审查
collab-saved = 团队已保存

# Team timeline
collab-selected-run = 当前查看的运行
collab-seconds = 秒
collab-actions = 操作次数

# Team rounds
collab-round = 轮次

# Team file export
collab-save-before-export = 请先保存团队，再导出配置。

# Template member names
collab-name-lead = 规划者
collab-name-implement = 实施者
collab-name-review = 审查者
collab-name-second = 第二实施者

# Team returned work
collab-returned = 已将任务交回成员

collab-merge-accept = 确认合入

collab-project-storage = 团队按项目存在 Coevon 自己的数据里，不往仓库里写。

collab-issue-member-id = 成员重复或无法识别，请重新添加。

collab-issue-version = 这份团队配置来自不支持的版本。

collab-issue-worktree = 必须在隔开的副本里工作。

collab-issue-confirmation = 必须经过人工确认才能合入。

collab-issue-file = 无法读取这份团队配置文件。

collab-issue-field = 这一项的内容或格式不正确。

collab-send-title = 交给团队？

collab-send-confirm = 确认交给团队

collab-send-members = 这次团队的成员

collab-send-brief = 简报预览

collab-send-branch = 团队会在单独的分支上工作。你的分支只有在你确认合入后才会动。

collab-send-cost = 这次运行会用到 Agent 额度。

collab-send-changed = 项目或团队已变化，请重新查看再确认。

collab-round-task = 本轮任务

collab-round-handoff = 交给谁及原因

collab-round-result = 本轮结果

collab-round-title = 第 { $number } 轮 · { $name }（{ $agent }）
collab-team-config-changed = 团队已变化，请重新查看再确认。
collab-round-return-task = 总结现有结果并交回
collab-discarded = 已丢弃
collab-discard = 丢弃…
collab-discard-confirm = 丢弃这次运行？
collab-discard-details = 将删除这次运行的任务分支和工作副本，包括副本中未提交的改动。运行记录、事件和越界补丁会保留。
collab-discard-accept = 丢弃运行
collab-discard-dirty = 移除工作副本时有未提交的改动。

# 收尾一：审图修正（界面）
flow-module-link = { $module } { $how }
flow-verb-receive = 收
flow-verb-read = 读
flow-verb-write = 写
flow-verb-configure = 配置
flow-verb-use = 用
flow-verb-interrupt = 中断
section-summary = { $name }：{ $summary }
section-collapse = 收起
section-expand = 展开
section-tip = { $summary }（{ $action }）
section-tip-shortcut = { $summary }（{ $action }，Alt+{ $number }）
decision-review-phase = 验收这个阶段
review-method-manual = 人工验收
legend-loop = 回环
search-short = 搜索
selection-ask-button = 问一问
unit-byte = B
unit-kb = KB
unit-mb = MB
neighbour-none = 无
neighbour-no-previous = 没有上一步
neighbour-no-next = 没有下一步
model-effort-phrase = 推理强度{ $name }
delivery-note-delivered = 已交付
delivery-note-pending = 还没交付
review-evidence-passed = 通过
review-evidence-returned = 退回
tests-none = 没有
acceptance-none = 没有
redline-passed = 通过
redline-expired = 过期
test-expired = 已过期
phase-delivered-awaiting-review = 已交付，待验收
redlines-all-passed = { $total } 条都通过
redlines-count-passed = { $total } 条里 { $passed } 条通过
changed-files-outside = { $files }，有越界
role-name-frontend = 前端
role-name-design = 设计
pin-breakdown = 固定技术分解，打开其他标签时它也不收起
pane-toggle-name = 右栏：属性与对话
pane-toggle-tip = 右栏：属性与对话（Ctrl+I）
redline-failed = 失败
redline-unverified = 未验证
decision-start-phase = 可以启动这个阶段

first-map-context-startup = 启动
first-map-step-startup = 由 { $macro } 在启动时调用
first-map-step-registered = 通过 { $member } 注册，由外部调用
first-map-step-assigned = 在 { $owner } 里赋给 { $field }
first-map-step-armed = 由 { $macro } 在 { $owner } 里设置
first-map-step-armed-top = 由 { $macro } 在文件顶层设置
first-map-step-armed-by = 由 { $macro } 设置
first-map-step-armed-unnamed = 已设为回调

first-map-step-handed-via = 由 { $owner } 经 { $via } 交来
first-map-step-handed-argument = 作为参数交给 { $via }（在 { $owner } 里）
first-map-step-handed-value = 由 { $owner } 作为函数指针传出
drill-hands-to = 交给
drill-handed-from = 由这些函数交来
first-map-step-exported = 经 { $macro } 导出，项目内未发现调用者

drill-no-direct-caller = 未发现直接调用者
drill-no-direct-callee = 未直接调用项目内函数
drill-handoff-via = 经 { $via }
drill-handoff-guess = 按类型匹配，可能不会执行
drill-handoff-lines = 虚线表示函数交接
drill-handoff-counts = 交出方 { $from ->
   *[other] { $from } 个函数
} · 接收方 { $to ->
   *[other] { $to } 个函数
}
drill-handoff-pointer = 函数指针
drill-direct-lines = 实线表示直接调用
drill-by-type = 按类型
drill-type-lines = 点线表示按类型匹配的可能交接
drill-unreviewed-links = 从代码推出，还没人审过
drill-brief-function = 函数

## Command line on macOS and Linux
paths-not-absolute = { $name } 需要是绝对路径（以 / 开头）。
paths-no-home = 找不到主目录。请设置 HOME，或者用 COEVON_HOME 指定 Coevon 存放文件的文件夹。
paths-cannot-create = 无法创建文件夹 { $path }：{ $error }
cbm-no-build = Coevon 还没有适用于这个平台（{ $platform }）的读代码组件，在这里读不了代码。目前支持 macOS（arm64、x86_64）、Linux（x86_64、arm64）和 Windows（x64）。
cbm-missing = 没找到读代码的组件（CBM { $platform } 0.9.0），它应该在 { $path }。可以设置 COEVON_CBM 指向它，或者重新运行安装命令：{ $install }
cbm-not-executable = 读代码的组件 { $path }（CBM { $platform } 0.9.0）运行不了：它没有执行权限。可以用 chmod +x 给它加上执行权限，或者重新运行安装命令：{ $install }
cbm-unverified = { $path } 不是 Coevon 锁定的读代码组件（CBM { $platform } 0.9.0），为了安全没有运行它。如果设置了 COEVON_CBM 或 ARCHMAP_CBM，请去掉它，或者让它指向锁定的组件；否则请重新运行安装命令：{ $install }
open-no-browser = 没能打开浏览器。请在浏览器里打开地图网页：{ $path }

## 可分享的网页（build --html 写出的离线地图）
viewer-app-name = 架构地图
viewer-title = { $project } 架构地图
viewer-search-placeholder = 搜索步骤、接口、文件或函数
viewer-search-source-placeholder = 搜索文件名或目录路径
viewer-search = 搜索
viewer-keys = 键盘快捷键
viewer-pane-toggle = 显示或隐藏属性窗格
viewer-pane = 属性窗格
viewer-views = 视图
viewer-commands = 命令
viewer-source = 源码目录
viewer-functions = 函数
viewer-close = 关闭
viewer-splitter = 调整属性窗格宽度
viewer-properties = 属性
viewer-pane-close = 关闭属性窗格
viewer-zoom-out = 缩小
viewer-zoom = 缩放
viewer-zoom-in = 放大
viewer-canvas-label = 全图画布：拖动平移，Ctrl+滚轮缩放
viewer-copy-blocked = 浏览器没有允许复制：已在右侧预览里显示全文，请手动复制。
viewer-nav-toggle = 展开或收起导航
viewer-flow-sub = { $counts }，按执行顺序排列
viewer-graph-sub = 段、步骤和接口模块之间的所有关系
viewer-no-modules-yet = 还没有导入接口模块
viewer-changes-sub-list = 改动清单 { $count } 条
viewer-changes-sub-history = 最近改动 { $count } 次
viewer-n-stages = { $count } 段
viewer-n-steps = { $count } 步
viewer-n-modules = { $count } 个接口模块
viewer-n-mods = { $count } 个模块
viewer-n-interfaces = { $count } 个接口
viewer-n-interfaces-short = { $count } 接口
viewer-n-files = { $count } 个文件
viewer-n-dirs = { $count } 个目录
viewer-n-items = { $count } 项
viewer-n-functions = { $count } 个函数
viewer-functions-found = { $count } 个函数
viewer-n-hops = { $count } 跳
viewer-n-pins = { $count } 个引脚
viewer-n-selected = 选中 { $count } 项
viewer-selected = 已选 { $label }（{ $count } 项）
viewer-nothing-selected = 未选择
viewer-not-tracing = 未追踪
viewer-downstream-n = 下游 { $count } 处
viewer-upstream-n = 上游 { $count } 处
viewer-code-version = 代码 { $version }
viewer-back-to-overview = 返回源码总览
viewer-source-root = 源码根目录
viewer-open-flow = 打开流程图
viewer-downstream = 下游
viewer-downstream-tip = 追踪下游：改这里会影响到哪
viewer-upstream = 上游
viewer-upstream-tip = 追踪上游：它的数据和条件从哪来
viewer-clear = 清除
viewer-clear-tip = 清除选择、追踪和搜索
viewer-hide-overview = 收起总览
viewer-show-overview = 显示总览
viewer-fit = 适应窗口
viewer-collapse-stages = 按段折叠
viewer-interface-modules = 接口模块
viewer-all-edges = 全部连线
viewer-all-edges-tip = 平时只淡显步骤与模块之间的连线
viewer-copy-all = 复制全部（{ $count }）
viewer-copy-all-tip = 把整张改动清单复制给 Agent
viewer-clear-list = 清空清单
viewer-add-to-list = 加入清单
viewer-add-to-list-tip = 把当前选中和写好的改动放进改动清单
viewer-copy-order = 复制改动单
viewer-main-path = 主路：{ $path }
viewer-hands-over = ，交出 { $what }
viewer-semi = ；
viewer-colon = ：
viewer-paren = （{ $text }）
viewer-jump-to = 跳到 { $name }
viewer-main-path-overview = 主路总览
viewer-main-path-legend = 每条带是一条执行线；箭头上是交接的东西；红色虚线是回路
viewer-select-stage = 选整段
viewer-select-stage-tip = 选中这一段的所有步骤
viewer-open-stage-functions = 查看这一段的函数
viewer-uses-modules = 用到的接口模块：{ $names }
viewer-exit = 出口：{ $exit }
viewer-side-and-base = 旁路与底座
viewer-group-other = 其他
viewer-no-steps = 地图里还没有步骤。
viewer-graph-label = 全图：{ $counts }
viewer-stage-steps = { $steps }：{ $titles }
viewer-name-kind = { $name }（{ $kind }）
viewer-no-modules-title = 还没有接口模块
viewer-no-modules-how = 让 Agent 运行 { $command }，从 CubeMX、扩展或插件清单、package.json 等导入；或按 { $scan } 的结果手写。
viewer-import-target = 项目目录或配置文件
viewer-irq = 中断 { $priorities }
viewer-used-in-steps = 用在 { $count } 步
viewer-not-linked = 未连到步骤
viewer-pin-table = 引脚总表
viewer-col-pin = 引脚
viewer-col-signal = 信号
viewer-col-label = 标签
viewer-col-module = 模块
viewer-col-mode = 模式
viewer-sort-hint = 点列标题排序
viewer-change-list = 改动清单
viewer-list-empty = 清单是空的
viewer-list-empty-how = 在流程、全图或接口里选好位置，写下要怎么改，点“加入清单”。
viewer-list-empty-how-2 = 攒好几条后在这里一次复制给 Agent。
viewer-item-note = 第 { $n } 条的说明
viewer-goals = 目标：{ $goals }
viewer-move-up = 上移
viewer-move-down = 下移
viewer-remove = 移除
viewer-remove-tip = 移除这一条
viewer-copy-whole-list = 复制整张清单（{ $count } 条）
viewer-recent-changes = 最近改动
viewer-history-empty = Agent 改完代码后运行 coevon record，这里会出现记录，地图上相应步骤标“改过”。
viewer-recent-mark = 改过
viewer-folder-path = 当前目录路径
viewer-prev-page = 上一页
viewer-next-page = 下一页
viewer-source-no-match = 没有匹配的文件或目录。
viewer-search-results = 搜索结果
viewer-root-files = 根目录文件
viewer-browse-by-map = 按地图分组浏览
viewer-file-distribution = 文件分布
viewer-treemap-hint = 面积表示文件数量，含子目录 · 点击区块进入目录
viewer-files-here = 本层文件
viewer-treemap-label = 目录文件数量矩形树图
viewer-open-submap = 打开子系统地图
viewer-file-path = 文件路径
viewer-relative-path = 相对路径
viewer-copy-relative-path = 复制相对路径
viewer-copied-relative-path = 已复制相对路径
viewer-copy-path-blocked = 浏览器没有允许复制，可选中文件路径后手动复制。
viewer-back-to-folder = 返回所在目录
viewer-up-one-level = 返回上一级
viewer-top-folders = 顶级目录
viewer-subfolders = 子目录
viewer-files = 文件
viewer-pick-something = 选一个步骤或接口模块
viewer-pick-how = Shift 选一段流程，Ctrl 逐个加选。
viewer-pick-how-2 = 右键可以追踪、复制和加入清单。
viewer-interface-module = 接口模块
viewer-remove-id = 移除 { $id }
viewer-remove-from-selection = 从选择中移除
viewer-prop-code = 代码
viewer-prop-state = 状态
viewer-prop-timing = 时序
viewer-prop-settings = 设置
viewer-prop-records = 记录
viewer-auto-found = 自动发现：{ $at }
viewer-written-in-map = 地图里写明的
viewer-prop-config = 配置
viewer-prop-irq = 中断
viewer-irq-priority = 抢占 { $priority }
viewer-irq-sub = 子 { $sub }
viewer-prop-via = 经由
viewer-prop-used-by = 用到它
viewer-prop-match = 认它的名字
viewer-prev-step = 上一步
viewer-before-this = 进入这段之前
viewer-next-step = 下一步
viewer-after-this = 这段之后
viewer-reach = 影响范围
viewer-reach-sub = 沿数据和控制流追踪
viewer-how-to-change = 怎么改
viewer-goals-label = 优化目标
viewer-note-placeholder = 现在哪里不好、要改成什么（可以留空，复制后再补）
viewer-change-order = 改动单
viewer-goals-pick = 目标（可多选）
viewer-note = 说明
viewer-copy-order-tip = 复制给 Agent
viewer-add-to-list-later = 攒几条再一起交
viewer-preview = 预览
viewer-copied-order = 已复制改动单，粘贴给 Agent 即可。
viewer-added-to-list = 已加入改动清单（共 { $count } 条）。到“改动”里一次复制。
viewer-copied-list = 已复制整张改动清单（{ $count } 条）。
viewer-open-functions = 查看函数
viewer-trace-down = 追踪下游
viewer-trace-up = 追踪上游
viewer-add-to-change-list = 加入改动清单
viewer-copy-ids = 复制编号
viewer-copied = 已复制：{ $text }
viewer-copy-code-locations = 复制代码位置
viewer-copied-code-locations = 已复制代码位置
viewer-copy-code-location = 复制代码位置
viewer-copy-x = 复制 { $text }
viewer-show-in-flow = 在流程中显示
viewer-show-in-modules = 在接口中显示
viewer-show-in-graph = 在全图中显示
viewer-select-whole-stage = 选中整段
viewer-key-esc = 清除搜索、追踪和选择；关闭菜单
viewer-key-move = 在步骤之间移动
viewer-key-range-keys = Shift+方向键 / Shift+点击
viewer-key-range = 选一段流程
viewer-key-add-keys = Ctrl+点击 / Ctrl+空格
viewer-key-add = 逐个加选
viewer-key-trace = 追踪下游 / 上游
viewer-copy-whole-change-list = 复制整张改动清单
viewer-key-f6 = 在导航、内容、属性窗格之间切换
viewer-key-menu-keys = Shift+F10 / 菜单键
viewer-key-menu = 右键菜单
viewer-key-pan-keys = 全图：拖动 / 滚轮
viewer-key-pan = 平移
viewer-key-zoom-keys = 全图：Ctrl+滚轮、+ / -、0
viewer-key-zoom = 缩放、适应窗口
viewer-key-drill-in-keys = 双击步骤
viewer-key-drill-in = 查看这一步的函数
viewer-key-drill-up = 在函数视图里回到上一层
viewer-drill-inferred = 由代码推断
viewer-drill-near = 函数很多，这个网页只带了地图上的函数和它们最近的上下游
viewer-drill-path = 函数视图里的位置
viewer-crumb-map = 地图
viewer-back = 返回上一层
viewer-copy-location = 复制位置
viewer-called-from-n = 被 { $count } 处调用
viewer-calls-n = 调用 { $count } 个
viewer-shared-helpers = 常用函数 { $count } 个：被很多地方调用，收起来了
viewer-show-more = 再显示 { $count } 个
viewer-not-in-page = 另有 { $count } 个不在这个网页里
viewer-more-not-drawn = 还有 { $count } 个没画出来。
viewer-stage-more = 这一段还有 { $count } 个函数没画出来；进入其中一步能看到它的全部函数。
viewer-step-no-functions = 这一步没有写到函数的代码位置。
viewer-whole-file = 整个文件
viewer-whole-file-n = 整个文件 · { $count } 个函数
viewer-file-more = 这个文件还有 { $count } 个函数没画出来；从调用它们的函数进去能找到。
viewer-function-gone = 这个网页里找不到这个位置，可能代码已经变了。
viewer-belongs-to = 所属步骤
viewer-copy-fn-order-tip = 复制一份写到这个函数的改动单，粘贴给你的 Agent
viewer-lines-note = 线是从代码推断出来的调用，没有人审过。
viewer-open-step-functions = 查看这一步的函数
viewer-first-n = 只列出前 { $count } 个
viewer-drill-landing = 选一段或一步，看它的函数
viewer-drill-landing-hint = 也可以双击流程里的步骤，或在搜索框里输入函数名。

## 命令行：MCP 随处可用、接入 Agent
mcp-open-a-project = Coevon 没有项目可看：{ $folder } 是主目录或者磁盘的根目录，Coevon 不画它。请在项目文件夹里打开你的 Agent，或者在它的 MCP 设置里给 coevon mcp 加上 --repo 和项目文件夹。
mcp-folder-missing = 找不到要打开的项目文件夹：{ $folder }
mcp-task-elsewhere = 这个 Agent 正在做一个任务，只能看任务自己的工作树，但 --repo 指向了 { $folder }。
mcp-draft-note = 这张地图是刚才从代码里现画的草图，没有保存，这次会话里只能查看。在项目里运行 coevon map 可以把它保存下来，并在浏览器里打开。
mcp-draft-tools = （这个项目还没有地图：第一次调用时从代码现画一张，要几秒到一分钟；这次会话只能查看。）
mcp-draft-read-only = 这个项目还没有保存的地图，这次会话只能查看，不能记录、提问或提方案。在项目里运行 coevon map 保存地图，再重新连接 Coevon 就可以了。
mcp-draft-no-place = 没有地方放从代码现画的地图：{ $problem }
mcp-config-scope-unsupported = 目前只支持 --scope user（写进你自己的用户级配置），不支持 { $scope }。
mcp-config-no-program = 找不到 coevon 程序本身在哪里，没法把它写进配置。
mcp-config-not-utf8 = coevon 程序的路径 { $path } 里有配置文件放不下的字符。
mcp-config-plan-set = 要把 Coevon 接进这些 Agent：
mcp-config-plan-remove = 要从这些 Agent 里去掉 Coevon：
mcp-config-missing = 这台电脑上没找到，跳过
mcp-config-same = 已经接好了，不用改
mcp-config-nothing-to-remove = 没有 coevon，不用去掉
mcp-config-file = 文件：{ $path }
mcp-config-runs = 运行：{ $command }
mcp-config-manual = Coevon 不能替你运行它的命令，请自己在终端里运行：
mcp-config-now = 现在：{ $entry }
mcp-config-now-none = 现在：没有 coevon
mcp-config-now-unknown = 现在：读不到它的设置
mcp-config-becomes = 改成：{ $entry }
mcp-config-becomes-none = 改成：去掉 coevon
mcp-config-codex-no-folder = 还没有 Codex 的设置文件夹 { $path }。先运行一次 Codex，再运行 coevon mcp-config。
mcp-config-not-json = { $path } 不是标准的 JSON（也许带了注释），Coevon 不改它。请自己把 coevon 这一项加进 mcpServers。
mcp-config-not-object = { $path } 不像 Cursor 的设置（最外层和 mcpServers 都应该是 JSON 对象），Coevon 不改它。
mcp-config-not-toml = { $path } 不是 Coevon 读得懂的 TOML（或者里面的 mcp_servers 不是表），Coevon 不改它。请先修好它，或者自己把 coevon 这一段加进去。
mcp-config-cannot-read = 读不了 { $path }：{ $problem }
mcp-config-cannot-write = 没能写入 { $path }：{ $problem }
mcp-config-not-text = 它不是文本文件
mcp-config-broken-link = { $path } 是一个链接，但它指向的文件不存在，Coevon 不改它。
mcp-config-ask = 照这样改吗？[Y/n]
mcp-config-nothing-changed = 什么都没改。
mcp-config-not-terminal = 这里没有终端可以确认，所以什么都没改。要直接改，加上 --yes 再运行一次；也可以把上面的内容自己加进各家的配置。
mcp-config-done = { $client }：接好了。
mcp-config-done-same = { $client }：已经接好了，没有改动。
mcp-config-removed = { $client }：去掉了 coevon。
mcp-config-removed-none = { $client }：没有 coevon，不用去掉。
mcp-config-skipped = { $client }：这台电脑上没找到，跳过。
mcp-config-do-yourself = { $client }：Coevon 不能替你运行它的命令，请自己在终端里运行：
mcp-config-left = { $client }：{ $why }
mcp-config-claude-failed = Claude Code 没有接受这个设置：{ $problem }
mcp-config-backup = 原来的文件备份在 { $path }
mcp-config-restart = 重新打开这些 Agent（或者开一个新会话），就能在任何项目里用 Coevon 了。
mcp-config-none-found = 这台电脑上没找到 Claude Code、Codex 或 Cursor。可以运行 coevon mcp-config --print，把打印出来的内容自己加进去。
mcp-config-some-failed = 有的 Agent 的设置没能改好，看上面的说明。
mcp-config-legacy-hint = 上面是这个项目地图的 MCP 配置。要把 Coevon 接进 Claude Code、Codex 和 Cursor，运行：coevon mcp-config --client all

## 命令行：网页带函数下钻
build-drill-unavailable = 没能读到函数和调用关系，这次的网页先不带函数下钻。{ $problem }
build-drill-included = 网页里带了 { $count } 个函数和它们的调用关系，可以从步骤一路点到函数。

## 命令行：一条命令画出地图（coevon map）
oneshot-unknown-language = 没有“{ $lang }”这种界面语言。可选：zh-CN、en、fr、es、ru、ar。
oneshot-not-a-folder = 没有 { $path } 这个文件夹。要画一个文件夹的地图，写出它的路径：coevon map 路径/项目；其他命令见 coevon --help。
oneshot-too-broad = { $path } 是你的主目录、它上层的文件夹或磁盘的根目录，里面远不止一个项目。请画一个项目文件夹，例如：coevon map 路径/项目。确实要画它，加上 --full。
oneshot-out-not-folder = { $path } 是一个文件；--out 要的是文件夹。
oneshot-no-place = 不知道把地图保存在哪里。{ $problem }可以用 --out <文件夹> 指定一个。
oneshot-place-in-repo = 保存地图的文件夹 { $path } 和这个仓库重叠，而 Coevon 不往仓库里写东西。请把 COEVON_MAPS 设到仓库外面的文件夹，或用 --out <文件夹> 指定一个。
oneshot-out-in-repo = { $path } 在这个仓库里面，而 Coevon 不往仓库里写东西。请用 --out 指定仓库外面的文件夹，或者不加 --out，用 Coevon 保存地图的文件夹。
oneshot-kept-unreadable = 为这个文件夹保存的地图 { $path } 读不出来。加上 --refresh 重画一张，旧文件会留在它旁边。
oneshot-map-unreadable = 地图 { $path } 读不出来：{ $problem }
oneshot-map-code-elsewhere = 地图说它的代码在 { $root }，可这个位置不在 { $folder } 里，所以网页照地图原样画出，不读代码，也不核对。
oneshot-using-repo-map = 用仓库自己的地图 docs/arch-map.json
oneshot-repo-map-not-redrawn = 仓库自己的地图不会被重画，--refresh 对它不起作用；这次照原样用了它。
oneshot-using-kept-map = 用为这个文件夹保存的地图：上面可能有人或 Agent 改过的地方。要从代码重画，加上 --refresh（现在的地图会留一份在旁边）。
oneshot-kept-backup = 原来的地图留在 { $path }。
oneshot-large = 这个仓库太大，一次读不完它的代码，所以先画目录总览。要看某一部分的细节，就画它的子目录，例如：coevon map { $example }；要读全部代码，加上 --full。
oneshot-large-no-drill = 这个仓库太大，一次读不完它的函数，所以网页只到步骤这一层。加上 --full 可以带上函数。
oneshot-no-reader = 读代码的组件用不了，所以先画不带函数的目录总览。{ $problem }
oneshot-no-code = 这里没有能作为函数画到地图上的代码（可能都是测试、示例，或者是读代码的组件不认识的语言），所以先画目录总览。
oneshot-problems = 地图有 { $count } 处和代码对不上，网页照地图原样画出：
oneshot-problems-more = ……还有 { $count } 处
oneshot-stage-counting = 清点文件
oneshot-stage-page = 生成网页
oneshot-done = { $project }：{ $stages } 段、{ $steps } 步，{ $files } 个文件，用时 { $seconds } 秒。网页：{ $path }
oneshot-done-overview = { $project } 的目录总览：{ $stages } 段、{ $steps } 步，{ $files } 个文件，用时 { $seconds } 秒。网页：{ $path }
oneshot-page-drawing = 正在画 { $project } 的地图…
oneshot-page-drawing-note = 画好后，这个网页会自动换成地图。
oneshot-page-stopped = { $project } 的地图画到一半停下了
oneshot-page-stopped-note = 再运行一次 coevon map 就能重新画。
oneshot-page-failed = 没能画出 { $project } 的地图
