"""archmap import: turn a project's own configuration into interface modules.

CubeMX .ioc (peripherals, pins, DMA, NVIC, clocks, FreeRTOS objects), browser
extension manifests, VS Code extensions, Claude Code plugins and skills, MCP
server lists, Obsidian and Figma plugins, package.json and pyproject.toml
(entry points, CLIs, notable dependencies), Zephyr devicetree overlays and
docker compose files. Each importer returns modules plus hints (suggested
execution lanes, settings files); `archmap import --merge` writes the modules
into docs/arch-map.json, keeping what a person or agent wrote by hand.
"""
import json
import re
from pathlib import Path

from archcode import SKIP_DIRS, VENDOR_DIRS, definitions, iter_code_files, read, word_in


def slug(text):
    s = re.sub(r'[^a-z0-9]+', '-', str(text).lower()).strip('-')
    return s or 'module'


LIST_FIELDS = ('pins', 'irq', 'dma', 'code', 'match', 'via')


def module(id, name, kind, group, **extra):
    m = dict(id=slug(id), name=name, kind=kind, group=group)
    m.update({k: v for k, v in extra.items() if v not in (None, '', [], {})})
    for key in LIST_FIELDS:
        if key in extra and extra[key] == []:
            m[key] = []                      # filled in later; empty ones are dropped before returning
    if 'config' in extra and extra['config'] == {}:
        m['config'] = {}
    return m


def tidy(m):
    for key in LIST_FIELDS + ('config',):
        if key in m and not m[key]:
            del m[key]
    return m


def rel(path, root):
    try:
        return Path(path).resolve().relative_to(Path(root).resolve()).as_posix()
    except ValueError:
        return Path(path).as_posix()


# ---------------------------------------------------------------- code helpers for linking

class CodeIndex:
    """Definitions and text of the project's own code, for finding init functions, handlers and aliases."""

    def __init__(self, root):
        self.root = Path(root)
        self.defs = {}      # name -> [rel path]
        self.texts = {}     # rel path -> text
        for path in iter_code_files(self.root):
            r = rel(path, self.root)
            text = read(path)
            self.texts[r] = text
            for _, _, name, kind in definitions(text, path.suffix.lower()):
                if kind == 'block':
                    self.defs.setdefault(name, []).append(r)

    def anchor(self, name):
        files = self.defs.get(name)
        return f'{files[0]}:{name}' if files else None

    def find_defs(self, pattern):
        rx = re.compile(pattern)
        return sorted(n for n in self.defs if rx.fullmatch(n))

    def grep(self, pattern):
        rx = re.compile(pattern)
        for r, text in self.texts.items():
            for line in text.splitlines():
                for m in rx.finditer(line):
                    yield r, line, m

    def aliases(self, handle):
        """Names other code uses for a hardware handle: wrapper objects built from it, and the strings they are filed under."""
        names = set()
        for _, _, m in self.grep(rf'(?:[\w:<>]+)\s+(\w+)\s*[({{]\s*&{re.escape(handle)}\b'):
            names.add(m[1])
        strings = set()
        for name in list(names):
            for _, line, m in self.grep(rf'\{{\s*{re.escape(name)}\s*,\s*\{{([^}}]*)\}}'):
                strings.update(re.findall(r'"([^"]+)"', m[1]))
        return sorted(names), sorted(strings)


# ---------------------------------------------------------------- CubeMX .ioc

IOC_KINDS = [
    (r'^(USART|UART|LPUART)', '串口', '外设'),
    (r'^(QUADSPI|OCTOSPI|XSPI)', '外部 Flash', '存储'),
    (r'^SPI', 'SPI', '外设'),
    (r'^(I2C|FMPI2C)', 'I2C', '外设'),
    (r'^(CAN|FDCAN)', 'CAN', '外设'),
    (r'^(TIM|LPTIM|HRTIM)', '定时器', '外设'),
    (r'^ADC', 'ADC', '外设'),
    (r'^DAC', 'DAC', '外设'),
    (r'^(USB|OTG)', 'USB', '外设'),
    (r'^ETH', '以太网', '外设'),
    (r'^(SDIO|SDMMC)', '存储卡', '存储'),
    (r'^(FMC|FSMC)', '外部存储', '存储'),
    (r'^(I2S|SAI|SPDIF)', '音频', '外设'),
    (r'^(LTDC|DMA2D|DSIHOST|JPEG)', '显示', '外设'),
    (r'^DCMI', '摄像头', '外设'),
    (r'^(IWDG|WWDG)', '看门狗', '系统'),
    (r'^RTC', '实时时钟', '系统'),
    (r'^(CRC|RNG|HASH|CRYP|AES|PKA|CORDIC|FMAC)', '计算单元', '系统'),
    (r'^(FREERTOS|THREADX|AZRTOS)', 'RTOS', '中间件'),
    (r'^(FATFS|LWIP|USB_DEVICE|USB_HOST|MBEDTLS|LIBJPEG|PDM2PCM|STM32_WPAN|OPENAMP|TOUCHSENSING)', '中间件', '中间件'),
    (r'^SYS', '调试与时基', '系统'),
]
SYSTEM_IRQ = re.compile(r'^(NonMaskableInt|HardFault|MemoryManagement|BusFault|UsageFault|SVCall|DebugMonitor|PendSV|SysTick)_IRQn$')
DMA_WORDS = {'DMA_PERIPH_TO_MEMORY': '外设→内存', 'DMA_MEMORY_TO_PERIPH': '内存→外设', 'DMA_MEMORY_TO_MEMORY': '内存→内存',
             'DMA_CIRCULAR': '循环', 'DMA_NORMAL': '单次', 'DMA_PFCTRL': '外设流控'}


