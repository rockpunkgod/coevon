"""arch-map: translate any program into a numbered architecture map, checked against the code.

The map's only source is docs/arch-map.json in the project. From it this script
writes docs/arch-map.html (the page the person explores, traces and picks
changes on) and docs/arch-map.md (what agents read). Every step and interface
module names real files and functions; `check` fails when one no longer exists.

    python archmap.py init [--project NAME] [--root DIR]   new empty map
    python archmap.py scan [--root DIR] [--all]             entry points, contexts, handoffs, extension points, interfaces
    python archmap.py import PATH [--merge]                 modules from CubeMX .ioc, extension/plugin manifests, packages
    python archmap.py add-module --id ID --name NAME [--code FILE:SYMBOL] [--step C1]
    python archmap.py check [--repo DIR]                    map vs code
    python archmap.py build                                 check, link modules, write html + md
    python archmap.py open [--select C10]                   open the map in the 架构地图 desktop app (WinUI 3; PyQt6 fallback)
    python archmap.py install-app                           says how to install v3.1 (changes nothing)
    python archmap.py shortcut                              put 架构地图 in the Start menu
    python archmap.py export [--out FILE]                   the resolved map as JSON (what the desktop app draws)
    python archmap.py where C10 B5-B7 usart3 "作业帮"        print steps or modules for an agent
    python archmap.py impact C10 [--up | --both]            what a change here reaches (or what feeds it)
    python archmap.py touched [--since REV] [--ids-only]    which steps and modules a change touched
    python archmap.py record --ids C10,C17 --note "..."     log a change on the map, rebuild

--map PATH picks the map; otherwise the nearest docs/arch-map.json upward from
the current folder. Standard library only.
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from collections import deque
from contextlib import contextmanager
from datetime import datetime
from pathlib import Path, PureWindowsPath

sys.path.insert(0, str(Path(__file__).resolve().parent))

HERE = Path(__file__).resolve().parent
TEMPLATE = HERE.parent / 'assets' / 'viewer.html'
MAP_REL = Path('docs') / 'arch-map.json'
STAGE_ID = re.compile(r'^[A-Z]{1,2}$')
MODULE_ID = re.compile(r'^[a-z0-9][a-z0-9-]*$')
HISTORY_KEEP = 60
REPO_OVERRIDE = None          # --repo: check the same map against another worktree
INBOUND = {'读', '收', '中断'}
# The model an agent runs when a role names none; the same as the Rust edition's archmap_core::team::default_model.
DEFAULT_MODELS = {'codex': 'gpt-6.2-astra', 'claude': 'claude-opus-5-5', 'gemini': 'gemini-4-neon'}


# ---------------------------------------------------------------- files

def find_map(given):
    if given:
        path = Path(given).resolve()
        if path.is_dir():
            path = path / MAP_REL
        return path
    here = Path.cwd().resolve()
    for folder in (here, *here.parents):
        if (folder / MAP_REL).is_file():
            return folder / MAP_REL
    sys.exit(f'找不到 {MAP_REL.as_posix()}：在项目目录里运行，或用 --map 指定，或先运行 init')


def load(map_path):
    try:
        return json.loads(map_path.read_text(encoding='utf-8'))
    except FileNotFoundError:
        sys.exit(f'没有地图文件：{map_path}')
    except json.JSONDecodeError as error:
        sys.exit(f'{map_path} 不是合法的 JSON：第 {error.lineno} 行第 {error.colno} 列，{error.msg}')


if __name__ == '__main__':
    from native_queries import run as run_native_query
    if run_native_query(sys.argv[1:], HERE.parent, find_map, load):
        raise SystemExit(0)


import anchors as bindings
import map_edit
import map_activity
import map_mcp
import map_runtime
from facts.cbm import CBM
from facts.context import FactError, RepoContext, safe_path
from facts.commands import register as register_facts
from archcode import BodyLookup, CODE_SUFFIXES, body_of, has_name, read, spans, word_in  # noqa: E402


def save(map_path, data):
    bindings.atomic_save(map_path,data)


@contextmanager
def module_write_lock(map_path):
    # Lock a stable file outside the project: atomic replacement changes the map's inode.
    folder = app_data_dir() / 'locks'
    folder.mkdir(parents=True, exist_ok=True)
    key = hashlib.sha256(os.fsencode(os.path.normcase(str(map_path)))).hexdigest()
    with (folder / key).open('a+b') as lock:
        if os.name == 'nt':
            import msvcrt
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK, 1)
        else:
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX)
        yield  # Closing the descriptor also releases the lock if the process exits.


def repo_of(map_path, data):
    if REPO_OVERRIDE:
        return REPO_OVERRIDE
    return (map_path.parent.parent if map_path.parent.name == 'docs' else map_path.parent).resolve()


def code_root(map_path, data):
    root = Path(data.get('root') or '.')
    if REPO_OVERRIDE and root.is_absolute():
        original = data.get('repo')
        if not original or not root.resolve().is_relative_to(Path(original).resolve()):
            raise FactError('WORKSPACE_MISMATCH','Cannot rebind absolute legacy root')
        root = root.resolve().relative_to(Path(original).resolve())
    return project_dir(map_path, data) / root


def fact_scope(map_path, data):
    repo = project_dir(map_path, data)
    scope = code_root(map_path, data).resolve()
    if not scope.is_relative_to(repo):
        raise FactError("WORKSPACE_MISMATCH", "Use --repo to bind the source checkout")
    return repo, scope.relative_to(repo).as_posix()


def anchor_rows(map_path, data):
    if not any("anchors" in o for o in bindings.owners(data)):
        return [bindings.legacy_row(o["id"], c) for o in bindings.owners(data) for c in o.get("code", [])]
    try:
        return bindings.diagnostics(data, *fact_scope(map_path, data))
    except (OSError, FactError, ValueError) as e:
        return [
            dict(
                owner_id=o["id"],
                anchor_id=None,
                status="unverified",
                reason=str(e),
                flags=[],
                snapshot=None,
                evidence="adapter",
                candidate=None,
            )
            for o in bindings.owners(data)
            if "anchors" in o
        ]


def cmd_anchors(args):
    path = find_map(args.map)
    original = path.read_bytes()
    data = json.loads(original)
    if args.action == "status":
        print(json.dumps(anchor_rows(path, data), ensure_ascii=False))
        return
    if not args.owner:
        sys.exit("Specify --owner")
    provider = CBM()
    try:
        result = provider.refresh(RepoContext.open(*fact_scope(path, data)))
        if not provider.snapshot:
            sys.exit(result["error"]["message"])
        choices = json.loads(args.choices) if args.choices else {}
        bindings.confirm(data, args.owner, provider, args.action, choices)
        if path.read_bytes() != original:
            sys.exit("SOURCE_CHANGED: map changed during confirmation")
        save(path, data)
    except (OSError, FactError, ValueError) as e:
        sys.exit(str(e))
    finally:
        provider.close()


def split_anchor(anchor):
    file, _, name = anchor.partition(':')
    return file.strip(), name.strip()


def tool_path():
    return str(HERE / 'archmap.py')


def app_data_dir():
    installed_config = native_install_dir() / 'engine.json'
    try:
        data_dir = json.loads(installed_config.read_text(encoding='utf-8')).get('data_dir')
        if isinstance(data_dir, str) and Path(data_dir).is_absolute():
            return Path(data_dir).resolve()
    except (OSError, ValueError, AttributeError):
        pass
    return (Path(os.environ.get('LOCALAPPDATA', Path.home())) / 'arch-map').resolve()


def native_install_dir():
    return (Path(os.environ.get('LOCALAPPDATA', Path.home())) / 'Programs' / 'ArchMap').resolve()


def all_nodes(data):
    for stage in data.get('stages', []):
        for node in stage.get('nodes', []):
            yield stage, node


def modules_of(data):
    return data.get('modules', []) or []


# ---------------------------------------------------------------- check

def _check_anchor(owner, anchor, root, source, problems):
    file, name = split_anchor(anchor)
    path = (root / file).resolve()
    if not path.is_relative_to(root.resolve()):
        problems.append(f'{owner}：越出源码范围 {file}')
        return
    if not path.is_file():
        problems.append(f'{owner}：找不到文件 {file}')
        return
    parts = [p for p in re.split(r'\.|::', name) if p]
    if not parts:
        return
    text = source(path)
    # The last part must be defined here; a qualifier (class, Go receiver, C++ Class::) only has to be named.
    missing = [p for p in parts[:-1] if not word_in(text, p)]
    if not has_name(path, text, parts[-1]):
        missing.append(parts[-1])
    if missing:
        problems.append(f'{owner}：{file} 里找不到 {"、".join(missing)}（{anchor}）')


# ---------------------------------------------------------------- the team: who changes which code

# The split is general: one definition for every project, in assets/team.json (the user set it on 2026-11-26,
# "以后都这样分工"). A project only adds what is its own: a handoff brief found in its docs, and, where its folders do
# not follow the usual layout, a "team" section in the map that changes a role's paths.
TEAM_FILE = HERE.parent / 'assets' / 'team.json'
AGENTS = {'codex': 'Codex', 'claude': 'Claude Code', 'gemini': 'Gemini'}
_BUILTIN_TEAM = {
    'name': '通用分工', 'set': '用户 2026-11-26 定下，所有项目都这样分工',
    'roles': [{'id': 'backend', 'label': '后端', 'agent': 'codex', 'owns': ['**'], 'except': ['**/ui/**', '**/*.html', '**/*.css'],
               'duty': '后端和实现，交付单交给总设计验收。'},
              {'id': 'design', 'label': '总设计、前端', 'agent': 'claude', 'owns': ['**/ui/**', '**/*.html', '**/*.css', 'docs/arch-map.json'],
               'except': [], 'accepts': 'backend', 'duty': '结构、前端，验收后端的交付。'}],
    'user': '产品取舍；要花钱的测试；影响真实用户的开关。', 'briefs': ['docs/*handoff*.md'],
}


def general_team():
    try:
        return json.loads(TEAM_FILE.read_text(encoding='utf-8'))
    except (OSError, ValueError):
        return _BUILTIN_TEAM


def _glob(pattern):
    out, i = '', 0
    while i < len(pattern):
        if pattern.startswith('**/', i):
            out, i = out + '(?:.*/)?', i + 3
        elif pattern.startswith('**', i):
            out, i = out + '.*', i + 2
        elif pattern[i] == '*':
            out, i = out + '[^/]*', i + 1
        elif pattern[i] == '?':
            out, i = out + '[^/]', i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.compile(out + r'\Z', re.I)


def team_of(data, project=None):
    """The split in force: the general one, with the map's "team" changes and the project's handoff brief."""
    general = general_team()
    own = data.get('team') or {}
    changes = {r.get('id'): r for r in own.get('roles', [])}
    roles = []
    for r in general['roles']:
        merged = dict(r, **changes.get(r['id'], {}))
        merged.setdefault('except', [])
        merged['agent_name'] = AGENTS.get(merged.get('agent', ''), merged.get('agent', ''))
        roles.append(merged)
    for rid, r in changes.items():
        if rid not in {x['id'] for x in roles}:
            roles.append(dict(r, agent_name=AGENTS.get(r.get('agent', ''), r.get('agent', '')), **{'except': r.get('except', [])}))
    # the handoff brief: a document the designer wrote for the implementer, found in the project's docs
    if project is not None:
        for role in roles:
            if role.get('brief') or not any(x.get('accepts') == role['id'] for x in roles):
                continue
            for pattern in general.get('briefs', []):
                found = sorted(p for p in Path(project).glob(pattern) if p.is_file())
                if found:
                    role['brief'] = found[0].relative_to(project).as_posix()
                    break
    labels = [next((x['label'] for x in roles if x['id'] == rid), rid) for rid in changes]
    changed = f'，这个项目改了{"、".join(labels)}的范围' if changes else ''
    return dict(source=f'{general.get("name", "通用分工")}（{general.get("set", "")}）{changed}', note=own.get('note', ''),
                user=own.get('user') or general.get('user', ''), roles=roles)


def owner_of(team, path):
    """The role whose paths cover a repo-relative file; the most specific matching pattern wins."""
    path = path.replace('\\', '/')
    while path.startswith('./'):
        path = path[2:]
    best, score = None, -1
    for role in team['roles']:
        if any(_glob(p).match(path) for p in role.get('except', [])):
            continue
        for p in role.get('owns', []):
            if _glob(p).match(path) and len(p.replace('*', '')) > score:
                best, score = role, len(p.replace('*', ''))
    return best or team['roles'][0]


def project_dir(map_path, data):
    """The project the map describes: its "repo" when the map is kept elsewhere, else the folder holding docs/."""
    given = data.get('repo')
    if given and not REPO_OVERRIDE:
        return Path(given).resolve()
    return repo_of(map_path, data)


def owners(map_path, data, team=None):
    """{step or module id: [role ids, most files first]} from the item's code locations (paths relative to the project)."""
    project = project_dir(map_path, data)
    team = team or team_of(data, project)
    root = code_root(map_path,data).resolve()
    items = [(n['id'], n.get('code', [])) for _, n in all_nodes(data)] + [(m['id'], m.get('code', [])) for m in modules_of(data)]
    out = {}
    for iid, code in items:
        counts = {}
        for anchor in code:
            file, _ = split_anchor(anchor)
            full = (root / file).resolve()
            try:
                rel = full.relative_to(project).as_posix()
            except ValueError:
                rel = full.as_posix()
            role = owner_of(team, rel)['id']
            counts[role] = counts.get(role, 0) + 1
        out[iid] = sorted(counts, key=lambda r: -counts[r]) or [team['roles'][0]['id']]
    return out


