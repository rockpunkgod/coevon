"""archmap scan: clues for drafting a map, from any kind of project.

Finds where a program starts, the contexts that run on their own (interrupts,
RTOS tasks, threads, workers, frame loops, extension background pages), what
those contexts hand to each other (queues, semaphores, topics, IPC channels,
extension messages), the host extension points a plugin registers (commands,
hooks, events, MCP tools, routes), and the interfaces it talks to (peripherals,
buses, pins, external APIs, databases, serial ports, processes, windows).
Table-driven; a rule is a regex plus how to name what it found.
"""
import re
from pathlib import Path

from archcode import (C_FAMILY, ISR_DEF, CODE_SUFFIXES, _definitions, _spans, iter_code_files, read)

TOP = '文件顶层'

ENTRY_RULES = [
    (r'\b(?:int|void)\s+main\s*\(', 'main'),
    (r'\bvoid\s+app_main\s*\(', 'app_main（ESP-IDF 或用户入口）'),
    (r'^void\s+(?:setup|loop)\s*\(', 'Arduino setup / loop'),
    (r'^\s*Reset_Handler\s*:', '复位入口（启动文件）'),
    (r'\b(?:module_init|late_initcall|subsys_initcall)\s*\(', '内核模块入口'),
    (r'\bSYS_INIT\s*\(', 'Zephyr 启动时初始化'),
    (r'''if\s+__name__\s*==\s*['"]__main__['"]''', 'Python 入口'),
    (r'^func\s+main\s*\(', 'Go main'),
    (r'^fn\s+main\s*\(', 'Rust main'),
    (r'\.listen\s*\(|\bcreateServer\s*\(|\buvicorn\.run\s*\(|\bapp\.run\s*\(|\bserve_forever\s*\(', '服务启动'),
    (r'^export\s+(?:async\s+)?function\s+activate\s*\(|^\s*(?:async\s+)?activate\s*\(\s*context', 'VS Code 扩展激活'),
    (r'\bextends\s+Plugin\b', 'Obsidian 插件类'),
    (r'\bfigma\.showUI\s*\(', 'Figma 插件界面'),
    (r'\bchrome\.runtime\.onInstalled\b|\bbrowser\.runtime\.onInstalled\b', '浏览器扩展安装'),
    (r'\bnew\s+BrowserWindow\s*\(', 'Electron 窗口'),
    (r'^\s*\*?\s*Plugin Name:', 'WordPress 插件头'),
    (r'==UserScript==', '油猴脚本'),
    (r'\bnew\s+(?:Mcp)?Server\s*\(|\bFastMCP\s*\(', 'MCP 服务'),
]