def parse_ioc(text):
    props = {}
    for line in text.splitlines():
        if not line or line.startswith('#') or '=' not in line:
            continue
        key, _, value = line.partition('=')
        props[key.strip()] = value.replace('\\:', ':').replace('\\#', '#').replace('\\n', ' ').strip()
    return props


def _ioc_kind(ip):
    for pattern, kind, group in IOC_KINDS:
        if re.match(pattern, ip):
            return kind, group
    return '外设', '外设'


def _ip_core(ip):
    return re.sub(r'^USB_', '', ip)


def import_ioc(path, root):
    props = parse_ioc(read(path))
    code = CodeIndex(root)
    ips = [v for k, v in props.items() if re.fullmatch(r'Mcu\.IP\d+', k)]
    pins = [v for k, v in props.items() if re.fullmatch(r'Mcu\.Pin\d+', k)]
    mcu = props.get('Mcu.UserName') or props.get('Mcu.Name') or ''
    modules, hints = {}, []
    real_ips = [ip for ip in ips if ip not in ('NVIC', 'RCC', 'DMA', 'GPIO')]

    def owner(signal):
        best = ''
        for ip in real_ips:
            core = _ip_core(ip)
            for name in {ip, core}:
                if (signal == name or signal.startswith(name + '_')) and len(name) > len(best):
                    best = ip
        return best

    for ip in real_ips:
        kind, group = _ioc_kind(ip)
        config = {}
        for key, value in props.items():
            if key.startswith(ip + '.') and not key.endswith(('.IPParameters', '.IPParametersWithoutCheck')):
                name = key[len(ip) + 1:]
                if ip in ('FREERTOS',) and re.match(r'(Tasks|Queues|Timers|Mutexes|Semaphores|BinarySemaphores|'
                                                    r'CountingSemaphores|Events|FootprintOK)\d*$', name):
                    continue
                config[name] = value
        modules[ip] = module(ip, ip, kind, group, config=config, pins=[], irq=[], dma=[], code=[], match=[ip],
                             source='CubeMX')

    gpio = module('gpio', 'GPIO', 'GPIO', '外设', pins=[], irq=[], code=[], match=[], source='CubeMX')
    for pin in pins:
        if pin.startswith('VP_'):
            mode = props.get(pin + '.Mode', '')
            signal = props.get(pin + '.Signal', '')
            ip = owner(signal.split('_VS_')[0] if '_VS_' in signal else signal) or owner(pin[3:])
            if ip and mode:
                modules[ip].setdefault('config', {})['虚拟功能'] = f'{signal or pin}（{mode}）'
            continue
        signal = props.get(pin + '.Signal', '')
        label = props.get(pin + '.GPIO_Label', '')
        base = pin.split('-')[0].split(' ')[0]
        entry = {k: v for k, v in dict(pin=base, signal=signal, label=label, mode=props.get(pin + '.Mode', '')).items() if v}
        ip = owner(signal)
        if ip:
            modules[ip]['pins'].append(entry)
        elif signal.startswith(('GPIO', 'GPXTI')) or not signal:
            gpio['pins'].append(entry)
            if label:
                gpio['match'].append(label + '_Pin')
    for key, value in props.items():
        m = re.fullmatch(r'NVIC\.(\w+_IRQn)', key)
        if not m:
            continue
        fields = value.split(':')
        if not fields or fields[0] != 'true':
            continue
        irq = dict(name=m[1], priority=fields[1] if len(fields) > 1 else '', sub=fields[2] if len(fields) > 2 else '')
        handler = m[1][:-5] + '_IRQHandler'
        if SYSTEM_IRQ.match(m[1]):
            continue
        attached = False
        for ip in real_ips:
            if re.search(rf'(^|_){re.escape(_ip_core(ip))}(_|$)', m[1]):
                modules[ip]['irq'].append(irq)
                attached = True
        if re.match(r'EXTI', m[1]):
            gpio['irq'].append(irq)
            attached = True
        if re.match(r'DMA\d', m[1]):
            attached = True                                   # shown on the stream's peripheral
        anchor = code.anchor(handler)
        for ip in real_ips:
            if irq in modules[ip]['irq'] and anchor:
                modules[ip]['code'].append(anchor)
                modules[ip]['match'].append(handler)
        if not attached:
            hints.append(f'中断 {m[1]}（优先级 {irq["priority"]}）没有对应到外设')
    requests = [v for k, v in props.items() if re.fullmatch(r'Dma\.Request\d+', k)]
    dma_module = module('dma', 'DMA', 'DMA', '外设', config={}, code=[], source='CubeMX')
    for req in requests:
        prefix = next((k[:-len('.Instance')] for k in props if k.startswith(f'Dma.{req}.') and k.endswith('.Instance')), '')
        stream = props.get(prefix + '.Instance', '')
        entry = dict(request=req, stream=stream,
                     dir=DMA_WORDS.get(props.get(prefix + '.Direction', ''), props.get(prefix + '.Direction', '')),
                     mode=DMA_WORDS.get(props.get(prefix + '.Mode', ''), props.get(prefix + '.Mode', '')),
                     priority=props.get(prefix + '.Priority', '').replace('DMA_PRIORITY_', ''))
        entry = {k: v for k, v in entry.items() if v}
        ip = owner(req)
        if ip:
            modules[ip]['dma'].append(entry)
        dma_module['config'][req] = ' · '.join(x for x in (stream, entry.get('dir', ''), entry.get('mode', '')) if x)
    clocks = {k[4:]: v for k, v in props.items()
              if k.startswith('RCC.') and re.search(r'(Freq_Value|FREQ_VALUE|_VALUE$|SYSCLKSource|PLL[MNPQR]$)', k, re.I)}
    if clocks:
        keep = {k: v for k, v in clocks.items() if re.search(r'SYSCLK|HCLK|APB1Freq|APB2Freq|HSE_VALUE|PLLSource|SYSCLKSource|PLL[MNPQ]$', k)}
        rcc = module('rcc', 'RCC 时钟树', '时钟', '系统', config=keep or clocks, source='CubeMX')
        init = code.anchor('SystemClock_Config')
        if init:
            rcc['code'] = [init]
        modules['RCC'] = rcc

    # FreeRTOS objects as hints for lanes and handoffs
    rtos_ip = next((ip for ip in real_ips if ip.startswith('FREERTOS')), None)
    if rtos_ip:
        objects = {}
        for key, value in props.items():
            m = re.fullmatch(r'FREERTOS\.(Tasks|Queues|Timers|Mutexes|Semaphores|BinarySemaphores|CountingSemaphores|Events)\d*', key)
            if m and value:
                objects.setdefault(m[1], []).extend(v for v in value.split(';') if v)
        names = {'Tasks': '任务', 'Queues': '队列', 'Timers': '软件定时器', 'Mutexes': '互斥锁',
                 'Semaphores': '信号量', 'BinarySemaphores': '二值信号量', 'CountingSemaphores': '计数信号量',
                 'Events': '事件组'}
        for kind, items in objects.items():
            for item in items:
                fields = item.split(',')
                if kind == 'Tasks' and len(fields) >= 4:
                    modules[rtos_ip]['config'][f'任务 {fields[0]}'] = f'入口 {fields[3]}，优先级 {fields[1]}，栈 {fields[2]}'
                    hints.append(f'RTOS 任务 {fields[0]}（入口 {fields[3]}，优先级 {fields[1]}）：可作为一条执行线')
                    modules[rtos_ip]['match'].append(fields[3])
                elif fields:
                    modules[rtos_ip]['config'][f'{names.get(kind, kind)} {fields[0]}'] = '，'.join(fields[1:4])
                    hints.append(f'RTOS {names.get(kind, kind)} {fields[0]}：可作为段与段之间的交接物')
                    modules[rtos_ip]['match'].append(fields[0])

    # code: init functions, handles, wrapper objects and their aliases
    for ip, m in modules.items():
        if ip in ('RCC',):
            continue
        for name in code.find_defs(rf'MX_{re.escape(ip)}(?:_\w+)?_Init') or code.find_defs(rf'MX_{re.escape(_ip_core(ip))}(?:_\w+)?_Init'):
            anchor = code.anchor(name)
            if anchor and anchor not in m['code']:
                m['code'].insert(0, anchor)
        handles = sorted({mm[1] for _, _, mm in code.grep(rf'\b(\w+)\.Instance\s*=\s*{re.escape(ip)}\b')})
        for handle in handles:
            m['match'].append(handle)
            m.setdefault('config', {})['句柄'] = '、'.join(handles)
            wrappers, aliases = code.aliases(handle)
            m['match'].extend(wrappers + aliases)
            if aliases:
                m['config']['软件里的名字'] = '、'.join(aliases)
    gpio_init = code.anchor('MX_GPIO_Init')
    if gpio_init:
        gpio['code'].append(gpio_init)
    if gpio['pins']:
        modules['GPIO'] = gpio
    dma_init = code.anchor('MX_DMA_Init')
    if dma_module['config']:
        if dma_init:
            dma_module['code'].append(dma_init)
        modules['DMA'] = dma_module
    enabled = {k[5:]: v.split(':') for k, v in props.items() if k.startswith('NVIC.') and k.endswith('_IRQn')}
    table = {n: f'抢占 {f[1]} / 子 {f[2]}' for n, f in enabled.items() if f and f[0] == 'true' and len(f) > 2}
    if table:
        modules['NVIC'] = module('nvic', 'NVIC 中断表', '中断控制器', '系统', config=table, source='CubeMX')
    out = []
    for m in modules.values():
        m['match'] = sorted(set(x for x in m.get('match', []) if x and len(x) >= 3))
        out.append(tidy(m))
    summary = f'{mcu}：{len(real_ips)} 个外设或中间件，{len(pins)} 个引脚设置，{len(requests)} 路 DMA'
    return dict(modules=out, hints=hints, summary=summary,
                lanes=['启动', '中断'] + (['RTOS 任务'] if rtos_ip else ['主循环']))


