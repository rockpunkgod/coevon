"""Reading code without a parser: where things are defined, and which lines a definition covers.

Good enough to check that a map's anchors still exist, to tell which step a diff
touched, and to find calls inside a step's functions. Covers Python, JS/TS,
C/C++ (including embedded idioms), Java/C#/Kotlin/Swift, Go, Rust, assembly and
a handful of scripting languages; anything else falls back to a word search.
"""
import re
from pathlib import Path

NAME = r'[A-Za-z_$][\w$]*'
MODIFIERS = (r'(?:(?:export|default|public|private|protected|internal|static|async|final|abstract|sealed|'
             r'override|virtual|readonly|unsafe|extern|inline|open|suspend|constexpr|consteval|explicit|friend|'
             r'pub(?:\([^)]*\))?)\s+)*')
# def / class / function / func / fn / struct ... in most languages
KEYWORD_DEF = re.compile(
    rf'^(\s*)(?:@[\w.]+(?:\([^)]*\))?\s+)*(?:template\s*<[^>]*>\s*)?{MODIFIERS}(?:def|class|function\*?|func|fun|fn|'
    rf'struct|enum(?:\s+class)?|trait|interface|type|impl|mod|module|namespace|record|object|sub|proc|union)\s+'
    rf'(?:<[^>]*>\s*)?(?:\([^)]*\)\s*)?(?:alignas\([^)]*\)\s*)?({NAME})')
# const name = (...) => / function            (JS / TS)
ARROW_DEF = re.compile(rf'^(\s*)(?:export\s+)?(?:const|let|var)\s+({NAME})\s*(?::[^=]+)?=\s*(?:async\s+)?'
                       rf'(?:function\b|\([^)]*\)\s*(?::[^=]+)?=>|{NAME}\s*=>)')
# method shorthand ending with {               (JS / TS / C-like classes)
METHOD_DEF = re.compile(rf'^(\s*){MODIFIERS}(?:get\s+|set\s+)?({NAME})\s*(?:<[^>]*>)?\s*\([^;)]*\)\s*'
                        rf'(?::\s*[^{{;=]+)?\{{.*$')
# typed functions: C / C++ / Java / C# / Kotlin; the brace may sit on the next line, or the whole body on this one
TYPED_DEF = re.compile(rf'^(\s*)((?:[\w<>\[\],.?*&:]+\s+)+)[*&]*(?:\w+(?:<[^>]*>)?::)*~?({NAME})\s*\([^;)]*(?:\([^;)]*\)[^;)]*)*\)\s*'
                       rf'(?:const\s*)?(?:noexcept(?:\([^)]*\))?\s*)?(?:override\s*)?(?:final\s*)?'
                       rf'(?:->\s*[\w:<>,\s*&]+?\s*)?(?:throws\s+[\w., ]+)?\s*(?:\{{.*)?$')
VALUE_DEF = re.compile(rf'^(\s*)(?:export\s+)?(?:(?:const|let|var|static|final|readonly|constexpr|inline)\s+)*'
                       rf'({NAME})\s*(?::[^=\n]*)?=(?!=)')
# C/C++ at column 0 with the return type on the line above, constructors, Class::method
BARE_C_DEF = re.compile(rf'^()(?:\w+(?:<[^>]*>)?::)*~?({NAME})\s*\([^;]*\)\s*(?::[^;{{]*)?\{{?\s*$')
# AVR ISR(TIMER1_COMPA_vect) { ... }, Zephyr ISR_DIRECT_DECLARE(name)
ISR_DEF = re.compile(rf'^(\s*)(?:ISR|SIGNAL|INTERRUPT_HANDLER|ISR_DIRECT_DECLARE)\s*\(\s*({NAME})')
MACRO_DEF = re.compile(rf'^\s*#\s*define\s+({NAME})')
# assembly: labels, and .thumb_set / .set / .equ aliases (startup files, vector tables)
ASM_LABEL = re.compile(rf'^(\s*)({NAME}):')
ASM_ALIAS = re.compile(rf'^\s*\.(?:thumb_set|set|equ|weakref)\s+({NAME})\s*,')
# compiler and SDK decorations that sit between the return type and the name
C_NOISE = re.compile(r'__attribute__\s*\(\((?:[^()]|\([^()]*\))*\)\)|__declspec\s*\([^)]*\)|__ISR\s*\([^)]*\)|'
                     r'\[\[[^\]]*\]\]|\bextern\s+"C(?:\+\+)?"|'
                     r'\b__(?:weak|irq|interrupt|naked|inline|forceinline|ramfunc|STATIC_INLINE|INLINE|WEAK|IRQ|'
                     r'NO_RETURN|USED|RAMFUNC|NOINLINE|task|far|near|reentrant|init|exit)\b(?:\s*\(\s*\))?|'
                     r'\b[A-Z][A-Z0-9_]*_ATTR\b|\b(?:RAMFUNC|FORCE_INLINE|STATIC_INLINE|INLINE|NORETURN|WEAK|'
                     r'CODE_SECTION|FAST_FUNC)\b')