def check(map_path, data, resolved_anchors=None):
    problems = map_edit.problems(data, {n['id']: n for _, n in all_nodes(data)})
    root = code_root(map_path, data)
    for role in (data.get('team') or {}).get('roles', []):
        if role.get('agent') and role['agent'] not in AGENTS:
            problems.append(f'分工 {role.get("id")}：agent 只能是 {"、".join(AGENTS)}')
        if role.get('brief') and not (project_dir(map_path, data) / role['brief']).is_file():
            problems.append(f'分工 {role.get("id")}：交接文档 {role["brief"]} 不存在')
    if not data.get('project'):
        problems.append('缺少 project（项目名）')
    if not root.is_dir():
        problems.append(f'代码根目录不存在：{root}')
        return problems
    lanes = {l['id'] for l in data.get('lanes', [])}
    systems = {s['id'] for s in data.get('systems', [])}
    retired = set(data.get('retired', {}))
    stage_ids, node_ids, module_ids = set(), set(), set()
    for m in modules_of(data):
        mid = m.get('id', '')
        if not MODULE_ID.match(mid):
            problems.append(f'模块编号 {mid!r} 只能用小写字母、数字和连字符')
        if mid in module_ids:
            problems.append(f'模块编号 {mid} 重复')
        module_ids.add(mid)
        if not m.get('name'):
            problems.append(f'模块 {mid} 缺少 name')
    for stage in data.get('stages', []):
        sid = stage.get('id', '')
        if not STAGE_ID.match(sid):
            problems.append(f'段编号 {sid!r} 要用一到两个大写字母')
        if sid in stage_ids:
            problems.append(f'段编号 {sid} 重复')
        stage_ids.add(sid)
        if not stage.get('name'):
            problems.append(f'段 {sid} 缺少 name')
        if lanes and stage.get('lane') not in lanes:
            problems.append(f'段 {sid} 的 lane {stage.get("lane")!r} 不在 lanes 里')
        if stage.get('system') and stage['system'] not in systems:
            problems.append(f'段 {sid} 的 system {stage["system"]!r} 不在 systems 里')
        for node in stage.get('nodes', []):
            nid = node.get('id', '')
            if not re.fullmatch(rf'{re.escape(sid)}\d+[a-z]?', nid):
                problems.append(f'步骤编号 {nid!r} 要以所在段的字母 {sid} 开头、后面跟数字')
            if nid in node_ids:
                problems.append(f'步骤编号 {nid} 重复')
            if nid in retired:
                problems.append(f'步骤编号 {nid} 已经退役（retired），不能再用')
            node_ids.add(nid)
            for field in ('title', 'what'):
                if not node.get(field):
                    problems.append(f'{nid} 缺少 {field}')
            if not node.get('code'):
                problems.append(f'{nid} 没有写代码位置 code')
            for ref in node.get('modules', []):
                if ref.split(':')[0] not in module_ids:
                    problems.append(f'{nid} 引用的模块 {ref.split(":")[0]} 不在 modules 里')
    known = stage_ids | node_ids | module_ids
    for kind in ('loops', 'exits', 'links'):
        for item in data.get(kind, []):
            for end in ('from', 'to'):
                if end in item and item[end] not in known:
                    problems.append(f'{kind} 里的 {end} {item[end]!r} 不是段、步骤或模块编号')
    for m in modules_of(data):
        for target in m.get('via', []):
            if target not in module_ids:
                problems.append(f'模块 {m.get("id")} 的 via {target!r} 不是模块编号')
    for entry in data.get('history', []):
        if not isinstance(entry, dict) or not isinstance(entry.get('ids', []), list):
            problems.append('历史条目需要对象和编号列表')
            continue
        for nid in entry.get('ids', []):
            if nid not in node_ids and nid not in retired and nid not in module_ids:
                problems.append(f'改动记录 {entry.get("at", "")} 里的 {nid} 不在地图上')

    sources = {}

    def source(path):
        if path not in sources:
            sources[path] = read(path)
        return sources[path]

    for _, node in all_nodes(data):
        for anchor in ([] if 'anchors' in node else node.get('code', [])):
            _check_anchor(node['id'], anchor, root, source, problems)
    for m in modules_of(data):
        for anchor in ([] if 'anchors' in m else m.get('code', [])):
            _check_anchor(f'模块 {m.get("id")}', anchor, root, source, problems)
    rows = resolved_anchors if resolved_anchors is not None else anchor_rows(map_path,data)
    for row in rows:
        if row['status']!='verified' and 'legacy' not in row['flags']:
            problems.append(f"{row['owner_id']} · {row['status']} · {row['reason']}")
    settings_files = data.get('settings_source') or []
    if isinstance(settings_files, str):
        settings_files = [settings_files]
    settings_text = ''
    for file in settings_files:
        path = root / file
        if path.is_file():
            settings_text += source(path)
        else:
            problems.append(f'settings_source 里的文件不存在：{file}')
    if settings_files:
        for _, node in all_nodes(data):
            for name in node.get('settings', []):
                if not word_in(settings_text, name):
                    problems.append(f'{node["id"]}：设置 {name} 在 {"、".join(settings_files)} 里找不到')
    return problems


# ---------------------------------------------------------------- modules ↔ steps

INIT_FUNCTION = re.compile(r'^MX_\w+|(?:^|_)(?:init|setup|configure|config|begin)(?:_|$)|^(?:init|setup|configure|begin)[A-Z_]|Init$|Setup$|Config$', re.I)