# ---------------------------------------------------------------- browser extensions

def import_browser_extension(path, root):
    data = json.loads(read(path))
    base = Path(path).parent
    modules, hints = [], []
    bg = data.get('background') or {}
    files = [bg['service_worker']] if bg.get('service_worker') else bg.get('scripts', [])
    if bg.get('page'):
        files.append(bg['page'])
    if files:
        modules.append(module('ext-background', '后台' + ('（service worker）' if bg.get('service_worker') else ''),
                              '后台上下文', '扩展上下文', code=[rel(base / f, root) for f in files],
                              config={'类型': 'module' if bg.get('type') == 'module' else '经典'}, source='manifest'))
    for i, cs in enumerate(data.get('content_scripts', []), 1):
        modules.append(module(f'ext-content-{i}', f'内容脚本 {i}', '内容脚本', '扩展上下文',
                              code=[rel(base / f, root) for f in cs.get('js', [])],
                              config={'匹配网址': '、'.join(cs.get('matches', [])), '注入时机': cs.get('run_at', 'document_idle'),
                                      '所有框架': str(cs.get('all_frames', False))}, source='manifest'))
    action = data.get('action') or data.get('browser_action') or data.get('page_action') or {}
    for key, name, mid in ((action.get('default_popup'), '弹窗', 'ext-popup'),
                           ((data.get('options_ui') or {}).get('page') or data.get('options_page'), '选项页', 'ext-options'),
                           ((data.get('side_panel') or {}).get('default_path'), '侧边栏', 'ext-sidepanel'),
                           (data.get('devtools_page'), '开发者工具页', 'ext-devtools')):
        if key:
            modules.append(module(mid, name, '扩展页面', '扩展上下文', code=[rel(base / key, root)], source='manifest'))
    for perm in data.get('permissions', []) + data.get('optional_permissions', []):
        api = perm.split('.')[0]
        modules.append(module(f'perm-{perm}', f'{perm} 权限', '浏览器 API', '宿主 API',
                              match=[f'chrome.{api}', f'browser.{api}'], source='manifest'))
    if data.get('host_permissions'):
        modules.append(module('host-permissions', '站点权限', '站点访问', '宿主 API',
                              config={'站点': '、'.join(data['host_permissions'])}, source='manifest'))
    if data.get('commands'):
        modules.append(module('ext-commands', '快捷键命令', '命令', '宿主扩展点',
                              config={k: (v.get('suggested_key') or {}).get('default', '') or v.get('description', '')
                                      for k, v in data['commands'].items()},
                              match=['chrome.commands', 'browser.commands'], source='manifest'))
    hints.append('执行线建议：后台、内容脚本、弹窗或侧边栏、选项页；交接物是 runtime / tabs 消息和 storage')
    return dict(modules=modules, hints=hints, summary=f'浏览器扩展 {data.get("name", "")} MV{data.get("manifest_version")}',
                lanes=['后台', '内容脚本', '扩展页面'])