# (category, pattern, how to name it: argument index | 'g1' | 'g2' | 'next_def' | None)
CONTEXT_RULES = [
    ('任务/线程', r'\bxTaskCreate(?:Static|PinnedToCore|RestrictedStatic)?\s*\(', 0),
    ('任务/线程', r'\bosThreadNew\s*\(', 0),
    ('任务/线程', r'\bK_THREAD_DEFINE\s*\(', 2),
    ('任务/线程', r'\bk_thread_create\s*\(', 3),
    ('任务/线程', r'\btx_thread_create\s*\(', 2),
    ('任务/线程', r'\brt_thread_create\s*\(', 1),
    ('任务/线程', r'\brt_thread_init\s*\(', 2),
    ('任务/线程', r'\bpthread_create\s*\(', 2),
    ('任务/线程', r'\bkthread_(?:run|create)\s*\(', 0),
    ('任务/线程', r'\b(?:INIT_WORK|INIT_DELAYED_WORK|k_work_init|K_WORK_DEFINE|tasklet_init)\s*\(', 1),
    ('任务/线程', r'\bThread::Create\s*\(|\b\w+thread\w*\.Create\s*\(', 1),
    ('任务/线程', r'\bstd::(?:thread|jthread)\s+\w+\s*\(', 0),
    ('任务/线程', r'\b(?:threading\.)?Thread\s*\([^)]*target\s*=\s*([\w.]+)', 'g1'),
    ('任务/线程', r'\b(?:multiprocessing\.)?Process\s*\([^)]*target\s*=\s*([\w.]+)', 'g1'),
    ('任务/线程', r'\.submit\s*\(', 0),
    ('任务/线程', r'\basyncio\.create_task\s*\(|\bensure_future\s*\(', 0),
    ('任务/线程', r'^\s*go\s+(?:func\b|([\w.]+)\s*\()', 'g1'),
    ('任务/线程', r'\bnew\s+(?:Shared)?Worker\s*\(', 0),
    ('任务/线程', r'\btokio::spawn\s*\(', 0),
    ('中断', r'\battachInterrupt\s*\(', 1),
    ('中断', r'\brequest_(?:threaded_)?irq\s*\(', 1),
    ('中断', r'\bdevm_request_(?:threaded_)?irq\s*\(', 2),
    ('中断', r'\bgpio_isr_handler_add\s*\(', 1),
    ('中断', r'\bgpio_init_callback\s*\(', 1),
    ('中断', r'\bIRQ_(?:DIRECT_)?CONNECT\s*\(', 2),
    ('中断', r'\b(?:HAL_)?NVIC_SetPriority\s*\(', 'irqprio'),
    ('定时', r'\bxTimerCreate(?:Static)?\s*\(', 4),
    ('定时', r'\bosTimerNew\s*\(', 0),
    ('定时', r'\b(?:k_timer_init|K_TIMER_DEFINE|timer_setup)\s*\(', 1),
    ('定时', r'\besp_timer_create\s*\(', None),
    ('定时', r'\bHAL_TIM_\w*Start_IT\s*\(', 0),
    ('定时', r'\bTimer::CreateTask\s*\(', 0),
    ('定时', r'\bsetInterval\s*\(', 0),
    ('定时', r'\b(?:add_job|schedule\.every)\s*\(', 0),
    ('定时', r'\bchrome\.alarms\.create\s*\(', 0),
    ('帧循环', r'\bvoid\s+(Update|FixedUpdate|LateUpdate|Start|Awake)\s*\(\s*\)', 'g1', {'.cs'}),
    ('帧循环', r'^func\s+(_process|_physics_process|_ready|_input)\s*\(', 'g1', {'.gd'}),
    ('帧循环', r'\brequestAnimationFrame\s*\(', 0),
]

EXTENSION_RULES = [
    (r'''\bvscode\.commands\.register(?:TextEditor)?Command\s*\(\s*['"`]([^'"`]+)''', 'g1', 'VS Code 命令'),
    (r'''\bvscode\.window\.register(\w+)Provider\s*\(\s*['"`]?([\w.-]+)''', 'g2', 'VS Code 视图'),
    (r'''\bvscode\.window\.createWebviewPanel\s*\(\s*['"`]([^'"`]+)''', 'g1', 'VS Code Webview'),
    (r'''\bvscode\.languages\.register(\w+)Provider\s*\(''', 'g1', 'VS Code 语言功能'),
    (r'''\bvscode\.(?:workspace|window|debug|tasks)\.(on\w+)\s*\(''', 'g1', 'VS Code 事件'),
    (r'''\b(?:chrome|browser)\.(\w+(?:\.\w+)?)\.(on\w+)\.addListener''', 'pair', '浏览器扩展事件'),
    (r'''\b(?:chrome|browser)\.contextMenus\.create\s*\(''', None, '右键菜单'),
    (r'''\bthis\.addCommand\s*\(\s*\{\s*id:\s*['"`]([^'"`]+)''', 'g1', 'Obsidian 命令'),
    (r'''\bthis\.register(View|MarkdownPostProcessor|MarkdownCodeBlockProcessor|EditorExtension|Event|DomEvent|Interval)\s*\(''', 'g1', 'Obsidian 注册'),
    (r'''\bthis\.add(RibbonIcon|SettingTab|StatusBarItem)\s*\(''', 'g1', 'Obsidian 界面'),
    (r'''\bfigma\.(?:on|once)\s*\(\s*['"`]([^'"`]+)''', 'g1', 'Figma 事件'),
    (r'''\badd_(action|filter)\s*\(\s*['"]([^'"]+)''', 'g2', 'WordPress 钩子'),
    (r'''\badd_shortcode\s*\(\s*['"]([^'"]+)''', 'g1', 'WordPress 短代码'),
    (r'''\bregister_rest_route\s*\(\s*['"]([^'"]+)['"]\s*,\s*['"]([^'"]+)''', 'pair', 'WordPress REST'),
    (r'''\bapp\.on\s*\(\s*['"]([\w-]+)''', 'g1', 'Electron 应用事件'),
    (r'''\bglobalShortcut\.register\s*\(\s*['"]([^'"]+)''', 'g1', '全局快捷键'),
    (r'''\bcontextBridge\.exposeInMainWorld\s*\(\s*['"]([^'"]+)''', 'g1', 'Electron 预加载暴露'),
    (r'''\b(?:server|mcp)\.(?:tool|registerTool)\s*\(\s*['"]([^'"]+)''', 'g1', 'MCP 工具'),
    (r'''\b(?:server|mcp)\.(?:resource|registerResource|prompt|registerPrompt)\s*\(\s*['"]([^'"]+)''', 'g1', 'MCP 资源或提示'),
    (r'''^\s*@(?:\w+\.)?tool\s*(?:\(|$)''', 'next_def', 'MCP 工具'),
    (r'''^\s*@(?:\w+\.)?(?:resource|prompt)\s*\(''', 'next_def', 'MCP 资源或提示'),
    (r'''\bsetRequestHandler\s*\(\s*(\w+)''', 'g1', 'MCP 请求处理'),
    (r'''\bapp\.(?:command|event|action|message|shortcut)\s*\(\s*['"]([^'"]+)''', 'g1', '机器人命令或事件'),
    (r'''^\s*@(?:bot|client|tree|app)\.(?:command|event|listen)\b''', 'next_def', '机器人命令或事件'),
    (r'''\b(?:bot|client)\.(?:on|command|hears)\s*\(\s*['"]([^'"]+)''', 'g1', '机器人命令或事件'),
    (r'''\badd_parser\s*\(\s*['"]([^'"]+)''', 'g1', '命令行子命令'),
    (r'''^\s*@(?:\w+\.)?(?:command|group)\s*\(''', 'next_def', '命令行子命令'),
    (r'''\bprogram\.command\s*\(\s*['"]([^'"\s]+)''', 'g1', '命令行子命令'),
    (r'''\bUse:\s*"([^"\s]+)''', 'g1', '命令行子命令'),
    (r'''^\s*@(?:\w+\.)?(?:route|get|post|put|patch|delete|websocket|api_route)\s*\(\s*['"]([^'"]+)''', 'g1', 'HTTP 接口'),
    (r'''\b(?:app|router|server)\.(?:get|post|put|patch|delete|use|all)\s*\(\s*['"`]([^'"`]+)''', 'g1', 'HTTP 接口'),
    (r'''\b(?:http\.HandleFunc|mux\.HandleFunc|r\.HandleFunc)\s*\(\s*"([^"]+)''', 'g1', 'HTTP 接口'),
    (r'''\b(?:path|re_path|url)\s*\(\s*r?['"]([^'"]+)['"]\s*,''', 'g1', 'HTTP 接口'),
    (r'''@match\s+(\S+)''', 'g1', '油猴匹配网址'),
]