def how_of(line):
    l = line.lower()
    if re.search(r'\.init\.\w+\s*=|\.instance\s*=', l):
        return '配置'
    if re.search(r'irqhandler|callback|_isr\b|onmessage|addlistener|\.on\(|\bsubscribe|onreceive|rxcplt|\b\w*_rx\b|getrx|rxfifo', l):
        return '收'
    # building an object from a handle or alias, filing it under a name, or reconfiguring it configures it
    decl = re.match(r'\s*(?:static\s+|const\s+|auto\s+|inline\s+)*([\w:]+(?:<[^>]*>)?)\s+(\w+)\s*[({]', line)
    if (decl and decl.group(1) not in ('return', 'else', 'case', 'delete', 'throw', 'new', 'co_return', 'yield', 'await', 'goto')) \
            or re.search(r'\bentry\s*<|hardwarecontainer|\.instance\s*=|setconfig|set_config|configure|(?:\.|->)init\s*\(', l):
        return '配置'
    # looking a device or service up by name only gets hold of it
    if re.search(r'findorexit|\bfind\w*\s*<|device_get_binding|device_dt_get|getdevice|get_device|getservice|get_service|\.lookup\(', l):
        return '配置'
    if re.search(r'\b\w*_init\b|\binit\w*\(|\bconfig\w*\(|\bsetup\w*\(|\bbegin\(|\bopen\(|\bconnect\(|\bregister\w*\(|\bcreate\w*\(|\binstall', l):
        return '配置'
    if re.search(r'\breceive|\bread\w*\(|\brecv|\.get\(|\bget_\w+\(|\bload\w*\(|\bfetch|\bquery|\bselect\b|\btake\(|\bwait\w*\(|getvalue', l):
        return '读'
    if re.search(r'\btransmit|\bwrite|\bsend|\bpost\(|\bput\(|\.set\w*\(|\bset_\w*\(|\bpublish|\bemit|\bsave|\binsert|\bupdate\b|\bgive|'
                 r'\bnotify|\bstart\w*\(|addtx|\b\w*_tx\b|\boutput', l):
        return '写'
    return '用'


def _statement(body, i, c_like=True):
    """The statement a line belongs to, from its first line through this one (constructor arguments over several lines).

    A statement starts after a line that ends one: outside any bracket, a line ending in ; { or } (C-like), or any line (Python).
    """
    head, depth = max(0, i - 8), 0
    for k in range(head, i):
        line = re.sub(r'"(?:[^"\\]|\\.)*"', '""', body[k]).split('//' if c_like else '#')[0].strip()
        depth = max(0, depth + line.count('(') + line.count('[') - line.count(')') - line.count(']'))
        if depth == 0 and (not line or not c_like or line.endswith((';', '{', '}', ':')) or line.startswith('#')):
            head = k + 1
    return ' '.join(l.strip() for l in body[head:i + 1])