# ---------------------------------------------------------------- editors and app plugins

def import_vscode(path, root):
    data = json.loads(read(path))
    base = Path(path).parent
    c = data.get('contributes') or {}
    modules, hints = [], []
    entry = data.get('main') or data.get('browser')
    if entry:
        modules.append(module('vscode-extension-host', '扩展主进程', '扩展宿主', '扩展上下文',
                              code=[rel(base / entry, root)] if (base / entry).exists() else [],
                              config={'激活事件': '、'.join(data.get('activationEvents', [])) or '按贡献点自动'},
                              source='package.json'))
    for cmd in c.get('commands', []):
        modules.append(module(f'cmd-{cmd["command"]}', cmd.get('title', cmd['command']), '命令', '宿主扩展点',
                              config={'命令 ID': cmd['command'], '分类': cmd.get('category', '')},
                              match=[cmd['command']], source='package.json'))
    for container, views in (c.get('views') or {}).items():
        for view in views:
            modules.append(module(f'view-{view["id"]}', view.get('name', view['id']), '视图', '宿主扩展点',
                                  config={'所在容器': container, '类型': view.get('type', 'tree')},
                                  match=[view['id']], source='package.json'))
    for editor in c.get('customEditors', []):
        modules.append(module(f'editor-{editor["viewType"]}', editor.get('displayName', editor['viewType']), '自定义编辑器',
                              '宿主扩展点', match=[editor['viewType']], source='package.json'))
    configs = c.get('configuration') or []
    if isinstance(configs, dict):
        configs = [configs]
    props = {k: (v.get('description') or v.get('markdownDescription') or '')[:60]
             for cfg in configs for k, v in (cfg.get('properties') or {}).items()}
    if props:
        modules.append(module('vscode-settings', '扩展设置', '设置', '配置', config=props, match=list(props),
                              source='package.json'))
        hints.append('settings_source 可以设为 package.json（设置项在 contributes.configuration 里）')
    for lang in c.get('languages', []):
        modules.append(module(f'lang-{lang["id"]}', f'语言 {lang["id"]}', '语言', '宿主扩展点',
                              config={'扩展名': '、'.join(lang.get('extensions', []))}, match=[lang['id']],
                              source='package.json'))
    if c.get('keybindings'):
        modules.append(module('vscode-keybindings', '快捷键', '快捷键', '宿主扩展点',
                              config={k['command']: k.get('key', '') for k in c['keybindings']}, source='package.json'))
    hints.append('执行线建议：扩展主进程、Webview（如有）、语言服务器（如有）；交接物是命令和 webview 消息')
    return dict(modules=modules, hints=hints, summary=f'VS Code 扩展 {data.get("displayName") or data.get("name", "")}',
                lanes=['扩展主进程', 'Webview'])