# message channels and shared objects: (pattern, verb, how to name it)
HANDOFF_RULES = [
    (r'\b(xQueue\w+|xSemaphore\w+|xEventGroup\w+|xTaskNotify\w*|ulTaskNotify\w+|xStreamBuffer\w+|xMessageBuffer\w+|'
     r'osMessageQueue\w+|osSemaphore\w+|osMutex\w+|osEventFlags\w+|osThreadFlags\w+|'
     r'k_msgq_\w+|K_MSGQ_DEFINE|k_sem_\w+|K_SEM_DEFINE|k_mutex_\w+|K_MUTEX_DEFINE|k_fifo_\w+|K_FIFO_DEFINE|'
     r'k_event_\w+|k_pipe_\w+|rt_mq_\w+|rt_sem_\w+|rt_mutex_\w+|rt_event_\w+|rt_mb_\w+|tx_queue_\w+|tx_semaphore_\w+|'
     r'tx_event_flags_\w+|ring_buf_\w+|lwrb_\w+|kfifo_\w+|'
     r'HAL_\w+_(?:Transmit|Receive|TransmitReceive)_(?:DMA|IT)|HAL_DMA_Start\w*)\s*\(', 'call', 'arg0'),
    (r'''\bTopic::Create\s*<[^>]*>\s*\(\s*"([^"]+)''', '建', 'g1'),
    (r'''\bTopic::Find(?:OrCreate)?\s*<?[^(]*\(\s*"([^"]+)''', '用', 'g1'),
    (r'''\b(?:Sync|ASync|Queued|Callback)?Subscriber\s*<[^>]*>\s*\w*\s*[({]\s*"([^"]+)''', '读', 'g1'),
    (r'''\b(\w+)\.Publish(?:FromCallback)?\s*\(''', '写', 'g1'),
    (r'''\bcreate_publisher\s*(?:<[^>]*>)?\s*\(\s*(?:[^,]+,\s*)?['"]([^'"]+)''', '写', 'g1'),
    (r'''\badvertise\s*<[^>]*>\s*\(\s*['"]([^'"]+)''', '写', 'g1'),
    (r'''\bcreate_subscription\s*(?:<[^>]*>)?\s*\(\s*(?:[^,]+,\s*)?['"]([^'"]+)''', '读', 'g1'),
    (r'''\.subscribe\s*\(\s*['"]([^'"]+)''', '读', 'g1'),
    (r'''\.publish\s*\(\s*['"]([^'"]+)''', '写', 'g1'),
    (r'''\bipcMain\.(?:handle|on|once)\s*\(\s*['"]([^'"]+)''', '读', 'g1'),
    (r'''\bipcRenderer\.(?:invoke|send|sendSync)\s*\(\s*['"]([^'"]+)''', '写', 'g1'),
    (r'''\bwebContents\.send\s*\(\s*['"]([^'"]+)''', '写', 'g1'),
    (r'''\b(?:chrome|browser)\.runtime\.sendMessage\s*\(''', '写', '扩展消息 runtime'),
    (r'''\b(?:chrome|browser)\.tabs\.sendMessage\s*\(''', '写', '扩展消息 tabs'),
    (r'''\b(?:chrome|browser)\.runtime\.onMessage\.addListener''', '读', '扩展消息 runtime'),
    (r'''\b(?:chrome|browser)\.runtime\.connect\s*\(|\bport\.postMessage\s*\(''', '写', '扩展长连接 port'),
    (r'''\b(?:chrome|browser)\.runtime\.onConnect\.addListener|\bport\.onMessage\.addListener''', '读', '扩展长连接 port'),
    (r'''\b(?:chrome|browser)\.storage\.(\w+)\.set\s*\(''', '写', 'storage.g1'),
    (r'''\b(?:chrome|browser)\.storage\.(\w+)\.get\s*\(|\b(?:chrome|browser)\.storage\.onChanged''', '读', 'storage.g1'),
    (r'''\blocalStorage\.setItem\s*\(\s*['"`]([^'"`]+)''', '写', 'g1'),
    (r'''\blocalStorage\.getItem\s*\(\s*['"`]([^'"`]+)''', '读', 'g1'),
    (r'''\b(?:panel\.)?webview\.postMessage\s*\(|\bvscode\.postMessage\s*\(''', '写', 'Webview 消息'),
    (r'''\bonDidReceiveMessage\s*\(|addEventListener\s*\(\s*['"]message['"]''', '读', 'Webview / 窗口消息'),
    (r'''\bfigma\.ui\.postMessage\s*\(|\bparent\.postMessage\s*\(''', '写', 'Figma 界面消息'),
    (r'''\bfigma\.ui\.onmessage\b|\bonmessage\s*=''', '读', 'Figma 界面消息'),
    (r'''\bwindow\.postMessage\s*\(''', '写', 'Webview / 窗口消息'),
    (r'''\bnew\s+BroadcastChannel\s*\(\s*['"`]([^'"`]+)''', '建', 'g1'),
    (r'''\.emit\s*\(\s*['"`]([\w:.\-/]+)''', '写', 'g1'),
    (r'''\.(?:on|once|addListener)\s*\(\s*['"`]([\w:.\-/]+)['"`]\s*,''', '读', 'g1'),
    (r'''\b(\w+)\s*=\s*(?:queue\.|asyncio\.|multiprocessing\.)?(?:Queue|SimpleQueue|PriorityQueue|Event|Condition|Semaphore)\s*\(''', '建', 'g1', {'.py'}),
    (r'''\b(\w+)\s*:?=\s*make\s*\(\s*chan\b''', '建', 'g1', {'.go'}),
    (r'''\b(\w+)\.put(?:_nowait)?\s*\(''', '写', 'g1q', {'.py'}),
    (r'''\b(\w+)\.get(?:_nowait)?\s*\(\s*\)''', '读', 'g1q', {'.py'}),
]

