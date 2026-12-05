"""Language-aware identities. Never substitute a raw file hash for a token hash."""

import ast
import io
import re
import tokenize
from functools import lru_cache
from .context import digest, packed

HASH_VERSION = "token-v1"
DIRECTIVE = re.compile(
    r"^(?:type:\s*|noqa\b|fmt:|pragma\b|pylint:|ruff:|pyright:|mypy:|nosec\b|"
    r"(?:-\*-\s*)?coding[:=]|clang-format\s+(?:on|off)\b|go:|@formatter:(?:on|off)\b)"
    r"|\b(?:NOLINT(?:NEXTLINE|BEGIN|END)?\b|IWYU\s+pragma:)",
    re.I,
)


def hashes(head, body, language):
    return {
        k: digest(packed([HASH_VERSION, language, v]))
        for k, v in [("signature_hash", head), ("body_hash", body)]
    } | {"hash_version": HASH_VERSION}


def python_defs(raw):
    source = raw.decode(tokenize.detect_encoding(io.BytesIO(raw).readline)[0])
    tree = ast.parse(source, type_comments=True)
    directives = [
        (t.start[0], t.string)
        for t in tokenize.generate_tokens(io.StringIO(source).readline)
        if t.type == tokenize.COMMENT and DIRECTIVE.search(t.string.lstrip("# "))
    ]
    result = []

    def visit(parent, scope):
        for node in ast.iter_child_nodes(parent):
            if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                visit(node, scope)
                continue
            name = ".".join((*scope, node.name))
            start = min([node.lineno] + [d.lineno for d in node.decorator_list])
            head = [type(node).__name__]
            for field, value in ast.iter_fields(node):
                if field != "body":
                    head.append(
                        (
                            field,
                            ast.dump(value)
                            if isinstance(value, ast.AST)
                            else [ast.dump(v) for v in value]
                            if isinstance(value, list)
                            else value,
                        )
                    )
            body = [ast.dump(n) for n in node.body]
            for line, comment in directives:
                if start <= line <= node.end_lineno:
                    # Attach the directive to a statement, independently of blank lines.
                    body.append(
                        (sum(n.lineno <= line for n in ast.walk(node) if isinstance(n, ast.stmt)), comment)
                    )
            kind = "class" if isinstance(node, ast.ClassDef) else "function"
            result.append(
                dict(
                    qualified_name=name,
                    kind=kind,
                    language="python",
                    range=dict(start_line=start, end_line=node.end_lineno),
                    evidence="adapter",
                    shape_hash=digest(
                        packed([h for h in head if not isinstance(h, tuple) or h[0] != "name"])
                    ),
                    **hashes(head, body, "python"),
                )
            )
            visit(node, (*scope, node.name))

    visit(tree, ())
    return result


@lru_cache(maxsize=2)
def parser(language):
    from importlib.metadata import version

    pins = {"tree-sitter": "0.25.2", "tree-sitter-c": "0.24.1", "tree-sitter-cpp": "0.23.4"}
    if any(version(k) != pins[k] for k in ("tree-sitter", "tree-sitter-" + language)):
        raise ImportError("Unsupported parser version for token-v1")
    from tree_sitter import Language, Parser
    from importlib import import_module

    return Parser(Language(import_module("tree_sitter_" + language).language()))


def macro_tokens(node, language):
    # Backslash-newline is spliced before preprocessing tokens are identified.
    logical = re.sub(rb"\\\r?\n", b"", node.text)
    wrapper = parser(language).parse(b"void _m(){" + logical + b";}")
    if wrapper.root_node.has_error or b"#" in logical:
        return None
    return c_tokens(wrapper.root_node)


def c_tokens(node):
    if node.type == "comment":
        return (
            [node.type, node.text.hex()]
            if DIRECTIVE.search(node.text.decode(errors="replace").strip("/* "))
            else None
        )
    if not node.children:
        return [node.type, node.text.hex()]
    return [node.type, [t for child in node.children if (t := c_tokens(child)) is not None]]


def c_defs(raw, language):
    result = []

    def visit(node, scope, conditions=()):
        if node.type.startswith(("preproc_if", "preproc_elif", "preproc_else")):
            expr = node.child_by_field_name("condition") or node.child_by_field_name("name")
            conditions = (*conditions, (node.children[0].type, c_tokens(expr) if expr else None))
        if node.type in ("namespace_definition", "class_specifier", "struct_specifier"):
            ident = node.child_by_field_name("name")
            if ident:
                scope = (*scope, ident.text.decode())
        if node.type in ("function_definition", "preproc_def", "preproc_function_def"):
            macro = node.type != "function_definition"
            body = node.child_by_field_name("value" if macro else "body")
            decl = node.child_by_field_name("name" if macro else "declarator")
            while decl and decl.type not in (
                "identifier",
                "field_identifier",
                "qualified_identifier",
                "destructor_name",
                "operator_name",
            ):
                decl = decl.child_by_field_name("declarator")
            if decl and not node.has_error:
                name = decl.text.decode().replace("::", ".")
                head = [
                    *conditions,
                    *(token for c in node.children if c != body and (token := c_tokens(c)) is not None),
                ]
                tokens = macro_tokens(body, language) if macro and body else c_tokens(body) if body else []
                fingerprints = hashes(head, tokens, language) if tokens is not None else {}
                result.append(
                    dict(
                        qualified_name=".".join((*scope, name)),
                        kind="macro" if macro else "function",
                        language=language,
                        evidence="adapter",
                        range=dict(
                            start_line=node.start_point.row + 1,
                            end_line=node.end_point.row + (1 if node.end_point.column else 0),
                        ),
                        **fingerprints,
                    )
                )
            return
        for child in node.named_children:
            visit(child, scope, conditions)

    tree = parser(language).parse(raw)
    visit(tree.root_node, ())
    return result, not tree.root_node.has_error


def definitions(file, raw):
    ext = file.rpartition(".")[-1].lower()
    if ext in ("py", "pyw", "pyi"):
        return python_defs(raw), True
    if ext in ("c", "cpp", "cxx", "hpp", "cc", "h", "hxx"):
        return c_defs(raw, "c" if ext in ("c", "h") else "cpp")
    return [], False