def import_obsidian(path, root):
    data = json.loads(read(path))
    base = Path(path).parent
    main = next((base / f for f in ('main.ts', 'src/main.ts', 'main.js') if (base / f).exists()), None)
    m = module('obsidian-plugin', data.get('name', data.get('id', 'Obsidian 插件')), '插件主类', '扩展上下文',
               code=[rel(main, root)] if main else [], config={'最低版本': data.get('minAppVersion', '')},
               match=['this.app'], source='manifest')
    return dict(modules=[m], hints=['执行线建议：插件主类（onload / onunload）、视图、设置页；宿主扩展点来自 scan'],
                summary=f'Obsidian 插件 {data.get("name", "")}', lanes=['插件主类', '视图'])


def import_figma(path, root):
    data = json.loads(read(path))
    base = Path(path).parent
    modules = [module('figma-main', '插件主线程（沙箱）', '主线程', '扩展上下文',
                      code=[rel(base / data['main'], root)] if data.get('main') and (base / data['main']).exists() else [],
                      config={'编辑器': '、'.join(data.get('editorType', []))}, match=['figma'], source='manifest')]
    ui = data.get('ui')
    if isinstance(ui, str):
        modules.append(module('figma-ui', '插件界面（iframe）', '界面', '扩展上下文',
                              code=[rel(base / ui, root)] if (base / ui).exists() else [], source='manifest'))
    return dict(modules=modules, hints=['交接物是 figma.ui.postMessage / onmessage'],
                summary=f'Figma 插件 {data.get("name", "")}', lanes=['主线程', '界面'])


def _frontmatter(text):
    m = re.match(r'^---\s*\n(.*?)\n---', text, re.S)
    out = {}
    if m:
        for line in m[1].splitlines():
            k, _, v = line.partition(':')
            if v:
                out[k.strip()] = v.strip().strip('"\'')
    return out