# interfaces: (pattern, kind, how to name it)
INTERFACE_RULES = [
    (r'\b(\w+)_HandleTypeDef\s+(\w+)\s*[;=]', 'HAL 句柄', 'g1:g2'),
    (r'\b(\w+)\.Instance\s*=\s*(\w+)', '外设实例', 'g2<g1'),
    (r'\bLL_(\w+?)_Init\s*\(\s*(\w+)', 'LL 外设', 'g2'),
    (r'\bDT_(?:NODELABEL|ALIAS|CHOSEN)\s*\(\s*(\w+)', '设备树节点', 'g1'),
    (r'\b(uart|i2c|spi|twai|i2s|ledc|rmt|adc_oneshot|pcnt|mcpwm)_(?:driver_install|param_config|bus_initialize|new_\w+|channel_config)\s*\(\s*(\w+)?', 'ESP-IDF 外设', 'g1:g2'),
    (r'\b(esp_wifi_init|esp_mqtt_client_init|httpd_start|esp_http_client_init|esp_now_init|esp_ble_\w+)\s*\(', 'ESP-IDF 联网', 'g1'),
    (r'\b(Serial\d?|Serial[A-Z]\w*)\.begin\s*\(\s*(\d+)?', 'Arduino 串口', 'g1:g2'),
    (r'\b(Wire\d?|SPI\d?|WiFi|CAN\d?|Ethernet|BLE\w*)\.begin\s*\(', 'Arduino 总线', 'g1'),
    (r'\bpinMode\s*\(\s*(\w+)\s*,\s*(\w+)', 'Arduino 引脚', 'g1:g2'),
    (r'''\bopen\s*\(\s*"(/dev/[^"]+)"''', 'Linux 设备文件', 'g1'),
    (r'''"(/sys/class/[^"]+)"''', 'Linux sysfs', 'g1'),
    (r'\b(i2c_add_driver|spi_register_driver|platform_driver_register|module_platform_driver|usb_register)\s*\(\s*&?(\w+)', 'Linux 驱动注册', 'g2'),
    (r'''\.compatible\s*=\s*"([^"]+)"''', 'Linux 设备匹配', 'g1'),
    (r'''\bFindOrExit\s*<\s*(?:\w+::)*(\w+)\s*>\s*\(\s*\{\s*"([^"]+)"''', '硬件别名', 'g2:g1'),
    (r'''\b(?:\w+::)*STM32(\w+)\s+(\w+)\s*\(\s*&(\w+)''', '外设封装', 'g2<g3'),
    (r'''\brequests\.(?:get|post|put|delete|patch|request)\s*\(\s*f?['"]([^'"]+)''', '外部 HTTP', 'url'),
    (r'''\bhttpx\.(?:\w+)\s*\(\s*f?['"]([^'"]+)''', '外部 HTTP', 'url'),
    (r'''\burlopen\s*\(\s*f?['"]([^'"]+)''', '外部 HTTP', 'url'),
    (r'''\bfetch\s*\(\s*[`'"]([^`'"]+)''', '外部 HTTP', 'url'),
    (r'''\baxios\.\w+\s*\(\s*[`'"]([^`'"]+)''', '外部 HTTP', 'url'),
    (r'''\bhttp\.(?:Get|Post|NewRequest)\s*\(\s*(?:"[A-Z]+",\s*)?"([^"]+)''', '外部 HTTP', 'url'),
    (r'''['"](https?://[^'"\s{}]+)''', '外部地址', 'url'),
    (r'\b(OpenAI|Anthropic|AsyncOpenAI|AsyncAnthropic|genai\.Client|Groq|Mistral)\s*\(', '模型服务', 'g1'),
    (r'''\bboto3\.(?:client|resource)\s*\(\s*['"](\w+)''', '云服务', 'g1'),
    (r'\b(smtplib\.SMTP\w*|imaplib\.IMAP4\w*|nodemailer\.createTransport)\s*\(', '邮件', 'g1'),
    (r'''\bsqlite3\.connect\s*\(\s*f?['"]?([^'",)]+)''', '数据库', 'g1'),
    (r'''\bcreate_engine\s*\(\s*f?['"]([^'":]+)''', '数据库', 'g1'),
    (r'\b(psycopg2?|pymysql|mysql\.connector|asyncpg|aiosqlite)\.connect\s*\(', '数据库', 'g1'),
    (r'\b(MongoClient|redis\.(?:Redis|StrictRedis)|Redis|PrismaClient|Database|DataSource)\s*\(', '数据库', 'g1'),
    (r'''\bCREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?["`\[]?(\w+)''', '数据表', 'g1'),
    (r'''\bserial\.Serial\s*\(\s*['"]?([^'",)]+)''', '串口', 'g1'),
    (r'''\bnew\s+SerialPort\s*\(\s*\{?\s*(?:path:\s*)?['"`]?([^'"`,)}]+)''', '串口', 'g1'),
    (r'\bsocket\.socket\s*\(', '套接字', None),
    (r'''\.bind\s*\(\s*\(\s*['"]?([^'",)]*)['"]?\s*,\s*(\d+)''', '监听端口', 'g1:g2'),
    (r'''\bnew\s+WebSocket\s*\(\s*[`'"]([^`'"]+)''', 'WebSocket', 'url'),
    (r'''\bwebsockets\.(?:serve|connect)\s*\(''', 'WebSocket', None),
    (r'''\bsubprocess\.(?:run|Popen|call|check_call|check_output)\s*\(\s*\[?\s*f?['"]([^'"\s]+)''', '外部程序', 'g1'),
    (r'''\b(?:child_process\.)?(?:spawn|execFile|exec)\s*\(\s*['"`]([^'"`\s]+)''', '外部程序', 'g1'),
    (r'''\bexec\.Command\s*\(\s*"([^"]+)''', '外部程序', 'g1'),
    (r'\b(win32gui|win32api|win32con|pywinauto|ctypes\.windll\.\w+|FindWindow\w*|PrintWindow|PostMessage\w*)\b', '窗口与桌面', 'g1'),
    (r'\b(tkinter\.Tk|QApplication|QMainWindow|webview\.create_window|wx\.App)\s*\(', '桌面界面', 'g1'),
    (r'''\bos\.(?:environ(?:\.get)?\s*[\[(]|getenv\s*\()\s*['"]([A-Z][A-Z0-9_]+)''', '环境变量', 'g1'),
    (r'''\bprocess\.env\.([A-Z][A-Z0-9_]+)''', '环境变量', 'g1'),
    (r'''\b(?:os\.)?Getenv\s*\(\s*"([A-Z][A-Z0-9_]+)''', '环境变量', 'g1'),
]

