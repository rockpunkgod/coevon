"""Legacy CLI entry points backed by the native release CLI when available."""
import argparse
from itertools import islice
import os
from pathlib import Path
import subprocess
import sys


class QueryParser(argparse.ArgumentParser):
    def error(self, message):
        # The full legacy parser owns help, abbreviations, and all usage diagnostics.
        raise ValueError(message)


def graph_arguments(parser, name):
    parser.add_argument('query' if name == 'where' else 'ids', nargs='+')
    if name == 'impact':
        parser.add_argument('--up', action='store_true')
        parser.add_argument('--both', action='store_true')


def scan_arguments(parser):
    parser.add_argument('--root', help='要扫的代码目录（默认：地图的 root，没有地图就用当前目录）')
    parser.add_argument('--all', action='store_true', help='连第三方目录（Drivers、Middlewares 等）一起扫')


def parse_query(argv):
    if not any(arg in ('where', 'impact', 'scan') for arg in argv) or '-h' in argv or '--help' in argv:
        return None
    common = QueryParser(add_help=False, allow_abbrev=False)
    common.add_argument('--map', default=argparse.SUPPRESS)
    common.add_argument('--repo', default=argparse.SUPPRESS)
    parser = QueryParser(add_help=False, parents=[common], allow_abbrev=False)
    verbs = parser.add_subparsers(dest='verb', required=True)
    for name in ('where', 'impact'):
        query = verbs.add_parser(name, parents=[common], add_help=False, allow_abbrev=False)
        graph_arguments(query, name)
    scan_arguments(verbs.add_parser('scan', parents=[common], add_help=False, allow_abbrev=False))
    try:
        return parser.parse_args(argv)
    except ValueError:
        return None


def engine(root):
    if os.environ.get('ARCHMAP_PYTHON_ONLY') == '1':
        return None
    chosen = Path(os.environ.get('ARCHMAP_CLI', ''))
    if chosen.is_absolute() and chosen.is_file():
        return [chosen]
    suffix = '.exe' if os.name == 'nt' else ''
    # Require a matching host to distinguish the original Windows GUI from the CLI.
    for stem in ("coevon", "archmap"):
        name = stem + suffix
        if (root / (stem + "-host" + suffix)).is_file() and (root / name).is_file():
            return [root / name]
        release = root / "target" / "release" / name
        if (root / "crates/archmap-cli/Cargo.toml").is_file() and release.is_file():
            return [release]
    local = Path(os.environ.get("LOCALAPPDATA", ""))
    if os.name == "nt" and local.is_absolute():
        for folder in ("Coevon", "ArchMap-Rust"):
            install = local / "Programs" / folder
            if (install / "archmap-rust.root").is_file():
                for name in ("Coevon.exe", "ArchMap Rust.exe"):
                    launcher = install / name
                    if launcher.is_file():
                        return [launcher, "launch", "--cli", "--"]
    return None


def _execute(command):
    try:
        result = subprocess.run(command, capture_output=True)
        if result.returncode or result.stderr:
            return False
        output = result.stdout.decode('utf-8')
    except (OSError, UnicodeError):
        return False
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8')
    sys.stdout.write(output)
    return True


def execute(root, argv):
    """Run a supported read-only command when its Rust engine is available."""
    command = engine(root)
    return command is not None and _execute([*command, *argv])


def scan(tool_root, directory, include_vendor):
    directory = Path(directory).resolve()
    if not directory.is_dir():
        sys.exit(f'目录不存在：{directory}')
    task_repo = os.environ.get('ARCHMAP_TASK_REPO')
    if not task_repo or directory.is_relative_to(Path(task_repo).resolve()):
        command = ['scan', '--root', directory, '--legacy-output']
        if include_vendor:
            command.append('--all')
        if execute(tool_root, command):
            return

    from archscan import print_scan, scan as legacy_scan
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8')
    print_scan(directory, legacy_scan(directory, include_vendor=include_vendor))


def _legacy_config(config):
    if not isinstance(config, dict):
        return bool(config)
    for value in islice(config.values(), 24):
        if isinstance(value, (dict, list, float)):
            return True
        if isinstance(value, int) and not -(2 ** 63) <= value < 2 ** 64:
            return True
    return False


def _where_compatible(doc, query):
    # The legacy renderer requires these fields and owns their diagnostics.
    if any('name' not in stage or any('what' not in node or 'code' not in node
           for node in stage['nodes']) for stage in doc['stages']):
        return False
    # Rust displays compound config values as JSON and can format numbers
    # differently. Preserve the legacy Python presentation at this entry point.
    modules = doc.get('modules') or []
    legacy = {module['id'] for module in modules if _legacy_config(module.get('config'))}
    if not legacy:
        return True
    tokens = {token.strip() for token in query}
    # Exact IDs select only their own entries. A text query can also show modules.
    exact = {node['id'] for stage in doc['stages'] for node in stage['nodes']}
    exact.update(module['id'] for module in modules)
    return not (tokens & legacy) and tokens <= exact


def run(argv, root, find_map, load):
    if os.environ.get('ARCHMAP_PYTHON_ONLY') == '1':
        return False
    args = parse_query(argv)
    if args is None:
        return False
    repo = getattr(args, 'repo', None)
    task = os.environ.get('ARCHMAP_TASK_REPO')
    if task and repo and Path(repo).resolve() != Path(task).resolve():
        return False
    if args.verb == 'scan':
        directory = args.root
        if not directory:
            try:
                find_map(getattr(args, 'map', None))
            except SystemExit:
                # No map above this directory. The legacy scanner uses the cwd.
                directory = Path.cwd()
            else:
                # The full CLI resolves a map's code root and repository binding.
                return False
        scan(root, directory, args.all)
        return True
    ids = args.query if args.verb == 'where' else args.ids
    # Python treats ASCII information separators as whitespace in tokens and ranges.
    if any(any(separator in token for separator in '\x1c\x1d\x1e\x1f') for token in ids):
        return False
    command = engine(root)
    if command is None:
        return False
    path = find_map(getattr(args, 'map', None))
    if args.verb == 'where':
        doc = load(path)
        try:
            if not _where_compatible(doc, args.query):
                return False
        except (AttributeError, KeyError, TypeError):
            return False
    command.extend(['--map', path])
    if task or repo:
        command.extend(['--repo', task or repo])
    command.append(args.verb)
    if getattr(args, 'up', False):
        command.append('--up')
    if getattr(args, 'both', False):
        command.append('--both')
    command.extend(['--', *ids])
    return _execute(command)