def import_claude_plugin(path, root):
    """A Claude Code plugin folder (.claude-plugin/plugin.json), or any folder holding skills, commands, agents, hooks."""
    base = Path(path)
    if base.is_file():
        base = base.parent.parent if base.parent.name == '.claude-plugin' else base.parent
    modules, hints = [], []
    meta = {}
    manifest = base / '.claude-plugin' / 'plugin.json'
    if manifest.exists():
        meta = json.loads(read(manifest))
    for skill in sorted(base.glob('skills/*/SKILL.md')) + ([base / 'SKILL.md'] if (base / 'SKILL.md').exists() else []):
        fm = _frontmatter(read(skill))
        name = fm.get('name') or skill.parent.name
        scripts = [rel(p, root) for p in sorted(skill.parent.glob('scripts/*')) if p.is_file()][:6]
        modules.append(module(f'skill-{name}', name, 'Skill', 'Agent 扩展',
                              what=(fm.get('description') or '')[:120], code=[rel(skill, root)] + scripts, source='plugin'))
    for kind, folder, group in (('斜杠命令', 'commands', 'Agent 扩展'), ('子 Agent', 'agents', 'Agent 扩展')):
        for f in sorted(base.glob(f'{folder}/*.md')):
            fm = _frontmatter(read(f))
            modules.append(module(f'{folder[:-1]}-{f.stem}', ('/' if folder == 'commands' else '') + f.stem, kind, group,
                                  what=(fm.get('description') or '')[:120], code=[rel(f, root)], source='plugin'))
    for hooks_file in [base / 'hooks' / 'hooks.json', base / '.claude' / 'settings.json']:
        if not hooks_file.exists():
            continue
        hooks = (json.loads(read(hooks_file)) or {}).get('hooks', {})
        for event, entries in hooks.items():
            for i, entry in enumerate(entries, 1):
                commands = [h.get('command', '') for h in entry.get('hooks', [])]
                files = []
                for c in commands:
                    for f in re.findall(r'[\w./${}-]+\.(?:py|js|ts|sh|ps1|mjs)', c):
                        local = base / re.sub(r'^\$\{?CLAUDE_PLUGIN_ROOT\}?/', '', f)
                        if local.exists():
                            files.append(rel(local, root))
                modules.append(module(f'hook-{event}-{i}', f'{event} 钩子', '钩子', '宿主扩展点',
                                      config={'事件': event, '匹配工具': entry.get('matcher', '全部'),
                                              '命令': ' ; '.join(commands)[:160]},
                                      code=files, source='plugin'))
    for mcp_file in (base / '.mcp.json', base / 'mcp.json'):
        if mcp_file.exists():
            for name, server in (json.loads(read(mcp_file)).get('mcpServers') or {}).items():
                modules.append(module(f'mcp-{name}', f'MCP {name}', 'MCP 服务', '外部服务',
                                      config={'启动': ' '.join([server.get('command', '')] + server.get('args', []))[:160],
                                              '类型': server.get('type', 'stdio')}, match=[f'mcp__{name}'], source='plugin'))
    hints.append('Agent 扩展的“执行线”通常是：Agent 会话（Skill 和命令在这里生效）、钩子进程、MCP 服务进程')
    title = meta.get('name') or base.name
    return dict(modules=modules, hints=hints, summary=f'Claude Code 插件或技能目录 {title}：{len(modules)} 个部件',
                lanes=['Agent 会话', '钩子进程', 'MCP 服务'])


# ---------------------------------------------------------------- packages

NOTABLE = {
    'express': ('HTTP 服务', '对外接口'), 'fastify': ('HTTP 服务', '对外接口'), 'koa': ('HTTP 服务', '对外接口'),
    'hono': ('HTTP 服务', '对外接口'), 'next': ('Web 框架', '对外接口'), 'socket.io': ('WebSocket', '对外接口'),
    'ws': ('WebSocket', '对外接口'), 'mqtt': ('MQTT', '消息'), 'serialport': ('串口', '外设'),
    '@modelcontextprotocol/sdk': ('MCP', '外部服务'), 'openai': ('模型服务', '外部服务'),
    '@anthropic-ai/sdk': ('模型服务', '外部服务'), 'prisma': ('数据库', '数据'), '@prisma/client': ('数据库', '数据'),
    'mongoose': ('数据库', '数据'), 'pg': ('数据库', '数据'), 'mysql2': ('数据库', '数据'),
    'better-sqlite3': ('数据库', '数据'), 'sqlite3': ('数据库', '数据'), 'redis': ('缓存', '数据'),
    'ioredis': ('缓存', '数据'), 'electron': ('桌面框架', '扩展上下文'), 'playwright': ('浏览器自动化', '外部服务'),
    'puppeteer': ('浏览器自动化', '外部服务'), 'axios': ('HTTP 客户端', '外部服务'),
    'fastapi': ('HTTP 服务', '对外接口'), 'flask': ('HTTP 服务', '对外接口'), 'django': ('Web 框架', '对外接口'),
    'uvicorn': ('HTTP 服务', '对外接口'), 'requests': ('HTTP 客户端', '外部服务'), 'httpx': ('HTTP 客户端', '外部服务'),
    'sqlalchemy': ('数据库', '数据'), 'paho-mqtt': ('MQTT', '消息'), 'pyserial': ('串口', '外设'),
    'anthropic': ('模型服务', '外部服务'), 'mcp': ('MCP', '外部服务'), 'pywin32': ('Windows 接口', '桌面'),
    'pywinauto': ('Windows 接口', '桌面'), 'celery': ('任务队列', '消息'), 'pika': ('消息队列', '消息'),
    'kafka-python': ('消息队列', '消息'), 'rclpy': ('ROS 2', '消息'), 'pyqt5': ('桌面界面', '桌面'),
    'pyside6': ('桌面界面', '桌面'), 'opencv-python': ('视觉', '外设'), 'torch': ('模型推理', '计算'),
}


