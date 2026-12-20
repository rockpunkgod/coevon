// Loaded before the entry script. Only the disposable checkout has instrumented bodies.
const { isProxy, isPromise } = require("node:util").types;
const { writeSync } = require("node:fs");
let order = 0;
const secret = /password|passwd|secret|token|authorization|cookie|api_?key|credential/i;
function sample(value, key = "", depth = 0) {
    if (secret.test(key)) return "<redacted>";
    if (value === undefined) return { "$type": "undefined" };
    if (value === null || typeof value === "boolean") return value;
    if (typeof value === "number") return Number.isFinite(value) ? value : String(value);
    if (typeof value === "bigint") return String(value).slice(0, 80) + "n";
    if (typeof value === "string") return value.length > 80 ? value.slice(0, 80) + "…" : value;
    if (depth >= 2 || typeof value !== "object" || isProxy(value)) return "<object>";
    const out = Object.create(null);
    let count = 0;
    for (const name in value) {
        if (count++ === 6) { out["…"] = "…"; break; }
        const item = Object.getOwnPropertyDescriptor(value, name);
        if (item && "value" in item) out[name.slice(0, 48)] = sample(item.value, name, depth + 1);
    }
    return out;
}
function emit(record) {
    try { writeSync(1, "\nCOEVON_SAMPLE " + JSON.stringify(record) + "\n"); } catch {}
}
globalThis.__coevonProbe = (target, input, invoke, asyncFn, name) => {
    if (order >= 128) return invoke();
    const row = { target, order: ++order, input: sample(input) };
    function done(value) {
        row.output = sample(value, name);
        emit(row);
        return value;
    }
    function fail(error) {
        row.exception = "throw";
        emit(row);
        throw error;
    }
    let result;
    try { result = invoke(); } catch (error) { return fail(error); }
    if (asyncFn && isPromise(result)) return result.then(done, fail);
    return done(result);
};
process.on("exit", () => writeSync(1, "\nCOEVON_END " + (128 - order) + "\n"));
process.argv[1] = require("node:path").resolve(process.argv[1]);
require("node:module").runMain();