KEYWORDS = {'if', 'for', 'while', 'switch', 'catch', 'return', 'else', 'elif', 'with', 'function', 'new',
            'typeof', 'await', 'do', 'try', 'sizeof', 'until', 'unless', 'foreach', 'using', 'lock', 'throw',
            'case', 'goto', 'delete', 'yield', 'in', 'of', 'not', 'and', 'or', 'print', 'echo', 'defined',
            'static_assert', '_Static_assert', 'typedef', 'struct', 'union', 'enum', 'operator', 'decltype',
            'alignof', 'noexcept', 'requires', 'co_await', 'co_return', 'static_cast', 'reinterpret_cast',
            'const_cast', 'dynamic_cast', 'template', 'constexpr', 'assert'}
# suffixes, definition patterns, comment prefixes
LANGUAGES = {
    'python': ({'.py', '.pyw'}, (KEYWORD_DEF,), ('#',)),
    'script': ({'.js', '.mjs', '.cjs', '.jsx', '.ts', '.tsx', '.mts', '.cts', '.vue', '.svelte'},
               (KEYWORD_DEF, ARROW_DEF, METHOD_DEF), ('//', '/*', '* ', '*/')),
    'c_like': ({'.c', '.cc', '.cpp', '.cxx', '.c++', '.h', '.hh', '.hpp', '.hxx', '.ipp', '.tpp', '.inl', '.ixx',
                '.cppm', '.ino', '.pde', '.m', '.mm', '.cu', '.java', '.kt', '.kts', '.scala', '.cs', '.swift',
                '.dart', '.groovy'},
               (ISR_DEF, KEYWORD_DEF, METHOD_DEF, TYPED_DEF, BARE_C_DEF), ('//', '/*', '* ', '*/')),
    'asm': ({'.s', '.asm', '.a51', '.src', '.inc'}, (ASM_LABEL,), (';', '@', '//', '/*', '* ', '#')),
    'other': ({'.go', '.rs', '.rb', '.php', '.lua', '.ex', '.exs', '.sh', '.bash', '.ps1', '.psm1', '.zig',
               '.v', '.sv', '.vhd', '.r', '.jl', '.nim', '.gd'},
              (KEYWORD_DEF,), ('//', '#', '/*', '* ', '--')),
}
CODE_SUFFIXES = set().union(*(s for s, _, _ in LANGUAGES.values()))
C_FAMILY = LANGUAGES['c_like'][0]
COMMENT_START = ('//', '#', '/*', '* ', '*/', '--', '<!--', ';')

SKIP_DIRS = {'.git', '.svn', '.hg', 'node_modules', '__pycache__', '.venv', 'venv', 'env', 'dist', 'build', 'out',
             'target', '.idea', '.vscode', '.pio', '.tox', '.mypy_cache', '.pytest_cache', '.next', '.nuxt',
             'coverage', 'site-packages', 'cmake-build-debug', 'cmake-build-release', 'Debug', 'Release', 'obj',
             'bin', '.gradle', '.dart_tool', 'Pods', 'DerivedData', '.turbo', '.svelte-kit', '.cache',
             'outputs', 'logs', 'tmp', 'temp'}
VENDOR_DIRS = {'Drivers', 'Middlewares', 'third_party', 'third-party', 'thirdparty', 'vendor', 'external', 'extern',
               'CMSIS', 'STM32_HAL', 'hal_driver', 'managed_components', 'esp-idf', 'zephyr', 'Libraries',
               'ThirdParty', 'deps', '_deps', 'SEGGER'}


def language(suffix):
    for key, (suffixes, patterns, comments) in LANGUAGES.items():
        if suffix in suffixes:
            return key, patterns, comments
    return 'other', (KEYWORD_DEF,), LANGUAGES['other'][2]


def indent_of(line):
    expanded = line.expandtabs(4)
    return len(expanded) - len(expanded.lstrip())


def _joined(lines, i, limit=8):
    """A signature split over several lines, joined until its parentheses close."""
    text = lines[i]
    j = i
    while text.count('(') > text.count(')') and ';' not in text and j + 1 < len(lines) and j - i < limit:
        j += 1
        text += ' ' + lines[j].strip()
    return text


def definitions(text, suffix):
    """Every definition line: (line number, indent, name, kind). kind is block or value."""
    return _definitions(text.splitlines(), suffix)


def _definitions(lines, suffix):
    lang, patterns, comments = language(suffix)
    found = []
    in_block_comment = False
    for index, line in enumerate(lines):
        number = index + 1
        stripped = line.strip()
        if in_block_comment:
            if '*/' in stripped:
                in_block_comment = False
            continue
        if lang in ('c_like', 'script') and stripped.startswith('/*') and '*/' not in stripped:
            in_block_comment = True
            continue
        if lang == 'c_like':
            m = MACRO_DEF.match(line)
            if m:
                found.append((number, indent_of(line), m[1], 'value'))
                continue
        if lang == 'asm':
            m = ASM_ALIAS.match(line)
            if m:
                found.append((number, indent_of(line), m[1], 'value'))
                continue
        if not stripped or (stripped.startswith(comments) and not stripped.startswith('#[')):
            continue
        candidate = line
        if lang == 'c_like':
            candidate = C_NOISE.sub(' ', _joined(lines, index))
            candidate = re.sub(r'(?<=\S)  +', ' ', candidate)
        elif lang == 'script':
            candidate = _joined(lines, index)
        for pattern in patterns:
            m = pattern.match(candidate)
            if not m:
                continue
            name = m.group(m.lastindex)
            if pattern is TYPED_DEF and set(m[2].split()) & KEYWORDS:
                continue
            if pattern is ASM_LABEL and (name.startswith('.') or name[0].isdigit()):
                continue
            if name not in KEYWORDS:
                found.append((number, indent_of(line), name, 'block'))
                break
        else:
            m = VALUE_DEF.match(line) if lang != 'asm' else None
            if m and m[2] not in KEYWORDS:
                found.append((number, indent_of(line), m[2], 'value'))
    return found