def import_package_json(path, root):
    data = json.loads(read(path))
    base = Path(path).parent
    modules, hints = [], []
    deps = {**data.get('dependencies', {}), **data.get('devDependencies', {})}
    bins = data.get('bin') or {}
    if isinstance(bins, str):
        bins = {data.get('name', 'cli'): bins}
    for name, target in bins.items():
        modules.append(module(f'bin-{name}', f'命令 {name}', '命令行入口', '对外接口',
                              code=[rel(base / target, root)] if (base / target).exists() else [], source='package.json'))
    if data.get('scripts'):
        modules.append(module('npm-scripts', 'npm 脚本', '脚本', '开发流程',
                              config={k: v[:80] for k, v in data['scripts'].items()}, source='package.json'))
    for dep in deps:
        if dep in NOTABLE:
            kind, group = NOTABLE[dep]
            modules.append(module(f'dep-{dep}', dep, kind, group, match=[dep.split('/')[-1]], source='package.json'))
    if 'electron' in deps:
        hints.append('Electron：执行线建议主进程、渲染进程、预加载脚本；交接物是 ipcMain / ipcRenderer 通道')
    return dict(modules=modules, hints=hints, summary=f'Node 包 {data.get("name", "")}', lanes=[])


def _toml(path):
    try:
        import tomllib
    except ImportError:
        return None
    try:
        return tomllib.loads(read(path))
    except Exception:
        return None


def import_pyproject(path, root):
    data = _toml(path)
    if data is None:
        return dict(modules=[], hints=['需要 Python 3.11+ 才能读 pyproject.toml'], summary='pyproject.toml', lanes=[])
    project = data.get('project', {})
    modules, hints = [], []
    for name, target in (project.get('scripts') or {}).items():
        modules.append(module(f'cli-{name}', f'命令 {name}', '命令行入口', '对外接口', config={'入口': target},
                              match=[target.split(':')[-1]], source='pyproject'))
    for group, entries in (project.get('entry-points') or {}).items():
        for name, target in entries.items():
            modules.append(module(f'ep-{group}-{name}', f'{group} · {name}', '插件入口点', '宿主扩展点',
                                  config={'入口': target, '挂到': group}, match=[target.split(':')[-1]], source='pyproject'))
    for dep in project.get('dependencies', []):
        name = re.split(r'[<>=!~\[; ]', dep, 1)[0].lower()
        if name in NOTABLE:
            kind, group = NOTABLE[name]
            modules.append(module(f'dep-{name}', name, kind, group, source='pyproject'))
    return dict(modules=modules, hints=hints, summary=f'Python 项目 {project.get("name", "")}', lanes=[])


# ---------------------------------------------------------------- devicetree and compose

def import_devicetree(path, root):
    text = re.sub(r'/\*.*?\*/|//[^\n]*', '', read(path), flags=re.S)
    modules = []
    for m in re.finditer(r'(?:^|\n)\s*(?:&(\w+)|(\w+)\s*:\s*([\w,-]+)(?:@([0-9a-fA-F]+))?)\s*\{', text):
        label = m[1] or m[2]
        start = m.end()
        depth, i = 1, start
        while i < len(text) and depth:
            depth += {'{': 1, '}': -1}.get(text[i], 0)
            i += 1
        body = text[start:i - 1]
        props = {}
        for p in re.finditer(r'^\s*([\w,#-]+)\s*=\s*([^;]+);', body, re.M):
            props[p[1]] = re.sub(r'\s+', ' ', p[2].strip())[:80]
        if not props:
            continue
        kind = props.get('compatible', '').strip('"') or (m[3] or '设备树节点')
        modules.append(module(f'dt-{label}', label, kind, '外设', config=props, match=[label],
                              code=[rel(path, root)], source='devicetree'))
    return dict(modules=modules, hints=[], summary=f'设备树 {Path(path).name}：{len(modules)} 个节点', lanes=[])


