"""Stands in for the model's side of the wire, and for nothing else.

The installed Codex program is started by Coevon exactly as for a person: same arguments, sandbox, worktree and events.
Its requests end here instead of at a provider, and what "the model" wants done next is read from a script. So no account,
key or network is used, and a run is the same every time. What a real model would answer is not tested.
"""
import http.server
import json
import threading
import time


def text(item):
    return "".join(part.get("text", "") for part in item.get("content") or [] if isinstance(part, dict))


def says(words):
    return {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": words}]}


def runs(command):
    return {"type": "function_call", "name": "exec_command", "arguments": json.dumps({"cmd": command, "yield_time_ms": 20000})}


def patches(patch):
    return {"type": "custom_tool_call", "name": "apply_patch", "input": patch}


class Model:
    """`script(turn)` gives the next item. `turn` has the request's `model`, its `prompt`, the results so far, and a number."""

    def __init__(self, script):
        self.script, self.turns, self.problems, self.lock = script, [], [], threading.Lock()
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                self.send_error(404)

            def do_POST(self):
                body = self.rfile.read(int(self.headers.get("content-length") or 0))
                try:
                    item = outer.answer(json.loads(body))
                except Exception as error:  # a mistake in the script must fail the run, not hang it
                    outer.problems.append(repr(error))
                    return self.send_error(500)
                done = {"id": "resp", "usage": {
                    "input_tokens": 1200, "input_tokens_details": {"cached_tokens": 200}, "output_tokens": 80,
                    "output_tokens_details": {"reasoning_tokens": 0}, "total_tokens": 1280}}
                self.send_response(200)
                self.send_header("content-type", "text/event-stream")
                self.end_headers()
                try:
                    for kind, data in [("response.created", {"response": {"id": "resp"}}),
                                       ("response.output_item.done", {"output_index": 0, "item": item}),
                                       ("response.completed", {"response": done})]:
                        self.wfile.write(f"event: {kind}\ndata: {json.dumps({'type': kind, **data})}\n\n".encode())
                except OSError:
                    pass  # the program was stopped while it waited, which one of the checks does on purpose

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def answer(self, request):
        items = request["input"]
        prompt = "\n".join(text(i) for i in items if i.get("role") == "user")
        results = [i["output"] if isinstance(i["output"], str) else json.dumps(i["output"])
                   for i in items if i.get("type", "").endswith("_call_output")]
        turn = {"model": request["model"], "prompt": prompt, "results": results, "step": len(results), "at": time.time()}
        with self.lock:
            self.turns.append(turn)
            number = len(self.turns)
        item = self.script(turn)
        item["id"] = f"item_{number}"
        if item["type"] != "message":
            item["call_id"] = f"call_{number}"
        return item

    def config(self):
        """Codex's system-wide settings. Coevon ignores the person's own, so only these reach the program it starts."""
        return (f'model_provider = "acceptance"\n\n[model_providers.acceptance]\nname = "Scripted answers"\n'
                f'base_url = "http://127.0.0.1:{self.port}/v1"\nwire_api = "responses"\n'
                "request_max_retries = 0\nstream_max_retries = 0\n")