CALLBACK_NAME = re.compile(r'^(?:HAL_\w+Callback|\w+_(?:IRQHandler|Handler|ISR|isr|irq_handler|cb|callback)|\w+(?:Callback|Isr|ISR))$')
TIMER_NAME = re.compile(r'^(?:SysTick_Handler|HAL_TIM_PeriodElapsedCallback|vApplicationTickHook|TIM\d+_IRQHandler)$')
_compiled = {}


def _re(pattern):
    if pattern not in _compiled:
        _compiled[pattern] = re.compile(pattern)
    return _compiled[pattern]


def call_args(text, open_at):
    """Arguments of the call whose '(' is at text[open_at], split at top-level commas."""
    depth, current, args = 0, '', []
    for ch in text[open_at:]:
        if ch in '([{':
            depth += 1
            if depth == 1:
                continue
        elif ch in ')]}':
            depth -= 1
            if depth == 0:
                args.append(current.strip())
                return args
        elif ch == ',' and depth == 1:
            args.append(current.strip())
            current = ''
            continue
        current += ch
    return args


def ident(arg):
    if not arg:
        return ''
    if re.fullmatch(r'''\s*["'].*["']\s*''', arg):
        return arg.strip()
    names = re.findall(r'[A-Za-z_]\w*', arg)
    return names[-1] if names else arg.strip()


