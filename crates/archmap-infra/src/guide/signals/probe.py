"""Injected with python -I -B -c in the disposable checkout only."""
import dis
import json
import math
import os
import re
import runpy
import sys
import threading

entry, targets = json.loads(sys.argv[1])
root = os.getcwd()
targets = {(os.path.normcase(os.path.abspath(t["file"])), t["symbol"], t["line"]): i
           for i, t in enumerate(targets)}
active = {}
remaining = 128
serial = 0
private = re.compile(r"password|passwd|secret|token|authorization|cookie|api_?key|credential", re.I)


def sample(v, name="", depth=0):
    # Do not call project-defined repr, property getters or iterators.
    if private.search(name):
        return "<redacted>"
    if v is None or type(v) is bool:
        return v
    if type(v) is int:
        return v if v.bit_length() <= 128 else "<large integer>"
    if type(v) is float:
        return v if math.isfinite(v) else str(v)
    if type(v) is str:
        return v[:80] + ("…" if len(v) > 80 else "")
    if depth < 2:
        if type(v) is dict:
            result = {}
            for i, (key, item) in enumerate(v.items()):
                if i == 6:
                    result["…"] = "…"
                    break
                if type(key) is str:
                    result[key[:48]] = sample(item, key, depth + 1)
            return result
        if type(v) in (tuple, list):
            return [sample(item, name, depth + 1) for item in v[:6]] + (["…"] if len(v) > 6 else [])
    return "<object>"


def local(frame, event, arg):
    rec = active[id(frame)]
    if event == "exception":
        rec["exception"] = arg[0].__name__
    elif event == "return":
        # sys.settrace also reports coroutine suspension as a return. Keep
        # the original arguments until the actual return or unwind.
        opcode = dis.opname[frame.f_code.co_code[frame.f_lasti]]
        # CPython 3.13 may already point at the following RESUME.
        if opcode in ("YIELD_VALUE", "YIELD_FROM", "RESUME"):
            return local
        active.pop(id(frame))
        if opcode.startswith("RETURN_"):
            rec.pop("exception", None)
        if "exception" not in rec:
            rec["output"] = sample(arg, frame.f_code.co_name)
        print("\nCOEVON_SAMPLE " + json.dumps(rec, ensure_ascii=True), flush=True)
    return local


names = {k[1] for k in targets}


def watch(frame, event, arg):
    global remaining, serial
    code = frame.f_code
    if id(frame) in active:
        return local
    if event != "call" or remaining <= 0 or code.co_name not in names:
        return None
    key = (os.path.normcase(os.path.abspath(code.co_filename)), code.co_name, code.co_firstlineno)
    if key not in targets:
        return None
    remaining -= 1
    serial += 1
    count = code.co_argcount + code.co_kwonlyargcount + bool(code.co_flags & 4) + bool(code.co_flags & 8)
    values = frame.f_locals
    active[id(frame)] = dict(target=targets[key], order=serial, input={
        k: sample(values[k], k) for k in code.co_varnames[:min(count, 12)] if k in values
    })
    return local


sys.argv = [entry]
sys.path[:0] = [os.path.dirname(os.path.abspath(entry)), root]
threading.settrace(watch)
sys.settrace(watch)
try:
    runpy.run_path(entry, run_name="__main__")
finally:
    sys.settrace(None)
    threading.settrace(None)
    print("\nCOEVON_END " + str(remaining), flush=True)