QUOTED = re.compile(r'"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'')
IMPORT_LINE = re.compile(r'^\s*(?:from\s+[\w.]+\s+import\b|import\s+[\w.{*]|#\s*include\b|using\s+[\w.]+\s*;|use\s+[\w:]+)|\brequire\s*\(\s*[\'"]')


def _code_mask(body, python):
    """False for lines that are prose: docstrings and other triple-quoted text, /* block comments */, imports."""
    mask, inside = [], None
    for line in body:
        s = line.strip()
        if inside:
            mask.append(False)
            if inside in s:
                inside = None
            continue
        opener = None
        if python:
            for q in ('"""', "'''"):
                if q in s and s.count(q) % 2 == 1:
                    opener = q
                    break
            prose = s.startswith(('"""', "'''", 'r"""', "r'''", 'f"""'))
        else:
            if '/*' in s and '*/' not in s[s.index('/*'):]:
                opener = '*/'
            prose = s.startswith(('/*', '* ', '*/')) or s == '*'
        mask.append(not (prose or opener and s.startswith(('"""', "'''", '/*')) or IMPORT_LINE.search(line)))
        if opener:
            inside = opener
    return mask


def _only_in_message(line, toks):
    """True when the module is named only inside human text (a log or error message), not in code or an address."""
    def keep(m):
        inner = m.group(0)[1:-1]
        return '""' if re.search(r'\s|[^\x00-\x7f]', inner) else m.group(0)
    return not any(word_in(QUOTED.sub(keep, line), t) for t in toks)


def module_links(map_path, data, resolved_anchors=None):
    """{step id: {module id: {how, auto, at}}}: explicit `modules` on steps, plus every match token found in a step's functions."""
    root = code_root(map_path, data)
    rows = resolved_anchors if resolved_anchors is not None else anchor_rows(map_path,data)
    locations = {}
    for r in rows:
        if r.get('source') and r['source'].get('range'):
            locations.setdefault(r['owner_id'],[]).append((r['candidate'], r['source']))
    tokens = {m['id']: [t for t in m.get('match', []) if len(t) >= 3] for m in modules_of(data)}
    lines_by_path, bodies_by_path, result = {}, {}, {}

    def source_lines(path):
        if path not in lines_by_path:
            lines_by_path[path] = read(path).splitlines()
        return lines_by_path[path]

    for _, node in all_nodes(data):
        links = {}
        for ref in node.get('modules', []):
            mid, _, how = ref.partition(':')
            links[mid] = dict(how=how or '用', auto=False,evidence='manual',certainty='resolved')
        bodies = []
        for anchor, src in locations.get(node['id'],[]):
            path = project_dir(map_path,data) / src['file']
            start,end = src['range']['start_line'],src['range']['end_line']
            lines = source_lines(path)
            name = anchor['symbol'].rsplit('.',1)[-1]
            bodies.append((path.relative_to(root).as_posix(), start, lines[start-1:end], bool(INIT_FUNCTION.search(name))))
        for anchor in ([] if 'anchors' in node else node.get('code', [])):
            file, name = split_anchor(anchor)
            path = (root / file).resolve()
            if not path.is_relative_to(root.resolve()) or not name or not path.is_file() or path.suffix.lower() not in CODE_SUFFIXES:
                continue
            lines = source_lines(path)
            parts = [p for p in re.split(r'\.|::', name) if p]
            symbol = parts[-1]
            if path not in bodies_by_path:
                bodies_by_path[path] = BodyLookup(lines, path.suffix.lower())
            body, start = bodies_by_path[path].body_of(symbol, parts[-2] if len(parts) > 1 else '')
            bodies.append((file, start, body, bool(INIT_FUNCTION.search(symbol))))
        for mid, toks in tokens.items():
            if mid in links or not toks:
                continue
            hits = []
            for file, start, body, is_init in bodies:
                code = _code_mask(body, file.lower().endswith(('.py', '.pyw')))
                for i, line in enumerate(body):
                    stripped = line.strip()
                    if not stripped or not code[i] or stripped.startswith(('//', '#', '/*', '* ')):
                        continue
                    if any(word_in(line, t) for t in toks) and not _only_in_message(line, toks):
                        statement = _statement(body, i, not file.lower().endswith(('.py', '.pyw')))
                        # inside an init / setup function everything about the module is configuration
                        hits.append((file, start + i, statement, '配置' if is_init else how_of(statement)))
                        if len(hits) >= 12:
                            break
            if hits:
                # the strongest relationship wins: receiving or reading beats writing, which beats configuring, which beats a plain use
                rank = {'收': 0, '读': 1, '写': 2, '配置': 3, '用': 4}
                best = min(hits, key=lambda h: rank[h[3]])
                links[mid] = dict(how=best[3], auto=True, evidence='adapter',certainty='inferred',legacy='anchors' not in node, at=f'{best[0]}:{best[1]}')
        if links:
            result[node['id']] = links
    return result


# ---------------------------------------------------------------- graph and tracing

def graph_edges(data, links):
    """Every relation on the map as an edge: seq, handoff, loop, link, uses, via."""
    stages = {s['id']: s for s in data.get('stages', [])}
    edges = []

    def first(ref):
        return stages[ref]['nodes'][0]['id'] if ref in stages and stages[ref]['nodes'] else ref

    def last(ref):
        return stages[ref]['nodes'][-1]['id'] if ref in stages and stages[ref]['nodes'] else ref

    def provenance(info, auto=False):
        fields = dict(evidence=info.get('evidence', 'adapter' if auto else 'manual'),
                      certainty=info.get('certainty', 'inferred' if auto else 'resolved'),
                      legacy=info.get('legacy', auto and 'evidence' not in info))
        for key in ('source', 'ref', 'evidence_details', 'at'):
            if key in info:
                # "source" on the resolved edge is already the start node used by trace and the UI.
                fields['evidence_source' if key == 'source' else key] = info[key]
        return fields

    for stage in data.get('stages', []):
        if stage.get('parallel'):
            continue                                  # steps that run side by side: no order inside the stage
        ids = [n['id'] for n in stage['nodes']]
        edges += [dict(source=a, target=b, kind='seq') for a, b in zip(ids, ids[1:])]
    main = [s for s in data.get('stages', []) if s.get('main') and s['nodes']]
    for a, b in zip(main, main[1:]):
        outs = [n['id'] for n in a['nodes']] if a.get('parallel') else [a['nodes'][-1]['id']]
        ins = [n['id'] for n in b['nodes']] if b.get('parallel') else [b['nodes'][0]['id']]
        for s in outs:
            for t in ins:
                edges.append(dict(source=s, target=t, kind='handoff', label=a.get('handoff', '')))
    for kind in ('loops', 'links'):
        for item in data.get(kind, []):
            edges.append(dict(source=last(item['from']), target=first(item['to']), kind=kind[:-1],
                              label=item.get('label', ''), **provenance(item)))
    for nid, mods in links.items():
        for mid, info in mods.items():
            inbound = info['how'] in INBOUND
            auto = info.get('auto', False)
            props = dict(label=info['how'], auto=auto, **provenance(info, auto))
            edges.append(dict(source=mid if inbound else nid, target=nid if inbound else mid, kind='uses',
                              **props))
            if info['how'] == '用':
                # a call: what comes back flows into the step too, so a change to the module reaches it
                edges.append(dict(source=mid, target=nid, kind='uses', trace_only=True, **props))
    for m in modules_of(data):
        for target in m.get('via', []):
            edges.append(dict(source=m['id'], target=target, kind='via', label='经由'))
    for edge in edges:
        if 'evidence' not in edge:
            edge.update(provenance({}))
    return edges


class TraceGraph:
    """Ordered adjacency shared by all traces of one resolved map."""

    def __init__(self, edges):
        self.forward, self.backward = {}, {}
        self.via_forward, self.via_backward = {}, {}
        for edge in edges:
            if edge['kind'] == 'loop':
                continue
            kind = 'call_back' if edge.get('trace_only') else edge['kind']
            source, target = edge['source'], edge['target']
            outgoing, incoming = (target, kind), (source, kind)
            self.forward.setdefault(source, []).append(outgoing)
            self.backward.setdefault(target, []).append(incoming)
            if kind == 'via':
                self.via_forward.setdefault(source, []).append(outgoing)
                self.via_backward.setdefault(target, []).append(incoming)

    def trace(self, start, direction='down'):
        """Reachable IDs and hop counts. Cross via both ways, never twice in a row.

        A plain call returns only from the start or immediately after a via.
        """
        if direction == 'down':
            first, second = self.forward, self.via_backward
        elif direction == 'up':
            first, second = self.backward, self.via_forward
        elif direction == 'both':
            first, second = self.forward, self.backward
        else:
            first, second = self.via_forward, self.via_backward
        seen = {start: 0}
        queue = deque([(start, None, 0)])
        while queue:
            node, came, depth = queue.popleft()
            for neighbors in (first.get(node, ()), second.get(node, ())):
                for target, kind in neighbors:
                    if kind == 'via' and came == 'via':
                        continue
                    if kind == 'call_back' and node != start and came != 'via':
                        continue
                    if target not in seen:
                        seen[target] = depth + 1
                        queue.append((target, kind, depth + 1))
        del seen[start]
        return seen


def trace(edges, start, direction='down'):
    return TraceGraph(edges).trace(start, direction)


# ---------------------------------------------------------------- order and lookup

def main_path(data):
    return [n for s in data['stages'] if s.get('main') for n in s['nodes']]


def neighbours(data):
    links = {}
    flow = main_path(data)
    for i, n in enumerate(flow):
        links[n['id']] = (flow[i - 1] if i else None, flow[i + 1] if i + 1 < len(flow) else None)
    for s in data['stages']:
        if not s.get('main'):
            for i, n in enumerate(s['nodes']):
                links[n['id']] = (s['nodes'][i - 1] if i else None,
                                  s['nodes'][i + 1] if i + 1 < len(s['nodes']) else None)
    return links


def expand(data, token):
    """'C10' → [C10]; 'C6-C14' or 'C6..C14' → the steps from C6 to C14 in map order."""
    order = [n['id'] for _, n in all_nodes(data)]
    m = re.fullmatch(r'([A-Z]{1,2}\d+[a-z]?)\s*(?:-|–|\.\.|~)\s*([A-Z]{1,2}\d+[a-z]?)', token)
    if m and m[1] in order and m[2] in order:
        a, b = sorted((order.index(m[1]), order.index(m[2])))
        return order[a:b + 1]
    return [token] if token in order else []


# ---------------------------------------------------------------- rendering

def lane_label(data, lane_id):
    for lane in data.get('lanes', []):
        if lane['id'] == lane_id:
            return lane.get('label') or lane_id
    return lane_id or ''


def _prefix(data):
    root = (data.get('root') or '.').replace('\\', '/').rstrip('/')
    return '' if root in ('', '.') else root + '/'


def _code_line(data, anchors):
    out = []
    for anchor in anchors:
        file, name = split_anchor(anchor)
        out.append(f'`{_prefix(data)}{file}`' + (f' `{name}`' if name else ''))
    return '；'.join(out)


def node_md(data, node, links, mlinks, heading='###'):
    names = {m['id']: m['name'] for m in modules_of(data)}
    lines = [f'{heading} {node["id"]} {node["title"]}', '', node['what'], '', '- 代码：' + _code_line(data, node['code'])]
    for key, label in (('state', '状态'), ('timing', '时序'), ('records', '记录')):
        if node.get(key):
            lines.append(f'- {label}：{node[key]}')
    if node.get('settings'):
        lines.append('- 设置：' + '、'.join(f'`{s}`' for s in node['settings']))
    for key, value in node.get('criteria', {}).items():
        lines.append(f'- {map_edit.LABELS.get(key, key)}：{value}')
    if node.get('tests'):
        lines.append('- 绑定测试：' + '、'.join(node['tests']))
    for entry in data.get('history', []):
        if entry.get('kind') == 'decision' and node['id'] in entry.get('ids', []):
            options = ' / '.join(entry.get('options', []))
            lines.append(f"- 决策（{entry['agent']}）：{entry['question']}（{options}） → {entry['answer']}")
    mods = mlinks.get(node['id'], {})
    if mods:
        lines.append('- 接口模块：' + '、'.join(f'{names.get(mid, mid)}（`{mid}`，{info["how"]}{"，自动" if info.get("auto") else ""}）'
                                           for mid, info in mods.items()))
    prev, nxt = links.get(node['id'], (None, None))
    lines.append(f'- 前后：{prev["id"] + " " + prev["title"] if prev else "无"} → '
                 f'{nxt["id"] + " " + nxt["title"] if nxt else "无"}')
    lines.append('')
    return lines


def module_md(data, m, mlinks, heading='###'):
    steps = {n['id']: n['title'] for _, n in all_nodes(data)}
    lines = [f'{heading} {m["name"]}（`{m["id"]}`，{m.get("kind", "")}）', '']
    if m.get('what'):
        lines += [m['what'], '']
    if m.get('config'):
        lines.append('- 配置：' + '；'.join(f'{k} = {v}' for k, v in list(m['config'].items())[:24]))
    if m.get('pins'):
        lines.append('- 引脚：' + '、'.join(f'{p.get("pin")} {p.get("signal", "")}{" " + p["label"] if p.get("label") else ""}'
                                         for p in m['pins']))
    if m.get('irq'):
        lines.append('- 中断：' + '、'.join(f'{i["name"]}（优先级 {i.get("priority", "")}）' for i in m['irq']))
    if m.get('dma'):
        lines.append('- DMA：' + '、'.join(' '.join(str(v) for v in d.values()) for d in m['dma']))
    if m.get('via'):
        lines.append('- 经由：' + '、'.join(f'`{v}`' for v in m['via']))
    if m.get('code'):
        lines.append('- 代码：' + _code_line(data, m['code']))
    users = [(nid, info) for nid, mods in mlinks.items() for mid, info in mods.items() if mid == m['id']]
    if users:
        lines.append('- 用到它的步骤：' + '、'.join(f'{nid} {steps.get(nid, "")}（{info["how"]}）' for nid, info in users))
    if m.get('match'):
        lines.append('- 认它的名字：' + '、'.join(f'`{t}`' for t in m['match'][:12]))
    lines.append('')
    return lines


def render_md(map_path, data, mlinks):
    links = neighbours(data)
    tool = tool_path()
    out = [f'# {data["project"]} 架构地图', '',
           f'> 由 `docs/arch-map.json` 生成（`python "{tool}" build`），对应代码 {data.get("version", "")}。不要手改本文件。', '']
    if data.get('summary'):
        out += [data['summary'], '']
    out += ['用户在架构地图页面上选出要优化的步骤、一段流程或接口模块，复制“改动单”（可能是多条的改动清单）交给 Agent。'
            '改动单里有编号（如 `C10`、`C6–C14`、模块 `usart3`）、动作、目标和代码位置。',
            f'收到后先运行 `python "{tool}" where <编号>` 看这一段，`impact <编号>` 看会波及哪里；改完运行 `touched` 列出动到的步骤和模块，'
            '在回复里写明编号；流程变了就改 `docs/arch-map.json` 再 `build`，最后 `record`。', '']
    team = team_of(data, project_dir(map_path, data))
    who = owners(map_path, data, team)
    out += ['## 分工', '', f'{team["source"]}。{team["note"]}'.rstrip('。') + '。只改自己负责的文件，别人的部分写成改动单交过去。', '']
    biggest = max(team['roles'], key=lambda r: sum(1 for rs in who.values() if rs and rs[0] == r['id']))
    for role in team['roles']:
        mine = [i for i, rs in who.items() if rs and rs[0] == role['id']]
        shared = [i for i, rs in who.items() if role['id'] in rs[1:]]
        # The division names the job, the agent and the model it runs.
        model = (role.get('model') or '').strip() or DEFAULT_MODELS.get(role.get('agent', ''), '')
        runs = f'{role["agent_name"]} · {model}' if model else role['agent_name']
        line = f'- **{role["label"]}（{runs}）**：{role.get("duty", "")}'
        if role.get('brief'):
            line += f'交接和验收标准见 `{role["brief"]}`。'
        out.append(line)
        files = f'  - 负责的文件：{"、".join(f"`{p}`" for p in role.get("owns", []))}' + \
            (f'，不含 {"、".join(f"`{p}`" for p in role["except"])}' if role.get('except') else '') + '。'
        if role is biggest and len(mine) > len(who) / 2:
            files += '按代码位置，下面没列出的步骤和模块都归它。'
        elif mine:
            files += f'按代码位置归它：{"、".join(mine)}。'
        if shared:
            files += f'{"、".join(shared)} 也有一部分代码归它。'
        out.append(files)
    out += [f'- **用户**：{team["user"]}', '']
    main = [s for s in data['stages'] if s.get('main')]
    if main:
        out += ['## 主路', '', '```']
        chain = []
        for s in main:
            chain.append(f'{s["id"]} {s["name"]}（{lane_label(data, s.get("lane"))}）')
            if s.get('handoff'):
                chain.append(f'──{s["handoff"]}──▶')
        out.append(' '.join(chain))
        for loop in data.get('loops', []):
            out.append(f'回路 {loop["from"]} → {loop["to"]}：{loop.get("label", "")}')
        for link in data.get('links', []):
            out.append(f'连接 {link["from"]} → {link["to"]}：{link.get("label", "")}')
        for ex in data.get('exits', []):
            out.append(f'出口 {ex["from"]} → {ex.get("label", "")}：{ex.get("note", "")}')
        out += ['```', '']
    systems = {s['id']: s.get('label', s['id']) for s in data.get('systems', [])}
    for stage in data['stages']:
        kind = '主路' if stage.get('main') else '旁路'
        system = f'{systems[stage["system"]]} · ' if stage.get('system') in systems else ''
        out += [f'## {stage["id"]} {stage["name"]}（{system}{lane_label(data, stage.get("lane"))} · {kind}）', '']
        meta = '。'.join(x for x in (stage.get('where'), stage.get('states') and '状态：' + stage['states']) if x)
        if meta:
            out += [meta + '。', '']
        for node in stage['nodes']:
            if node.get('group'):
                out += [f'**{node["group"]}**', '']
            out += node_md(data, node, links, mlinks)
    if modules_of(data):
        out += ['## 接口模块', '']
        groups = {}
        for m in modules_of(data):
            groups.setdefault(m.get('group') or '其他', []).append(m)
        for group, items in groups.items():
            out += [f'### {group}', '']
            for m in items:
                out += module_md(data, m, mlinks, heading='####')
    if data.get('excluded_functions'):
        out += ['## 不属于流程的函数', ''] + ['- ' + ref for ref in data['excluded_functions']] + ['']
    if data.get('retired'):
        out += ['## 退役的编号', ''] + [f'- {k}：{v}' for k, v in data['retired'].items()] + ['']
    if data.get('history'):
        out += ['## 最近改动', '']
        for h in reversed(data['history'][-15:]):
            out.append(f'- {h.get("at", "")} {"、".join(h.get("ids", []))}：{h.get("note", "")}'
                       + (f'（{h["rev"]}）' if h.get('rev') else ''))
        out.append('')
    return '\n'.join(out).rstrip() + '\n'


def render_html(map_path, data, mlinks):
    template = TEMPLATE.read_text(encoding='utf-8')
    page = dict(data, tool=tool_path(), built_at=datetime.now().strftime('%Y-%m-%d %H:%M'),
                repo=data.get('repo') or str(repo_of(map_path, data)),
                module_links=mlinks, edges=graph_edges(data, mlinks))
    blob = json.dumps(page, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/')
    title = f'{data["project"]} 架构地图'.replace('&', '&amp;').replace('<', '&lt;')
    return template.replace('__ARCH_TITLE__', title).replace('/*__ARCH_DATA__*/', blob)


def build(map_path, data, html=False):
    rows = anchor_rows(map_path,data)
    problems = check(map_path, data,rows)
    if problems:
        report(problems)
        sys.exit(1)
    mlinks = module_links(map_path, data,rows)
    html_path, md_path = map_path.with_suffix('.html'), map_path.with_suffix('.md')
    md_path.write_text(render_md(map_path, data, mlinks), encoding='utf-8', newline='\n')
    if html:
        html_path.write_text(render_html(map_path, data, mlinks), encoding='utf-8', newline='\n')
    total = sum(len(s['nodes']) for s in data['stages'])
    linked = sum(len(v) for v in mlinks.values())
    print(f'核对通过：{len(data["stages"])} 段 {total} 步，{len(modules_of(data))} 个接口模块，'
          f'{linked} 条步骤与模块的连接，代码位置都在。')
    unused = [m['id'] for m in modules_of(data) if not any(m['id'] in v for v in mlinks.values()) and not m.get('via')]
    if unused:
        print('还没有步骤用到的模块（补 match 或在步骤里写 modules）：' + '、'.join(unused[:20])
              + (f' 等 {len(unused)} 个' if len(unused) > 20 else ''))
    print(f'已写入 {md_path}' + (f'\n已写入 {html_path}（网页版，可分享）' if html else ''))
    print('打开的桌面程序会自己刷新；没打开就运行 open。')


def report(problems):
    print('地图和代码对不上：')
    for p in problems:
        print('  ' + p)


# ---------------------------------------------------------------- touched

def git(repo, *args):
    result = subprocess.run(['git', '-c', 'core.quotepath=false', '-C', str(repo), *args],
                            capture_output=True, text=True, encoding='utf-8', errors='replace')
    if result.returncode:
        sys.exit(f'git {" ".join(args)} 失败：{result.stderr.strip()}')
    return result.stdout


def changed_lines(repo, since):
    """{repo-relative path: set of changed line numbers in the current file, or None for whole file}."""
    changes = {}
    current = old = None
    for line in git(repo, 'diff', '-U0', '--no-color', since or 'HEAD', '--').splitlines():
        if line.startswith('--- '):
            source = line[4:]
            old = None if source == '/dev/null' else source[2:] if source.startswith('a/') else source
        elif line.startswith('+++ '):
            target = line[4:]
            current = None if target == '/dev/null' else target[2:] if target.startswith('b/') else target
            if current is not None:
                changes.setdefault(current, set())
            elif old:
                changes[old] = None          # the file was deleted
        elif line.startswith('@@') and current is not None:
            m = re.match(r'@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@', line)
            if m:
                start, count = int(m[1]), int(m[2] if m[2] is not None else 1)
                lines = changes[current]
                if lines is not None:
                    lines.update(range(start, start + count) if count else {max(start, 1)})
        elif line.startswith('diff --git'):
            current = None
    for path in git(repo, 'ls-files', '--others', '--exclude-standard').splitlines():
        changes[path] = None
    return changes


def touched(map_path, data, since, rows=None):
    repo = project_dir(map_path, data)
    top = Path(git(repo, 'rev-parse', '--show-toplevel').strip()).resolve()
    root = code_root(map_path, data).resolve()
    changes = changed_lines(top, since)
    hit, names_in_map, by_file = {}, set(), {}
    owners = [(n['id'], n['title'], n['code']) for _, n in all_nodes(data)]
    owners += [(m['id'], f'接口模块 {m["name"]}', m.get('code', [])) for m in modules_of(data)]
    titles = {oid:title for oid,title,_ in owners}
    modern = {o['id']:o for o in bindings.owners(data) if 'anchors' in o}
    mapped_definitions = {}
    local_symbols = {}
    for r in rows if rows is not None else anchor_rows(map_path,data):
        oid = r['owner_id']
        if oid not in modern:
            continue
        src = r.get('source') or {}
        a = next((a for a in modern[oid]['anchors'] if a['id']==r['anchor_id']),{})
        file = src.get('file') or a.get('file')
        if file not in changes:
            continue
        lines = changes[file]
        span = src.get('range')
        if not span and a.get('kind') == 'symbol' and (top / file).is_file():
            if file not in local_symbols:
                local_symbols[file] = map_runtime.symbols(file, (top / file).read_bytes())
            matches = [(lo, hi) for lo, hi, name in local_symbols[file] if name == a['symbol'].replace('::', '.')]
            if len(matches) == 1:
                span = dict(start_line=matches[0][0], end_line=matches[0][1])
        if lines is None or not span or any(span['start_line']<=line<=span['end_line'] for line in lines):
            hit.setdefault(oid,[titles[oid],set()])[1].add(a.get('symbol') or file)
            if span and a.get('kind') == 'symbol':
                candidate = r.get('candidate')
                name = (candidate.get('symbol', a['symbol']) if isinstance(candidate, dict) else a['symbol']).replace('::', '.').rsplit('.', 1)[-1]
                mapped_definitions.setdefault((file, name), []).append((span['start_line'], span['end_line']))
    for oid, title, anchors in owners:
        if oid in modern:
            continue
        for anchor in anchors:
            file, name = split_anchor(anchor)
            target = (root / file).resolve()
            if not target.is_relative_to(top):
                continue
            rel = target.relative_to(top).as_posix()
            parts = [p for p in re.split(r'\.|::', name) if p]
            by_file.setdefault(rel, []).append((oid, title, parts[-1] if parts else ''))
            names_in_map.update((rel, p) for p in parts)
    unmapped = []
    for rel, lines in sorted(changes.items()):
        path = top / rel
        suffix = path.suffix.lower()
        text = read(path) if path.is_file() else ''
        blocks = spans(text, suffix) if suffix in CODE_SUFFIXES else []
        source_lines = text.splitlines()
        bounded = []
        for start, end, name in blocks:
            while end > start and not source_lines[end - 1].strip():
                end -= 1
            bounded.append((start, end, name))
        blocks = bounded
        names, innermost = {''}, set()           # '' = the file itself changed
        if lines is None:
            names |= {name for _, _, name in blocks}
            innermost.update((start, name) for start, _, name in blocks)
        else:
            for line in lines:
                around = sorted((start, name) for start, end, name in blocks if start <= line <= end)
                names.update(name for _, name in around)
                if around:
                    innermost.add(around[-1])
        for oid, title, name in by_file.get(rel, []):
            # Linker scripts, device trees, manifests, Kconfig: any change counts.
            if name in names or suffix not in CODE_SUFFIXES:
                hit.setdefault(oid, [title, set()])[1].add(name or rel)
        if suffix in CODE_SUFFIXES and path.resolve().is_relative_to(root):
            exclusions = {s.partition(':')[2].replace('::', '.') for s in data.get('excluded_functions', [])
                          if s.partition(':')[0] == path.resolve().relative_to(root).as_posix()}
            if exclusions and path.is_file():
                excluded = [(lo, hi, name.split('.')[-1]) for lo, hi, name in map_runtime.symbols(rel, path.read_bytes())
                            if name in exclusions or name.split('.')[-1] in exclusions]
                innermost = {(start, name) for start, name in innermost
                             if not any(lo <= start <= hi and name == short for lo, hi, short in excluded)}
            missing = {name for start, name in innermost if (rel, name) not in names_in_map
                       and not any(lo <= start <= hi for lo, hi in mapped_definitions.get((rel, name), []))}
            for name in sorted(missing):
                unmapped.append(f'{rel}: {name}')
    return hit, unmapped, changes


# ---------------------------------------------------------------- commands

SKELETON = {
    'schema': 2,
    'project': '',
    'summary': '',
    'root': '.',
    'version': '',
    'rules': '动手前先读项目的 AGENTS.md / CLAUDE.md',
    'systems': [],
    'lanes': [
        {'id': 'main', 'label': '主流程', 'note': ''},
        {'id': 'side', 'label': '旁路与底座', 'note': ''},
    ],
    'stages': [],
    'modules': [],
    'links': [],
    'loops': [],
    'exits': [],
    'settings_source': [],
    'retired': {},
    'history': [],
}


def cmd_init(args):
    target = Path(args.map).resolve() if args.map else Path.cwd().resolve() / MAP_REL
    if target.is_dir():
        target = target / MAP_REL
    if target.exists():
        sys.exit(f'{target} 已经存在，不覆盖')
    data = dict(SKELETON, project=args.project or target.parent.parent.name, root=args.root or '.')
    target.parent.mkdir(parents=True, exist_ok=True)
    save(target, data)
    print(f'已建立 {target}。先 scan 和 import，再按 SKILL.md 读代码、填 stages，然后 build。')


def module_reference(ctx, ref):
    ref = ref.strip().replace('\\', '/')
    file, symbol = split_anchor(ref)
    if PureWindowsPath(ref).anchor or not file:
        raise ValueError(f'代码位置要使用源码根目录的相对路径：{ref}')
    path = safe_path(ctx.repo_path / ctx.root, file)
    if not path.is_file():
        raise ValueError(f'找不到文件 {file}')
    anchor = dict(kind='file', file=path.relative_to(ctx.repo_path).as_posix())
    if ':' in ref:
        if not all(re.split(r'\.|::', symbol)):
            raise ValueError(f'请填写完整的符号名：{ref}')
        config = path.suffix.lower() in ('.ioc', '.s', '.asm', '.ld', '.dts', '.dtsi', '.overlay')
        anchor.update(kind='config' if config else 'symbol', symbol=symbol)
    return anchor


def module_context(map_path, data):
    repo, root = fact_scope(map_path, data)
    try:
        return RepoContext.open(repo, root)
    except (FactError, FileNotFoundError) as error:
        if isinstance(error, FactError) and error.code != 'WORKSPACE_MISMATCH':
            raise
        # A plain project needs no Git. An empty .git directory higher up (e.g. a
        # sandbox marker) is neither a worktree's gitfile nor a repository with HEAD.
        if (repo / '.git').exists() or any((p / '.git').is_file() or (p / '.git/HEAD').is_file()
                                           for p in repo.parents):
            raise
        return RepoContext(repo, root)


def module_code(map_path, data, mid, refs):
    ctx = module_context(map_path, data)
    requested = [module_reference(ctx, ref) for ref in refs]
    provider = CBM() if any(a['kind'] != 'file' for a in requested) else None
    by_code = {}
    try:
        if provider:
            error = provider.refresh(ctx)['error']
            if error:
                raise ValueError(f"{error['code']} · {error['message']}")
        for anchor in requested:
            anchor['id'] = f'a{len(by_code) + 1}'
            ref = bindings.projection(anchor, ctx)
            if ref in by_code:
                continue
            if anchor['kind'] == 'symbol':
                hits = provider.find(dict(file=anchor['file'], symbol=anchor['symbol']))
                if len(hits) != 1:
                    reason = '指定文件中有多个同名定义，无法唯一绑定' if hits else '在指定文件中找不到可核验的定义'
                    raise ValueError(f'{ref}：{reason}')
                anchor = bindings.binding(anchor, hits[0], provider)
            if provider:
                row = bindings.diagnose(mid, anchor, provider)
                if row['status'] != 'verified':
                    raise ValueError(f"{ref}：{row['status']} · {row['reason']}")
            by_code.setdefault(bindings.projection(anchor, ctx), anchor)
        if ctx.commit and not git(ctx.repo_path, 'status', '--porcelain=v1', '-z', '--untracked-files=all'):
            tracked = set(git(ctx.repo_path, '--literal-pathspecs', 'ls-tree', '-rz', '--name-only',
                              ctx.commit, '--', ctx.root).split('\0'))
            for anchor in by_code.values():
                if anchor['file'] in tracked:
                    anchor['last_verified_commit'] = ctx.commit
        if provider:
            provider.ensure_fresh()
        return list(by_code), list(by_code.values())
    finally:
        if provider:
            provider.close()


def cmd_add_module(args):
    path = find_map(args.map).resolve()
    mid, name = args.id.strip(), args.name.strip()
    if not MODULE_ID.fullmatch(mid):
        sys.exit('模块 ID 必须以小写英文字母或数字开头，只能包含小写英文字母、数字和连字符。')
    if not name:
        sys.exit('请填写模块名称。')
    try:
        with module_write_lock(path):
            original = path.read_bytes()
            data = json.loads(original)
            nodes = {n['id']: n for _, n in all_nodes(data)}
            if mid in nodes or any(s['id'] == mid for s in data.get('stages', [])) or mid in _modules_by_id(data):
                raise ValueError(f'地图上已存在 ID {mid}，请换一个模块 ID。')
            if mid in data.get('retired', {}):
                raise ValueError(f'模块 ID {mid} 已经退役，请使用新 ID。')
            for step in args.step:
                if step not in nodes:
                    raise ValueError(f'找不到关联步骤 {step}，请刷新地图并重新选择。')
            module = dict(id=mid, name=name)
            for field in ('kind', 'group', 'what'):
                value = getattr(args, field).strip()
                if value:
                    module[field] = value
            if args.code:
                module['code'], module['anchors'] = module_code(path, data, mid, args.code)
            if data.get('modules') is None:
                data['modules'] = []
            data['modules'].append(module)
            for step in dict.fromkeys(args.step):
                refs = nodes[step].setdefault('modules', [])
                if not any(ref.partition(':')[0] == mid for ref in refs):
                    refs.append(mid)
            if path.read_bytes() != original:
                raise ValueError('地图在编辑期间已变更，请刷新后重试。')
            save(path, data)
    except (OSError, ValueError, FactError) as error:
        sys.exit(str(error))
    print(f'已添加模块 {mid}')


def _root_for(args):
    if getattr(args, 'root', None):
        return Path(args.root).resolve()
    try:
        map_path = find_map(args.map)
        return code_root(map_path, load(map_path)).resolve()
    except SystemExit:
        return Path.cwd().resolve()


def cmd_draft(args):
    from archscan import scan

    root = _root_for(args)
    result = scan(root)
    draft = dict(
        status="needs_review",
        source=str(root),
        stages=[],
        interfaces=[],
        warnings=["按执行上下文起草，顺序和业务语义需要人工确认"],
    )
    for category, items in result["found"].items():
        if items:
            draft["stages"].append(
                dict(
                    context=category,
                    nodes=[
                        dict(
                            file=f,
                            line=line,
                            symbol=name,
                            reason=reason,
                            evidence="adapter",
                            certainty="inferred",
                        )
                        for f, line, name, reason in items
                    ],
                )
            )
    for (kind, name), uses in sorted(result["interfaces"].items()):
        draft["interfaces"].append(
            dict(kind=kind, name=name, uses=uses, evidence="adapter", certainty="inferred")
        )
    text = json.dumps(draft, ensure_ascii=False, indent=2)
    if args.out:
        with Path(args.out).open("x", encoding="utf-8") as f:
            f.write(text + "\n")
    else:
        print(text)


def cmd_scan(args):
    from native_queries import scan
    scan(HERE.parent, _root_for(args), args.all)


def cmd_import(args):
    import archimport
    target = Path(args.path).resolve()
    if args.merge:
        map_path = find_map(args.map)
        data = load(map_path)
        root = code_root(map_path, data).resolve()
    else:
        root = Path(args.root).resolve() if args.root else (target if target.is_dir() else target.parent)
    results = archimport.run(target, root)
    if not results:
        sys.exit(f'{target} 里没有认得的配置文件（.ioc、manifest.json、package.json、plugin.json、hooks.json、.mcp.json、'
                 'SKILL.md、pyproject.toml、.overlay/.dts、compose.yml）')
    modules = []
    for r in results:
        print(f'{r["summary"]}  ← {r["file"]}')
        for m in r['modules']:
            bits = [m.get('kind', '')]
            if m.get('pins'):
                bits.append(f'{len(m["pins"])} 个引脚')
            if m.get('irq'):
                bits.append('中断 ' + '、'.join(f'{i["name"]}:{i.get("priority", "")}' for i in m['irq']))
            if m.get('dma'):
                bits.append('DMA ' + '、'.join(d.get('stream', '') for d in m['dma']))
            if m.get('code'):
                bits.append('代码 ' + '、'.join(m['code'][:2]))
            print(f'  {m["id"]:<22} {m["name"]}：' + '，'.join(b for b in bits if b))
        for hint in r.get('hints', []):
            print(f'  · {hint}')
        print()
        modules += r['modules']
    if args.merge:
        added, updated = archimport.merge(data, modules)
        save(map_path, data)
        print(f'已写进 {map_path}：新增 {added} 个模块，更新 {updated} 个。接着 build 看哪些步骤连上了。')
    elif args.json:
        print(json.dumps(modules, ensure_ascii=False, indent=2))
    else:
        print('加 --merge 写进地图（保留手写的 what、via 和额外的 match），或 --json 看完整内容。')


def _browser():
    import shutil
    candidates = [
        Path(r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'),
        Path(r'C:\Program Files\Microsoft\Edge\Application\msedge.exe'),
        Path.home() / 'AppData' / 'Local' / 'Microsoft' / 'Edge' / 'Application' / 'msedge.exe',
        Path(r'C:\Program Files\Google\Chrome\Application\chrome.exe'),
        Path(r'C:\Program Files (x86)\Google\Chrome\Application\chrome.exe'),
    ]
    for c in candidates:
        if c.is_file():
            return str(c)
    for name in ('msedge', 'microsoft-edge', 'google-chrome', 'chromium', 'chrome'):
        found = shutil.which(name)
        if found:
            return found
    return None


def cmd_open(args):
    """Open the map in 架构地图: the native WinUI 3 app when installed, else the PyQt6 app, else the web page (--web)."""
    map_path = find_map(args.map)
    app = HERE.parent / 'app' / 'archmap_app.py'
    native = native_app()
    if not args.web and not args.qt and native:
        remember_engine()
        flags = dict(creationflags=getattr(subprocess, 'DETACHED_PROCESS', 0) | getattr(subprocess, 'CREATE_NEW_PROCESS_GROUP', 0))
        subprocess.Popen([str(native), str(map_path)] + (['--select', args.select] if args.select else []),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **flags)
        print(f'已打开架构地图：{map_path}')
        return
    if not args.web and app.is_file():
        try:
            import importlib.util
            has_qt = importlib.util.find_spec('PyQt6') is not None
        except Exception:
            has_qt = False
        if has_qt:
            exe = Path(sys.executable)
            windowed = exe.with_name('pythonw.exe') if exe.name.lower() == 'python.exe' and exe.with_name('pythonw.exe').exists() else exe
            cmd = [str(windowed), str(app), str(map_path)] + (['--select', args.select] if args.select else [])
            flags = dict(creationflags=getattr(subprocess, 'DETACHED_PROCESS', 0) | getattr(subprocess, 'CREATE_NEW_PROCESS_GROUP', 0)) \
                if sys.platform == 'win32' else dict(start_new_session=True)
            env = {k: v for k, v in __import__('os').environ.items()}
            subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env, **flags)
            print(f'已打开桌面程序：{map_path}')
            return
        print('没有 PyQt6（pip install PyQt6），改用网页版。')
    html = map_path.with_suffix('.html')
    if not html.exists() or map_path.stat().st_mtime > html.stat().st_mtime:
        build(map_path, load(map_path), html=True)
    uri = html.resolve().as_uri() + (f'#{args.select}' if args.select else '')
    browser = _browser()
    if not browser:
        import webbrowser
        webbrowser.open(uri)
        print(f'没有找到 Edge 或 Chrome，已用默认浏览器打开：{uri}')
        return
    profile = app_data_dir() / 'window-profile'
    profile.mkdir(parents=True, exist_ok=True)
    flags = dict(creationflags=getattr(subprocess, 'DETACHED_PROCESS', 0) | getattr(subprocess, 'CREATE_NEW_PROCESS_GROUP', 0)) \
        if sys.platform == 'win32' else dict(start_new_session=True)
    subprocess.Popen([browser, f'--app={uri}', f'--user-data-dir={profile}', '--no-first-run', '--no-default-browser-check',
                      '--window-size=1440,900'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **flags)
    print(f'已在独立窗口打开 {html}')


def _start_menu_link(target, arguments, workdir, icon):
    programs = Path(os.environ['APPDATA']) / 'Microsoft' / 'Windows' / 'Start Menu' / 'Programs'
    link = programs / '架构地图.lnk'
    script = (f'$s = (New-Object -ComObject WScript.Shell).CreateShortcut("{link}"); '
              f'$s.TargetPath = "{target}"; $s.Arguments = \'{arguments}\'; $s.WorkingDirectory = "{workdir}"; '
              f'$s.IconLocation = "{icon}"; $s.Description = "架构地图：把程序画成可操作的架构图"; $s.Save()')
    result = subprocess.run(['powershell', '-NoProfile', '-Command', script], capture_output=True, text=True)
    if result.returncode:
        sys.exit(f'建快捷方式失败：{result.stderr.strip()}')
    return link


def cmd_install_app(args):
    """Refuse before touching anything: v3.1's window only works beside the Rust host and engine from the same package."""
    sys.exit('v3.1 的窗口要和 Rust 宿主成套安装，这个命令不会改动现有安装。\n'
             '请解压 Windows 发布包，运行其中的 archmap-install.exe install。它会装到独立目录，旧版保留。')


def cmd_shortcut(args):
    """Put 架构地图 in the Start menu (Windows): the native app when installed, else pythonw + the PyQt6 app."""
    if sys.platform != 'win32':
        sys.exit('只在 Windows 上建开始菜单快捷方式')
    native = native_app()
    if native:
        link = _start_menu_link(native, '', native.parent, native)
        print(f'已在开始菜单建好“架构地图”：{link}')
        return
    app = HERE.parent / 'app' / 'archmap_app.py'
    exe = Path(sys.executable)
    pythonw = exe.with_name('pythonw.exe') if exe.with_name('pythonw.exe').exists() else exe
    base = app_data_dir()
    base.mkdir(parents=True, exist_ok=True)
    ico = base / 'archmap.ico'
    subprocess.run([str(exe), '-c', (
        'import sys; sys.path.insert(0, r"%s"); '
        'from PyQt6.QtWidgets import QApplication; app = QApplication([]); '
        'import archmap_app; archmap_app.app_icon().pixmap(256, 256).save(r"%s", "ICO")') % (app.parent, ico)],
        capture_output=True)
    programs = Path(os.environ['APPDATA']) / 'Microsoft' / 'Windows' / 'Start Menu' / 'Programs'
    link = programs / '架构地图.lnk'
    script = (f'$s = (New-Object -ComObject WScript.Shell).CreateShortcut("{link}"); '
              f'$s.TargetPath = "{pythonw}"; $s.Arguments = \'"{app}"\'; $s.WorkingDirectory = "{base}"; '
              + (f'$s.IconLocation = "{ico}"; ' if ico.exists() else '') +
              '$s.Description = "架构地图：把程序画成可操作的架构图"; $s.Save()')
    result = subprocess.run(['powershell', '-NoProfile', '-Command', script], capture_output=True, text=True)
    if result.returncode:
        sys.exit(f'建快捷方式失败：{result.stderr.strip()}')
    print(f'已在开始菜单建好“架构地图”：{link}')


def cmd_check(args):
    map_path = find_map(args.map)
    problems = check(map_path, load(map_path))
    if problems:
        report(problems)
        sys.exit(1)
    print('结构检查通过。旧版 code 采用兼容检查，未验证的锚点可用 anchors status 查看。')


def cmd_build(args):
    map_path = find_map(args.map)
    build(map_path, load(map_path), html=args.html)


def export(map_path, data, original=None):
    """Everything the desktop app draws, resolved: module links, edges, traces from every item, check result."""
    warnings = []
    rows = anchor_rows(map_path,data)
    try:
        links = module_links(map_path, data,rows)
    except Exception as error:                          # unreadable code must not stop the map from showing
        links, warnings = {}, [f'连接接口模块时出错：{error}']
    edges = graph_edges(data, links)
    try:
        problems = check(map_path, data,rows)
    except Exception as error:
        problems = [f'核对时出错：{error}']
    ids = [n['id'] for _, n in all_nodes(data)] + [m['id'] for m in modules_of(data)]
    graph = TraceGraph(edges)
    traces = {i: {'down': graph.trace(i, 'down'), 'up': graph.trace(i, 'up')} for i in ids}
    team = team_of(data, project_dir(map_path, data))
    team['owners'] = owners(map_path, data, team)
    out = dict(data)
    from worktask import task_for
    task = task_for(map_path, project_dir(map_path, data))
    if task and task.get("plan"):
        out["plan"] = task["plan"]
    out.update(revision=map_edit.revision(map_path, original if original is not None else map_path.read_bytes()),
               activity=map_activity.view(map_path, data), project=data.get('project') or map_path.parent.parent.name, map=str(map_path),
               repo=str(project_dir(map_path,data)), root=str(code_root(map_path,data).relative_to(project_dir(map_path,data))) if REPO_OVERRIDE else data.get('root','.'), tool=tool_path(),
               resolved=dict(anchors=rows, links=links, edges=edges, problems=problems + warnings, traces=traces, team=team))
    return out


def cmd_export(args):
    map_path = find_map(args.map)
    original = map_path.read_bytes()
    text = json.dumps(export(map_path, json.loads(original), original), ensure_ascii=False)
    if args.out:
        Path(args.out).write_text(text, encoding='utf-8')
    else:
        sys.stdout.write(text)


def remember_engine():
    """Tell the native app which Python and which archmap.py to run."""
    base = app_data_dir()
    try:
        base.mkdir(parents=True, exist_ok=True)
        (base / 'engine.json').write_text(json.dumps(dict(python=sys.executable, script=tool_path(), data_dir=str(base)), ensure_ascii=False),
                                         encoding='utf-8')
    except OSError:
        pass


def native_app():
    """Return the installed WinUI 3 executable, following a migrated installation."""
    exe = native_install_dir() / 'ArchMap.exe'
    return exe if sys.platform == 'win32' and exe.is_file() else None


def _modules_by_id(data):
    return {m['id']: m for m in modules_of(data)}


def cmd_where(args):
    map_path = find_map(args.map)
    data = load(map_path)
    links = neighbours(data)
    mlinks = module_links(map_path, data)
    by_id = {n['id']: (s, n) for s, n in all_nodes(data)}
    mods = _modules_by_id(data)
    team = team_of(data, project_dir(map_path, data))
    who = owners(map_path, data, team)
    shown = []
    for token in args.query:
        token = token.strip()
        if token in mods:
            print('\n'.join(module_md(data, mods[token], mlinks, heading='##')))
            continue
        ids = expand(data, token)
        if not ids:
            if token in data.get('retired', {}):
                print(f'{token} 已退役：{data["retired"][token]}\n')
                continue
            q = token.lower()
            ids = [n['id'] for _, n in all_nodes(data)
                   if q in ' '.join([n['id'], n['title'], n['what'], ' '.join(n['code']), n.get('state', ''),
                                     n.get('timing', ''), n.get('records', ''), ' '.join(n.get('settings', []))]).lower()]
            hits = [m for m in modules_of(data)
                    if q in ' '.join([m['id'], m['name'], m.get('kind', ''), m.get('what', ''), ' '.join(m.get('match', []))]).lower()]
            for m in hits:
                print('\n'.join(module_md(data, m, mlinks, heading='##')))
            if not ids and not hits:
                print(f'没有找到 {token}\n')
        for nid in ids:
            if nid in shown:
                continue
            shown.append(nid)
            stage, node = by_id[nid]
            roles = {r['id']: r for r in team['roles']}
            owner = ' + '.join(f'{roles[r]["label"]}（{roles[r]["agent_name"]}）' for r in who.get(nid, []) if r in roles)
            print(f'[{stage["id"]} {stage["name"]} · {lane_label(data, stage.get("lane"))} · 归 {owner}]')
            print('\n'.join(node_md(data, node, links, mlinks, heading='##')))


def cmd_impact(args):
    map_path = find_map(args.map)
    data = load(map_path)
    mlinks = module_links(map_path, data)
    graph = TraceGraph(graph_edges(data, mlinks))
    titles = {n['id']: n['title'] for _, n in all_nodes(data)}
    titles.update({m['id']: f'接口模块 {m["name"]}' for m in modules_of(data)})
    order = [n['id'] for _, n in all_nodes(data)] + [m['id'] for m in modules_of(data)]
    direction = 'both' if args.both else 'up' if args.up else 'down'
    words = {'down': '往下会影响到', 'up': '数据和条件来自', 'both': '上下游一共连到'}
    for token in args.ids:
        starts = expand(data, token) or ([token] if token in titles else [])
        if not starts:
            print(f'没有找到 {token}')
            continue
        reached = {}
        for s in starts:
            reached.update(graph.trace(s, direction))
        for s in starts:
            reached.pop(s, None)
        print(f'{token} {words[direction]} {len(reached)} 处：')
        for oid in sorted(reached, key=lambda x: order.index(x) if x in order else 10 ** 6):
            print(f'  {oid} {titles.get(oid, "")}')
        print()


def cmd_touched(args):
    map_path = find_map(args.map)
    data = load(map_path)
    hit, unmapped, changes = touched(map_path, data, args.since)
    order = [n['id'] for _, n in all_nodes(data)] + [m['id'] for m in modules_of(data)]
    ids = sorted(hit, key=order.index)
    if args.ids_only:
        print(','.join(ids))
        return
    if not changes:
        print('没有改动。')
        return
    print(f'对比 {args.since or "HEAD"}，改了 {len(changes)} 个文件。')
    if ids:
        print('动到的步骤和接口模块：')
        for oid in ids:
            title, names = hit[oid]
            print(f'  {oid} {title}：{"、".join(sorted(names))}')
    else:
        print('没有动到地图上的步骤或模块。')
    if unmapped:
        print('改动里没在地图上的函数（如果它属于流程的一步，补进地图）：')
        for item in unmapped[:40]:
            print('  ' + item)
        if len(unmapped) > 40:
            print(f'  ……还有 {len(unmapped) - 40} 个')


def cmd_record(args):
    map_path = find_map(args.map)
    with module_write_lock(map_path):
        _record(args, map_path)


def _record(args, map_path):
    data = load(map_path)
    known = {n['id'] for _, n in all_nodes(data)} | set(data.get('retired', {})) | set(_modules_by_id(data))
    ids = []
    for token in re.split(r'[,，、\s]+', args.ids.strip()):
        if not token:
            continue
        found = expand(data, token) or ([token] if token in known else [])
        if not found:
            sys.exit(f'{token} 不在地图上')
        ids += found
    rev = args.rev
    if rev is None:
        try:
            rev = git(repo_of(map_path, data), 'rev-parse', '--short', 'HEAD').strip()
        except SystemExit:
            rev = ''
    entry = dict(at=datetime.now().strftime('%Y-%m-%d %H:%M'), ids=ids, note=args.note.strip())
    if rev:
        entry['rev'] = rev
    if args.by:
        entry['by'] = args.by
    problems = check(map_path, data)
    if problems:
        report(problems)
        sys.exit('先修好地图再记录，这次没有记下。')
    data.setdefault('history', []).append(entry)
    data['history'] = map_edit.trim(data['history'], HISTORY_KEEP)
    save(map_path, data)
    print(f'已记下：{"、".join(ids)}')
    build(map_path, data)


def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8')
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument('--map', default=argparse.SUPPRESS, help='docs/arch-map.json 的路径或项目目录')
    common.add_argument('--repo', default=argparse.SUPPRESS, help='代码换成另一个目录（如另一个分支的工作树）来核对')
    parser = argparse.ArgumentParser(prog='archmap', description='架构地图：建立、导入、核对、查找、追踪、记录', parents=[common])
    sub = parser.add_subparsers(dest='command', required=True)

    def add(name, **kw):
        return sub.add_parser(name, parents=[common], **kw)

    api = sys.modules[__name__]
    map_edit.register(add, api)
    map_runtime.register(add, api)
    map_mcp.register(add, api)
    register_facts(add)
    from facts.clangd import register as register_clangd
    register_clangd(add)
    p = add('anchors',help='查看漂移或显式确认锚点基线')
    p.add_argument('action',choices=('status','migrate','accept'))
    p.add_argument('--owner')
    p.add_argument('--choices',help='按锚点 ID 指定候选的 JSON 对象（file、symbol、可选 signature_hash）')
    p.set_defaults(func=cmd_anchors)
    p = add('init', help='建立空地图')
    p.add_argument('--project')
    p.add_argument('--root', help='代码根目录（相对项目目录，也可以是绝对路径），代码位置都相对它写')
    p.set_defaults(func=cmd_init)
    p=add('draft',help='生成待审核的架构草稿')
    p.add_argument('--root')
    p.add_argument('--out',help='仅写入新文件')
    p.set_defaults(func=cmd_draft)
    p = add('scan', help='找入口、执行上下文、交接物、宿主扩展点和接口，起草地图用')
    from native_queries import scan_arguments
    scan_arguments(p)
    p.set_defaults(func=cmd_scan)
    p = add('import', help='从 .ioc、扩展或插件清单、package.json 等导入接口模块')
    p.add_argument('path', help='配置文件，或项目目录（自动找认得的文件）')
    p.add_argument('--root', help='代码根目录（不 --merge 时用，默认是配置文件所在目录）')
    p.add_argument('--merge', action='store_true', help='写进 docs/arch-map.json')
    p.add_argument('--json', action='store_true', help='打印完整的模块 JSON')
    p.set_defaults(func=cmd_import)
    p = add('add-module', help='手工添加接口模块并写入地图')
    p.add_argument('--id', required=True, help='稳定的模块 ID')
    p.add_argument('--name', required=True, help='模块名称')
    p.add_argument('--kind', default='', help='类型')
    p.add_argument('--group', default='', help='分组')
    p.add_argument('--what', default='', help='说明')
    p.add_argument('--code', action='append', default=[], help='相对源码根目录的文件或 文件:符号，可重复')
    p.add_argument('--step', action='append', default=[], help='使用此模块的步骤 ID，可重复')
    p.set_defaults(func=cmd_add_module)
    add('shortcut', help='在开始菜单放一个“架构地图”（Windows）').set_defaults(func=cmd_shortcut)
    p = add('open', help='在桌面程序里打开地图')
    p.add_argument('--select', help='打开时选中的编号，如 C10、C6-C9 或 C6--C9')
    p.add_argument('--qt', action='store_true', help='用 PyQt6 版（没装原生程序时自动用它）')
    p.add_argument('--web', action='store_true', help='改用网页版（Edge / Chrome 应用窗口）')
    p.set_defaults(func=cmd_open)
    add('install-app', help='说明如何安装 v3.1，不改动现有安装').set_defaults(func=cmd_install_app)
    add('check', help='核对地图和代码').set_defaults(func=cmd_check)
    p = add('build', help='核对后连接模块，生成给 Agent 看的 md（桌面程序会自己刷新）')
    p.add_argument('--html', action='store_true', help='另外生成一份可分享的网页版')
    p.set_defaults(func=cmd_build)
    p = add('export', help='输出解析好的整张地图 JSON（连线、追踪、核对结果），桌面程序用')
    p.add_argument('--out', help='写到文件而不是标准输出')
    p.set_defaults(func=cmd_export)
    from native_queries import graph_arguments
    p = add('where', help='按编号、区间、模块编号或文字查')
    graph_arguments(p, 'where')
    p.set_defaults(func=cmd_where)
    p = add('impact', help='改这里会影响到哪（--up 看它依赖什么）')
    graph_arguments(p, 'impact')
    p.set_defaults(func=cmd_impact)
    p = add('touched', help='一次改动动到了哪些步骤和模块')
    p.add_argument('--since', help='和哪个提交比（默认 HEAD，即未提交的改动）')
    p.add_argument('--ids-only', action='store_true')
    p.set_defaults(func=cmd_touched)
    p = add('record', help='把一次改动记到地图上并重新生成')
    p.add_argument('--ids', required=True, help='如 C10,C17、C6-C14 或模块编号')
    p.add_argument('--note', required=True)
    p.add_argument('--rev', help='提交号，默认当前 HEAD')
    p.add_argument('--by', help='谁改的，如 Claude Code、Gemini、Codex')
    p.set_defaults(func=cmd_record)
    args = parser.parse_args()
    args.map = getattr(args, 'map', None)
    global REPO_OVERRIDE
    if getattr(args, 'repo', None):
        REPO_OVERRIDE = Path(args.repo).resolve()
        if args.command == 'add-module':
            sys.exit('--repo 只用于核对和查看。添加模块时请用 --map 选择要写入的地图。')
        if args.command in ('build', 'record'):
            sys.exit('--repo 只用于核对和查看，不能用来生成页面')
    task_repo=os.environ.get('ARCHMAP_TASK_REPO')
    if task_repo:
        task_path=Path(task_repo).resolve()
        if REPO_OVERRIDE and REPO_OVERRIDE!=task_path:
            sys.exit('WORKSPACE_MISMATCH: 任务只绑定本工作树')
        REPO_OVERRIDE=task_path
        if args.command in ('record','build','anchors','import','add-module', 'answer', *map_edit.COMMANDS):
            target=find_map(args.map).resolve()
            task_map=os.environ.get('ARCHMAP_TASK_MAP')
            if args.command in (*map_edit.COMMANDS, 'answer') and task_map and target != Path(task_map).resolve():
                sys.exit('WORKSPACE_MISMATCH: 编辑命令只绑定当前任务地图')
            if not target.is_relative_to(task_path) and not (task_map and target==Path(task_map).resolve()):
                sys.exit('WORKSPACE_MISMATCH: 只能写任务地图')
    args.func(args)


if __name__ == '__main__':
    sys.modules['archmap'] = sys.modules[__name__]
    main()
