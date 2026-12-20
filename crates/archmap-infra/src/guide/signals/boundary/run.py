"""Host-generated boundary suite. Only the disposable checkout contains this file."""
import asyncio
import importlib.util
import inspect
import json
import math
import os
from pathlib import Path
import re
import sys

root = Path.cwd()
plan = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
write = os.write
dumps = json.dumps
prefix = plan["marker"]
loaded = {}
sys.path.insert(0, str(root))


def record(case, outcome):
    line = dumps([case["id"], outcome], ensure_ascii=True)
    write(1, ("\n" + prefix + line + "\n").encode("ascii"))


def load(file):
    if file in loaded:
        return loaded[file]
    path = root / file
    parent = path.parent
    while (parent / "__init__.py").is_file() and parent != root:
        parent = parent.parent
    sys.path[:0] = [str(parent), str(path.parent)]
    key = ".".join(path.relative_to(parent).with_suffix("").parts)
    if key in sys.modules:
        module = sys.modules[key]
        if Path(getattr(module, "__file__", "")).resolve() != path.resolve():
            raise ImportError()
    else:
        spec = importlib.util.spec_from_file_location(key, path)
        module = importlib.util.module_from_spec(spec)
        sys.modules[key] = module
        try:
            spec.loader.exec_module(module)
        except BaseException:
            sys.modules.pop(key, None)
            raise
    loaded[file] = module
    return module


def value(result):
    if result is None or type(result) is bool:
        return {"value": result}
    if type(result) is int:
        if -(1 << 63) <= result < (1 << 64):
            return {"value": result}
        return {"kind": "largeInteger"}
    if type(result) is float:
        return {"value": result} if math.isfinite(result) else {"kind": "nonfinite"}
    if type(result) is str:
        return {"value": result} if len(result) <= 80 and result.isprintable() else {"kind": "string"}
    if type(result) in (tuple, list):
        return {"kind": "array"}
    return {"kind": "object"}


async def resolve(result):
    return await asyncio.wait_for(result, timeout=1)


for target in plan["functions"]:
    try:
        function = vars(load(target["file"]))[target["symbol"]]
        definition = inspect.unwrap(function)
        if (not inspect.isfunction(definition)
                or inspect.isgeneratorfunction(definition)
                or inspect.isasyncgenfunction(definition)
                or Path(definition.__code__.co_filename).resolve() != (root / target["file"]).resolve()
                or definition.__code__.co_firstlineno != target["line"]):
            raise TypeError()
    except BaseException:
        for case in target["cases"]:
            record(case, {"error": "load"})
        continue
    for case in target["cases"]:
        try:
            result = function(*case["args"])
            if inspect.isawaitable(result):
                result = asyncio.run(resolve(result))
            outcome = value(result)
        except (asyncio.TimeoutError, TimeoutError):
            outcome = {"error": "timeout"}
        except BaseException as exc:
            name = type(exc).__name__
            outcome = {"exception": name if re.fullmatch(r"[\w]{1,64}", name) else "Exception"}
        record(case, outcome)