def import_compose(path, root):
    text = read(path)
    try:
        import yaml
        data = yaml.safe_load(text) or {}
        services = data.get('services') or {}
    except Exception:
        services = {}
        current = None
        in_services = False
        for line in text.splitlines():
            if re.match(r'^services:\s*$', line):
                in_services = True
                continue
            if in_services and re.match(r'^\S', line):
                in_services = False
            if not in_services:
                continue
            m = re.match(r'^  ([\w.-]+):\s*$', line)
            if m:
                current = services.setdefault(m[1], {})
                continue
            m = re.match(r'^    (image|build|command):\s*(.+)$', line)
            if m and current is not None:
                current[m[1]] = m[2].strip()
    modules = []
    for name, svc in services.items():
        svc = svc or {}
        config = {k: (', '.join(map(str, v)) if isinstance(v, list) else str(v))[:80]
                  for k, v in svc.items() if k in ('image', 'build', 'ports', 'command', 'environment')}
        deps = svc.get('depends_on') or []
        modules.append(module(f'svc-{name}', name, '服务', '进程', config=config,
                              via=[slug(f'svc-{d}') for d in (deps if isinstance(deps, list) else list(deps))],
                              source='compose'))
    return dict(modules=modules, hints=['每个服务通常是一条执行线'], summary=f'compose：{len(modules)} 个服务',
                lanes=[m['name'] for m in modules])


# ---------------------------------------------------------------- detection

def detect(path):
    """(importer, file) pairs found at or under path."""
    path = Path(path)
    found = []

    def classify(f):
        name = f.name.lower()
        if f.suffix.lower() == '.ioc':
            return import_ioc
        if name in ('.mcp.json', 'mcp.json', 'hooks.json', 'skill.md') or (name == 'plugin.json' and f.parent.name == '.claude-plugin'):
            return import_claude_plugin
        if f.suffix.lower() in ('.overlay', '.dts'):
            return import_devicetree
        if re.match(r'(docker-)?compose(\.\w+)?\.ya?ml$', name):
            return import_compose
        if name == 'pyproject.toml':
            return import_pyproject
        if name in ('manifest.json', 'package.json'):
            try:
                data = json.loads(read(f))
            except Exception:
                return None
            if name == 'manifest.json' and 'manifest_version' in data:
                return import_browser_extension
            if name == 'manifest.json' and 'minAppVersion' in data:
                return import_obsidian
            if name == 'manifest.json' and ('editorType' in data or ('api' in data and 'main' in data)):
                return import_figma
            if name == 'package.json' and 'vscode' in (data.get('engines') or {}):
                return import_vscode
            if name == 'package.json':
                return import_package_json
        return None

    if path.is_file():
        importer = classify(path)
        return [(importer, path)] if importer else []
    seen_plugin = False
    for f in sorted(path.rglob('*')):
        parts = f.relative_to(path).parts
        if len(parts) > 4 or any(p in SKIP_DIRS or p in VENDOR_DIRS or (p.startswith('.') and p not in ('.claude-plugin', '.mcp.json'))
                                 for p in parts[:-1]):
            continue
        if not f.is_file():
            continue
        importer = classify(f)
        if importer is import_claude_plugin:
            if seen_plugin:
                continue
            seen_plugin = True
            found.append((importer, path))
        elif importer:
            found.append((importer, f))
    return found


def run(path, root):
    results = []
    for importer, f in detect(path):
        try:
            result = importer(f, root)
            result['modules'] = [tidy(m) for m in result['modules']]
        except Exception as error:                       # one bad file should not stop the others
            result = dict(modules=[], hints=[f'读取失败：{type(error).__name__}: {error}'], summary=str(f), lanes=[])
        result['file'] = str(f)
        results.append(result)
    return results


def merge(data, modules):
    """Upsert imported modules by id; keep hand-written what / via / links and extra match tokens."""
    existing = {m['id']: m for m in data.setdefault('modules', [])}
    added = updated = 0
    for new in modules:
        old = existing.get(new['id'])
        if old is None:
            data['modules'].append(new)
            existing[new['id']] = new
            added += 1
            continue
        for key in ('name', 'kind', 'group', 'config', 'pins', 'irq', 'dma', 'code', 'source'):
            if key in new:
                old[key] = new[key]
        if new.get('what') and not old.get('what'):
            old['what'] = new['what']
        old['match'] = sorted(set(old.get('match', [])) | set(new.get('match', [])))
        if new.get('via'):
            old['via'] = sorted(set(old.get('via', [])) | set(new['via']))
        updated += 1
    return added, updated
