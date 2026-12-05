"""The map as the app sees it: loaded through the arch-map engine, plus selection helpers and change notes."""
import hashlib
import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'scripts'))
import archmap as engine  # noqa: E402

ACTIONS = [
    ('optimize', '优化这一段', '优化选中的部分（保持它对外的作用，改进做法）'),
    ('change', '改做法', '修改选中部分的做法'),
    ('before', '在前面加一步', '在选中部分之前插入一个新步骤'),
    ('after', '在后面加一步', '在选中部分之后插入一个新步骤'),
    ('config', '改接口配置', '修改选中接口模块的配置或用法（引脚、速率、中断、DMA、权限、参数……）'),
    ('remove', '去掉', '去掉选中的部分（先说明会影响哪些步骤，再动手）'),
    ('ask', '先问清楚', '先解释选中部分现在怎么做、为什么这样做，不改代码'),
]
GOALS = ['更准', '更快', '更省钱', '更稳', '更省资源', '更好维护']


class LoadError(Exception):
    pass


def load_map(map_path):
    """Read and compute everything the views need. Runs in a worker thread."""
    path = Path(map_path)
    try:
        raw = json.loads(path.read_text(encoding='utf-8'))
    except FileNotFoundError:
        raise LoadError(f'找不到地图文件：{path}')
    except json.JSONDecodeError as error:
        raise LoadError(f'地图文件不是合法的 JSON：第 {error.lineno} 行第 {error.colno} 列，{error.msg}')
    try:
        links = engine.module_links(path, raw)
    except Exception as error:                      # unreadable code should not stop the map from showing
        links = {}
        raw.setdefault('_warnings', []).append(f'连接接口模块时出错：{error}')
    data = MapData(path, raw, links)
    try:
        data.problems = engine.check(path, raw)
    except Exception as error:
        data.problems = [f'核对时出错：{error}']
    return data