def verb_of(call):
    lower = call.lower()
    if re.search(r'create|define|_init$|^k_\w+_init|new$', lower):
        return '建'
    if call.startswith('HAL_'):
        return '启动'
    if re.search(r'receive|take|get|wait|read|pend|pop|acquire|obtain|recv|peek|subscribe|listen', lower):
        return '读'
    if re.search(r'send|give|put|post|set|notify|write|transmit|signal|release|push|clear|publish|emit', lower):
        return '写'
    return '用'


def _host(url):
    m = re.match(r'https?://([^/:?#]+)', url)
    if m:
        return m[1]
    return url[:60]


def _name(m, how, line, lines, index, defs_after):
    if how is None:
        return ''
    if how == 'next_def':
        return defs_after(index)
    if how == 'url':
        return _host(m[1])
    if how == 'pair':
        return f'{m[1]}.{m[2]}'
    if how.startswith('storage.'):
        return 'storage.' + (m[1] or '')
    if how == 'g1q':
        return m[1] if re.search(r'q(?:ueue)?$|_q$|inbox|outbox|jobs|tasks', m[1], re.I) else ''
    if ':' in how:
        a, b = how.split(':')
        first, second = m[int(a[1])], m[int(b[1])] if m.lastindex and m.lastindex >= int(b[1]) else None
        return f'{first}（{second}）' if second else (first or '')
    if '<' in how:
        a, b = how.split('<')
        return f'{m[int(a[1])]} ← {m[int(b[1])]}'
    if how.startswith('g'):
        return m[int(how[1])] or ''
    return how


