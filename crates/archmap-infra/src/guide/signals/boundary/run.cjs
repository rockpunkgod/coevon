// This generated suite runs in the disposable checkout. A temporary binding
// there exposes selected module functions without requiring an export.
"use strict";
const { readFileSync, writeSync } = require("node:fs");
const { resolve } = require("node:path");
const { pathToFileURL } = require("node:url");
const { isProxy } = require("node:util").types;
const plan = JSON.parse(readFileSync(process.argv[2], "utf8"));
const encode = JSON.stringify;
function record(test, outcome) {
    writeSync(1, "\n" + plan.marker + encode([test.id, outcome]) + "\n");
}
function value(result) {
    if (result === undefined) return {kind: "undefined"};
    if (result === null || typeof result === "boolean") return {value: result};
    if (typeof result === "number") return Number.isFinite(result) ? {value: result} : {kind: "nonfinite"};
    if (typeof result === "string") return result.length <= 80 && !/[\x00-\x1f]/.test(result) ? {value: result} : {kind: "string"};
    if (typeof result === "bigint") return {kind: "largeInteger"};
    if (isProxy(result)) return {kind: "object"};
    return {kind: Array.isArray(result) ? "array" : "object"};
}
function exception(err) {
    if (err === null || typeof err !== "object" || isProxy(err)) return "throw";
    const prototype = Object.getPrototypeOf(err);
    for (const type of [TypeError, RangeError, SyntaxError, ReferenceError, Error]) {
        if (prototype === type.prototype) return type.name;
    }
    return "throw";
}
async function run() {
    const root = process.cwd();
    for (const target of plan.functions) {
        let fn;
        try {
            await import(pathToFileURL(resolve(root, target.file)).href);
            fn = globalThis[plan.slot][target.index];
            if (typeof fn !== "function") throw new TypeError();
        } catch {
            for (const test of target.cases) record(test, {error:"load"});
            continue;
        }
        for (const test of target.cases) {
            let handle;
            const expired = Symbol();
            try {
                const timeout = new Promise((_, reject) => { handle = setTimeout(() => reject(expired), 1000); });
                const result = await Promise.race([fn(...test.args), timeout]);
                record(test, value(result));
            } catch (err) {
                record(test, err === expired ? {error:"timeout"} : {exception:exception(err)});
            } finally { clearTimeout(handle); }
        }
    }
}
run().catch(() => { process.exitCode = 1; });