class MapData:
    def __init__(self, path, raw, links):
        self.path = Path(path)
        self.raw = raw
        self.project = raw.get('project', '') or self.path.parent.parent.name
        self.summary = raw.get('summary', '')
        self.root = (raw.get('root') or '.').replace('\\', '/').rstrip('/')
        self.version = raw.get('version', '')
        self.rules = raw.get('rules', '')
        self.repo = raw.get('repo') or str(engine.repo_of(self.path, raw))
        self.tool = engine.tool_path()
        self.lanes = raw.get('lanes') or [{'id': '', 'label': '流程'}]
        self.systems = raw.get('systems', [])
        self.stages = raw.get('stages', [])
        self.modules = raw.get('modules', []) or []
        self.loops = raw.get('loops', [])
        self.exits = raw.get('exits', [])
        self.history = raw.get('history', [])
        self.start = raw.get('start')
        self.spine_note = raw.get('spine_note', '')
        self.mlinks = links
        self.edges = engine.graph_edges(raw, links)
        self.problems = []
        self.nodes, self.by_id, self.stage_by_id, self.stage_of = [], {}, {}, {}
        for s in self.stages:
            self.stage_by_id[s['id']] = s
            for n in s['nodes']:
                self.nodes.append(n)
                self.by_id[n['id']] = n
                self.stage_of[n['id']] = s
        self.mod_by_id = {m['id']: m for m in self.modules}
        self.users = {m['id']: [] for m in self.modules}
        for nid, mods in links.items():
            for mid, info in mods.items():
                if mid in self.users:
                    self.users[mid].append((nid, info))
        self.main_nodes = [n for n in self.nodes if self.stage_of[n['id']].get('main')]
        self.order = [n['id'] for n in self.nodes] + [m['id'] for m in self.modules]
        self.rank = {i: k for k, i in enumerate(self.order)}
        self.recent = {i for h in self.history[-5:] for i in h.get('ids', [])}
        self._trace_graph = engine.TraceGraph(self.edges)
        self.lane_slot = {l['id']: i for i, l in enumerate(self.lanes)}
        self._trace_cache = {}

    # ---------------------------------------------------------- lookup
    def lane(self, lane_id):
        for l in self.lanes:
            if l['id'] == lane_id:
                return l
        return self.lanes[0]

    def slot(self, lane_id):
        return self.lane_slot.get(lane_id, 0)

    def is_step(self, i):
        return i in self.by_id

    def is_mod(self, i):
        return i in self.mod_by_id

    def item(self, i):
        return self.by_id.get(i) or self.mod_by_id.get(i)

    def title(self, i):
        if i in self.by_id:
            return self.by_id[i]['title']
        if i in self.mod_by_id:
            return self.mod_by_id[i]['name']
        if i in self.stage_by_id:
            return self.stage_by_id[i]['name']
        return i

    def stage_for(self, ref):
        return self.stage_by_id.get(ref) or self.stage_of.get(ref)

    def line_of(self, i):
        if i in self.by_id:
            s = self.stage_of[i]
            return [n['id'] for n in (self.main_nodes if s.get('main') else s['nodes'])]
        return [m['id'] for m in self.modules]

    def sort_ids(self, ids):
        seen = []
        for i in ids:
            if i not in seen and (i in self.by_id or i in self.mod_by_id):
                seen.append(i)
        return sorted(seen, key=lambda i: self.rank.get(i, 10 ** 6))

    def full_path(self, file):
        if not self.root or self.root == '.' or os.path.isabs(file) or ':' in file[:3]:
            return file
        return f'{self.root}/{file}'

    # ---------------------------------------------------------- selection helpers
    def contiguous(self, ids):
        if not ids or not all(i in self.by_id for i in ids):
            return False
        line = self.line_of(ids[0])
        if not all(self.line_of(i) == line for i in ids):
            return False
        idx = [line.index(i) for i in ids]
        return all(b == a + 1 for a, b in zip(idx, idx[1:]))

    def label(self, ids):
        if len(ids) == 1:
            return ids[0]
        if self.contiguous(ids):
            return f'{ids[0]}–{ids[-1]}'
        return '、'.join(ids)

    def around(self, ids):
        steps = [i for i in ids if i in self.by_id]
        if not steps:
            return None, None
        first, last = self.line_of(steps[0]), self.line_of(steps[-1])
        a, b = first.index(steps[0]), last.index(steps[-1])
        prev = self.by_id[first[a - 1]] if a > 0 else None
        nxt = self.by_id[last[b + 1]] if b + 1 < len(last) else None
        return prev, nxt

    def trace(self, start, direction):
        """{id: hops} reachable from start; the same rules as the engine's `trace`."""
        key = (start, direction)
        if key not in self._trace_cache:
            self._trace_cache[key] = self._trace_graph.trace(start, direction)
        return self._trace_cache[key]

    def reach(self, ids, direction):
        out = {}
        for i in ids:
            for t, d in self.trace(i, direction).items():
                if t not in ids and (t not in out or out[t] > d):
                    out[t] = d
        return out

    def code_groups(self, ids):
        groups = {}
        for i in ids:
            for anchor in (self.item(i) or {}).get('code', []):
                file, _, name = anchor.partition(':')
                groups.setdefault(file.strip(), [])
                if name.strip() and name.strip() not in groups[file.strip()]:
                    groups[file.strip()].append(name.strip())
        return groups

    # ---------------------------------------------------------- change notes
    def brief(self, ids, action='optimize', goals=(), note='', with_howto=True):
        ids = self.sort_ids(ids)
        if not ids:
            return ''
        items = [self.item(i) for i in ids]
        line = dict((a, l) for a, _, l in ACTIONS).get(action, ACTIONS[0][2])
        prev, nxt = self.around(ids)
        where = []
        for i in ids:
            w = f'{self.stage_of[i]["id"]} {self.stage_of[i]["name"]}' if i in self.by_id else f'接口 · {self.mod_by_id[i].get("group", "")}'
            if w not in where:
                where.append(w)
        out = [f'【改动位置】{self.label(ids)}（{self.project} 架构地图 · {"、".join(where)}）']
        for i, x in zip(ids, items):
            out.append(f'  - {i} {x.get("title") or x.get("name")}' + ('' if i in self.by_id else f'（接口模块，{x.get("kind", "")}）'))
        out.append(f'【动作】{line}')
        if goals:
            out.append(f'【目标】{"、".join(goals)}')
        out.append(f'【要改的】{note.strip() or "（见下面我的说明）"}')
        out.append('【现在怎么做】')
        for i, x in zip(ids, items):
            if x.get('what'):
                out.append(f'  - {i}：{x["what"]}')
            if i in self.mod_by_id:
                cfg = '；'.join(f'{k}={v}' for k, v in list((x.get('config') or {}).items())[:12])
                if cfg:
                    out.append(f'  - {i} 配置：{cfg}')
                if x.get('pins'):
                    out.append(f'  - {i} 引脚：' + '、'.join(f'{p.get("pin")} {p.get("signal", "")}' for p in x['pins']))
                if x.get('irq'):
                    out.append(f'  - {i} 中断：' + '、'.join(f'{q["name"]} 优先级 {q.get("priority", "")}' for q in x['irq']))
                if x.get('dma'):
                    out.append(f'  - {i} DMA：' + '；'.join(' '.join(str(v) for v in d.values()) for d in x['dma']))
                if self.users.get(i):
                    out.append(f'  - 用到 {i} 的步骤：' + '、'.join(f'{u}（{info["how"]}）' for u, info in self.users[i]))
        mods = {}
        for i in ids:
            for mid, info in self.mlinks.get(i, {}).items():
                mods.setdefault(mid, set()).add(info['how'])
        if mods:
            out.append('【涉及接口】' + '、'.join(f'{self.title(m)}（{m}，{"/".join(sorted(h))}）' for m, h in mods.items()))
        out.append('【代码】')
        for file, names in self.code_groups(ids).items():
            out.append(f'  - {self.full_path(file)}' + (f'  {"、".join(names)}' if names else ''))
        if prev or nxt:
            out.append(f'【前后】{prev["id"] + " " + prev["title"] if prev else "无"} → [选中部分] → {nxt["id"] + " " + nxt["title"] if nxt else "无"}')
        states = [x.get('state') for x in items if x.get('state')]
        timing = [f'{i} {x["timing"]}' for i, x in zip(ids, items) if x.get('timing')]
        settings = sorted({s for x in items for s in x.get('settings', [])})
        if states:
            out.append('【状态】' + '；'.join(dict.fromkeys(states)))
        if timing:
            out.append('【时序】' + '；'.join(timing))
        if settings:
            out.append('【相关设置】' + '、'.join(settings))
        down = sorted(self.reach(ids, 'down'), key=lambda i: self.rank.get(i, 10 ** 6))
        if down:
            out.append('【会波及】' + '、'.join(down[:24]) + (f' 等 {len(down)} 处' if len(down) > 24 else ''))
        if with_howto:
            out.append(self.howto(ids))
        return '\n'.join(out)

    def howto(self, ids):
        tool = f'python "{self.tool}"'
        if (Path(self.repo) / 'docs' / 'arch-map.json').resolve() != self.path.resolve():
            tool += f' --map "{self.path}"'          # the map lives outside the code's repository
        label = self.label(ids).replace('、', ' ') if ids else '<编号>'
        rules = f'{self.rules}。' if self.rules else ''
        return (f'【做法】在 {self.repo} 里先运行 {tool} where {label} 看这一段，{tool} impact 看波及范围，再读代码。{rules}'
                f'改完运行 {tool} touched，回复里列出动到的步骤和模块编号；流程变了就更新 docs/arch-map.json 并 build，再用 record 记下这次改动。')

    def basket_text(self, basket):
        parts = [f'【改动清单】{self.project} 架构地图，共 {len(basket)} 条。按顺序做；每条做完说明改了什么、动到哪些编号。']
        all_ids = []
        for k, b in enumerate(basket, 1):
            ids = [i for i in b['ids'] if self.item(i)]
            all_ids += ids
            parts += ['', f'—— 第 {k} 条 ——', self.brief(ids, b.get('action', 'optimize'), b.get('goals', []), b.get('note', ''), with_howto=False)]
        parts += ['', self.howto(self.sort_ids(all_ids))]
        return '\n'.join(parts)