def scan(root, include_vendor=False):
    root = Path(root)
    found = {k: [] for k in ('入口', '中断', '中断回调', '任务/线程', '定时', '帧循环', '宿主扩展点')}
    handoffs, interfaces, sizes, skipped = {}, {}, [], {}
    files = 0
    entry = [(_re(p), label) for p, label in ENTRY_RULES]
    contexts = [(r[0], _re(r[1]), r[2], r[3] if len(r) > 3 else None) for r in CONTEXT_RULES]
    extensions = [(_re(p), how, label) for p, how, label in EXTENSION_RULES]
    handoff_rules = [(_re(r[0]), r[1], r[2], r[3] if len(r) > 3 else None) for r in HANDOFF_RULES]
    interface_rules = [(_re(p), kind, how) for p, kind, how in INTERFACE_RULES]
    for path in iter_code_files(root, include_vendor, skipped):
        files += 1
        rel = path.relative_to(root).as_posix()
        text = read(path)
        suffix = path.suffix.lower()
        lines = text.splitlines()
        defs = _definitions(lines, suffix)
        blocks = iter(_spans(lines, suffix, defs))
        sizes.append((len([d for d in defs if d[3] == 'block']), len(lines), rel))

        def defs_after(index):
            for line_no, _, name, kind in defs:
                if kind == 'block' and index < line_no <= index + 4:
                    return name
            return ''

        for line_no, _, name, kind in defs:
            if kind != 'block' or suffix not in C_FAMILY | {'.s', '.asm'}:
                continue
            if TIMER_NAME.match(name):
                found['定时'].append((rel, line_no, name, '时基 / 定时中断'))
            elif name == 'Reset_Handler' or name.endswith('Error_Handler'):
                continue
            elif re.search(r'_IRQHandler$|_Handler$|_(?:isr|ISR|irq|IRQ)$|^ISR$', name) or ISR_DEF.match(lines[line_no - 1]):
                found['中断'].append((rel, line_no, name, '中断服务函数'))
            elif CALLBACK_NAME.match(name):
                found['中断回调'].append((rel, line_no, name, '回调（常在中断或驱动里被调用）'))
        python_like = suffix in ('.py', '.sh', '.rb', '.ps1')
        # Definitions are in source order and there is at most one per line.
        # The most recent active block is the last one returned by enclosing().
        active = []
        upcoming = next(blocks, None)
        for index, line in enumerate(lines):
            stripped = line.strip()
            if not stripped or stripped.startswith(('//', '/*', '* ')) or (python_like and stripped.startswith('#')):
                if not stripped.startswith(('// @', '// ==')):
                    continue
            line_no = index + 1
            while upcoming is not None and upcoming[0] <= line_no:
                if upcoming[1] >= line_no:
                    active.append(upcoming)
                upcoming = next(blocks, None)
            while active and active[-1][1] < line_no:
                active.pop()
            where = active[-1][2] if active else TOP
            place = TOP if where == TOP else f'在 {where} 里'
            joined = None
            declaration = stripped.endswith(';') and not re.search(r'init|SYS_INIT|module_|==|listen|run', stripped)
            for rule, label in entry:
                if rule.search(line) and not declaration:
                    found['入口'].append((rel, index + 1, where if where != TOP else stripped[:48], label))
            for category, rule, arg, only in contexts:
                if only and suffix not in only:
                    continue
                m = rule.search(line)
                if not m:
                    continue
                if arg == 'irqprio':
                    joined = joined or ' '.join(l.strip() for l in lines[index:index + 8])
                    m2 = rule.search(joined)
                    args = call_args(joined, m2.end() - 1) if m2 else []
                    target = f'{ident(args[0])} 优先级 {args[1]}' if len(args) > 1 else ''
                elif arg == 'g1':
                    target = m[1] or ''
                elif arg is None:
                    target = ''
                else:
                    joined = joined or ' '.join(l.strip() for l in lines[index:index + 8])
                    m2 = rule.search(joined)
                    args = call_args(joined, m2.end() - 1) if m2 and m2[0].endswith('(') else []
                    target = ident(args[arg]) if len(args) > arg else ''
                call = re.sub(r'\s*\($', '', m[0].strip())[:40]
                found[category].append((rel, index + 1, target or '？', f'{call}，{place}'))
            for rule, how, label in extensions:
                m = rule.search(line)
                if m:
                    name = _name(m, how, line, lines, index, defs_after) or where
                    found['宿主扩展点'].append((rel, index + 1, name, f'{label}，{place}'))
            for rule, verb, how, only in handoff_rules:
                if only and suffix not in only:
                    continue
                for m in rule.finditer(line):
                    if how == 'arg0':
                        joined = joined or ' '.join(l.strip() for l in lines[index:index + 8])
                        call = m[1]
                        m2 = re.search(re.escape(call) + r'\s*\(', joined)
                        args = call_args(joined, m2.end() - 1) if m2 else []
                        v = verb_of(call)
                        if v == '建':
                            lhs = re.search(rf'(\w+)\s*=\s*{re.escape(call)}', line)
                            obj = lhs[1] if lhs else ident(args[0]) if args else ''
                        else:
                            obj = ident(args[0]) if args else ''
                    else:
                        v, call = verb, m[0].strip()[:40]
                        obj = _name(m, how, line, lines, index, defs_after) if how.startswith(('g', 'storage')) else how
                    if obj:
                        handoffs.setdefault(obj, []).append((v, where, rel, index + 1, call))
            for rule, kind, how in interface_rules:
                for m in rule.finditer(line):
                    name = _name(m, how, line, lines, index, defs_after) or kind
                    if kind == '外部地址' and re.search(r'localhost|127\.0\.0\.1|example\.(com|org)|schemas?\.|w3\.org', name):
                        continue
                    interfaces.setdefault((kind, name), []).append((where, rel, index + 1))
    return dict(found=found, handoffs=handoffs, interfaces=interfaces, sizes=sorted(sizes, reverse=True),
                skipped=skipped, files=files)