def word_in(text, name):
    return re.search(rf'(?<![\w$]){re.escape(name)}(?![\w$])', text) is not None


def has_name(path, text, name):
    if path.suffix.lower() in CODE_SUFFIXES:
        return any(n == name for _, _, n, _ in definitions(text, path.suffix.lower()))
    return word_in(text, name)


def spans(text, suffix):
    """Block definitions with the lines they cover: up to the next non-blank line indented no deeper."""
    lines = text.splitlines()
    return _spans(lines, suffix, _definitions(lines, suffix))


def _spans(lines, suffix, found):
    c_like = language(suffix)[0] == 'c_like'
    result = []
    for line_no, indent, name, kind in found:
        if kind != 'block':
            continue
        end = len(lines)
        start = line_no                                      # 0-based index of the line after the definition
        depth = lines[line_no - 1].count('(') - lines[line_no - 1].count(')')
        while depth > 0 and start < len(lines):              # the rest of a signature split over lines
            depth += lines[start].count('(') - lines[start].count(')')
            start += 1
        for later in range(start, len(lines)):
            body = lines[later]
            stripped = body.strip()
            if not stripped or stripped.startswith(COMMENT_START):
                continue                                     # blank, comment, or C preprocessor (#if / #endif)
            if c_like and re.fullmatch(r'\w+\s*:\s*(?://.*)?', stripped) and stripped.split(':')[0] not in ('default',):
                continue                                     # a goto label at column 0 inside a C function
            if c_like and stripped.startswith((':', ',')) and later < start + 6:
                continue                                     # a C++ constructor's initializer list
            if indent_of(body) <= indent and not stripped.startswith((')', ']', '{')):
                # a closing brace at the same depth still belongs to this block
                end = later + 1 if stripped.startswith('}') else later
                break
        result.append((line_no, end, name))
    return result


def enclosing(spans_list, line):
    """Names of the blocks containing this line, innermost last."""
    inside = [(start, name) for start, end, name in spans_list if start <= line <= end]
    return [name for _, name in sorted(inside)]


def body_of(text, suffix, name, qualifier=''):
    """The source lines of a definition (the first one with this name; with a qualifier, one inside it)."""
    return BodyLookup(text.splitlines(), suffix).body_of(name, qualifier)


class BodyLookup:
    """Definition ranges for repeated lookups in one file."""

    def __init__(self, lines, suffix):
        self.lines = lines
        self.blocks = {}
        self.value_lines = {}
        found = _definitions(lines, suffix)
        for line_no, _, name, kind in found:
            if kind != 'block':
                self.value_lines.setdefault(name, line_no)
        for start, end, name in _spans(lines, suffix, found):
            self.blocks.setdefault(name, []).append((start, end))

    def body_of(self, name, qualifier=''):
        candidates = self.blocks.get(name)
        if not candidates:
            # A value definition or a macro occupies just its own line.
            line = self.value_lines.get(name)
            return (self.lines[line - 1:line], line) if line is not None else ([], 0)
        start, end = candidates[0]
        if qualifier and len(candidates) > 1:
            outer = self.blocks.get(qualifier, ())
            start, end = next(((s, e) for s, e in candidates if any(lo <= s <= hi for lo, hi in outer)),
                              (start, end))
        return self.lines[start - 1:end], start


def iter_code_files(root, include_vendor=False, skipped=None, suffixes=None):
    """Code files under root, skipping build output and (unless asked) vendor folders."""
    wanted = suffixes or CODE_SUFFIXES
    root = Path(root)
    for path in sorted(root.rglob('*')):
        try:
            rel_parts = path.relative_to(root).parts
        except ValueError:
            continue
        if any(p in SKIP_DIRS or (p.startswith('.') and p not in ('.', '..', '.claude-plugin')) for p in rel_parts[:-1]):
            continue
        if not path.is_file() or path.suffix.lower() not in wanted:
            continue
        vendor = next((p for p in rel_parts[:-1] if p in VENDOR_DIRS), None)
        if vendor and not include_vendor:
            if skipped is not None:
                skipped[vendor] = skipped.get(vendor, 0) + 1
            continue
        try:
            if path.stat().st_size > 2_000_000:
                continue
        except OSError:
            continue
        yield path


def read(path):
    return Path(path).read_text(encoding='utf-8', errors='replace')