# ---------------------------------------------------------------- per-map viewer state (basket, layout, draft)

def state_file(map_path):
    base = engine.app_data_dir() / 'state'
    base.mkdir(parents=True, exist_ok=True)
    key = hashlib.sha1(str(Path(map_path).resolve()).lower().encode()).hexdigest()[:16]
    return base / f'{key}.json'


def load_state(map_path):
    try:
        return json.loads(state_file(map_path).read_text(encoding='utf-8'))
    except Exception:
        return {}


def save_state(map_path, state):
    try:
        state_file(map_path).write_text(json.dumps(state, ensure_ascii=False), encoding='utf-8')
    except Exception:
        pass


def recent_maps():
    path = engine.app_data_dir() / 'recent.json'
    try:
        return [p for p in json.loads(path.read_text(encoding='utf-8')) if Path(p).exists()]
    except Exception:
        return []


def remember_map(map_path):
    path = engine.app_data_dir() / 'recent.json'
    path.parent.mkdir(parents=True, exist_ok=True)
    items = [str(Path(map_path).resolve())] + [p for p in recent_maps() if Path(p).resolve() != Path(map_path).resolve()]
    try:
        path.write_text(json.dumps(items[:12], ensure_ascii=False), encoding='utf-8')
    except Exception:
        pass