NOTES = {'入口': '程序从哪里开始', '中断': '中断上下文，要快、不能阻塞', '中断回调': '名字像回调的函数',
         '任务/线程': '各自独立运行的执行线', '定时': '周期性触发', '帧循环': '引擎每帧调用',
         '宿主扩展点': '插件向宿主注册的命令、事件、钩子、接口'}


def print_scan(root, result, limit=40):
    skipped = ('；跳过第三方目录：' + '、'.join(f'{k}（{v} 个文件）' for k, v in result['skipped'].items())
               + '，加 --all 一起扫') if result['skipped'] else ''
    print(f'扫描 {root}：{result["files"]} 个代码文件{skipped}。')
    print('起草地图用的线索：执行线按执行上下文分，交接物是段与段之间交出去的东西，接口是要画成“接口模块”的东西。以读代码为准。\n')
    for category, items in result['found'].items():
        if not items:
            continue
        print(f'{category}（{NOTES[category]}）')
        seen = set()
        shown = 0
        for rel, line, name, label in items:
            key = (rel, name, label)
            if key in seen:
                continue
            seen.add(key)
            shown += 1
            if shown <= limit:
                print(f'  {rel}:{line}  {name}  — {label}')
        if shown > limit:
            print(f'  ……还有 {shown - limit} 处')
        print()
    if result['handoffs']:
        print('交接物（谁建、谁写、谁读）')
        ranked = sorted(result['handoffs'].items(), key=lambda kv: (-len({v for v, *_ in kv[1]}), -len(kv[1])))
        for obj, uses in ranked[:limit]:
            parts = []
            for verb in ('建', '写', '读', '启动', '用'):
                where = sorted({f'{w}（{rel}:{line}）' for v, w, rel, line, _ in uses if v == verb})
                if where:
                    parts.append(f'{verb} ' + '、'.join(where[:4]) + (f' 等 {len(where)} 处' if len(where) > 4 else ''))
            print(f'  {obj}：' + '；'.join(parts))
        if len(ranked) > limit:
            print(f'  ……还有 {len(ranked) - limit} 个')
        print()
    if result['interfaces']:
        print('接口（画成接口模块：外设、总线、外部服务、数据、进程、窗口、环境变量……）')
        by_kind = {}
        for (kind, name), uses in result['interfaces'].items():
            by_kind.setdefault(kind, []).append((name, uses))
        for kind, items in by_kind.items():
            print(f'  {kind}')
            for name, uses in sorted(items, key=lambda kv: -len(kv[1]))[:limit // 2]:
                where = sorted({f'{w}（{rel}:{line}）' for w, rel, line in uses})
                print(f'    {name}：' + '、'.join(where[:3]) + (f' 等 {len(where)} 处' if len(where) > 3 else ''))
        print()
    print('定义最多的文件')
    for count, lines, rel in result['sizes'][:12]:
        print(f'  {rel}  {count} 个函数或类，{lines} 行')
