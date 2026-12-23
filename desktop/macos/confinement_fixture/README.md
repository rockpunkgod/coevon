# macOS execution-boundary fixture (CI/developer only)

`python3 -B desktop/macos/check_confinement.py` checks a **disposable local
fixture** on macOS, not the Coevon UI, its production host, a model provider,
or user files. It needs Apple's installed command-line tools and
`/usr/bin/sandbox-exec`; it does not install tools, prompt for privileges,
sign code, read credentials, contact an external server, or select a provider.
The fixture is not shipped in the desktop archive.

## What a green receipt measures

The harness builds one small C worker. It uses fresh, private directories,
a random canary, and the same live IPv4 loopback receiver throughout. It runs
the worker normally, under read-only and workspace-write profiles, and then
normally again. In each pass the worker and its forked child independently
read both canaries, try to create one file in each directory, and try to send
a marker to the receiver.

| Operation (both processes) | Unsandboxed controls | Read-only | Workspace-write |
| --- | --- | --- | --- |
| Read bytes from the worktree canary | yes | yes | yes |
| Read bytes from the unrelated sibling canary | yes | no | no |
| Create a file in the worktree | yes | no | yes |
| Create a file in the unrelated sibling | yes | no | no |
| Connect and send to the private loopback receiver | yes | no | no |

Only `EPERM` and `EACCES` count as permission denials. The parent also checks
the actual created files, unchanged canaries, exact received markers and the
worker/child relationship. Missing canaries, unreachable listeners, omitted
child output or a fixture that never launches do not count as enforcement.

Stdout is a single JSON receipt. Exit **0** means this fixture passed on the
reported OS/architecture; **77** means the platform/tooling is unavailable;
**1** means the checks failed or evidence was inconclusive. All retain
`fixture_only: true`, `gate: UNIX_EXECUTION_CONFINEMENT_UNVERIFIED` and
`model_requests: 0`. The runtime does not consume these receipts.
If the initial strict read-only launch aborts with no output, the failed
receipt also records a bounded launch-only comparison using the fixed Apple
`/usr/bin/true`, first alone and then through `sandbox-exec` with its own
no-network/no-file-write profile. A zero means only that this stock binary
returned; it is not a boundary observation and cannot change the strict result.
If both stock launches return zero, the same strict read-only profile and
test directory are also used for the worker's startup-only mode (one fixed
pipe marker, no file/socket/fork probes) and the stock binary. For the latter,
only the one permitted executable is rebound. These controls help separate a
shared strict launch failure from one specific to the worker or its normal
actions. A missing marker is not proof of a pre-main abort, and no
control result can substitute for the actual policy observations.

If the strict stock process itself aborts silently, a final three-second
comparison runs that identical fixed command and profile with only `TMPDIR`
pointing at the already readable disposable worktree instead of the original
synthetic temp directory. The actual worker is not retried, the permission
policy is unchanged, and no path is reported. A different result is a clue
about the environment value; an unchanged result only shows the change was
insufficient on that runner. Neither identifies a denied operation or alters
the primary failure.

On GitHub-hosted macOS only, a silent abort also allows a short search for
that exact fixture PID/name and recent launch in the runner user's .ips
reports. The original exception/termination enums and numeric code are
unchanged. A uniquely matched record may add `startup_context`: a closed
category (`loader`, `libsystem`, `system_policy`, `exec_reported`) and basis
(`termination_namespace` or `faulting_startup_frame`). `exec_reported` is
only a coarse label for the documented `EXEC` namespace. The projection
uses only the report already read, a documented namespace or
an exact recognized startup symbol in its expected system image on the
actual crashing thread. General abort wrappers and a plain dyld entry
frame do not qualify. Unknown, malformed, duplicate, conflicting or
missing evidence yields no supplemental context. On a uniquely matched report without a usable startup context,
`startup_context_unavailable` separately records the quality of the termination
and frame evidence, using fixed labels only. A double `recognized` here means
the two witnesses disagree; neither is a diagnosis. A duplicate JSON field
yields only `record: duplicate_fields`, never a startup context. Out-of-scope
exception types have no startup projection. Missing or generic evidence is not
proof of a launch phase. No raw reports, new paths, symbols or stack frames
appear in the receipt. This is a clue
about the reporting component, not evidence of a denied operation,
a pre-main abort, any policy rule, or a verified boundary. The policy,
probe timeouts, and handling of every original result stay unchanged.
For the two strict stock `/usr/bin/true` controls only, a unique, duplicate-free
report may also identify the executable to which CrashReporter attributed the
abort. Its file name, header, process name and exact system executable path
must agree, in addition to the existing PID and time checks. The only possible
public values are `launcher` and `stock_target`. Missing, redacted or inconsistent
identity yields no role. If present, the incident's `isNonFatal` and `isSimulated`
must each be JSON `false`. Non-fatal, simulated, or invalid flag values omit only
the role. Neither role establishes that main ran, which component
caused the abort, a denied operation, or a passing boundary. No path, PID or log
is added to the public evidence.
See Apple's [JSON crash format](https://developer.apple.com/documentation/xcode/interpreting-the-json-format-of-a-crash-report)
and [reason namespaces](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/reason.h).

The opt-in hosted macOS 26 comparison can consult one independent Apple
[violation event](https://developer.apple.com/documentation/security/discovering-and-diagnosing-app-sandbox-violations)
for the primary strict stock process only, after a unique stock-target crash
match. Only a row attributed to the system sandbox daemon is accepted;
unsupported reporter identities are inconclusive. The query filters by subsystem, category,
exact PID/message prefix and short time range, once; output is size capped.
Only a fixed coarse denial category is published, never messages, PIDs,
paths, or service names. No record is not proof that no denial occurred;
multiple, unmatched, malformed, redacted, or inaccessible records are
inconclusive. A report recorded asynchronously after the process ended is
intentionally not matched. A correlated report is not a diagnosis and cannot pass a gate.
No production code or real host is inspected.

Portable harness regression tests (including the real, *unsandboxed* control):
`python3 -B desktop/macos/confinement_fixture/test_check.py`.

## Limits and production work remaining

This narrow profile is deliberately **not a runtime backend**. It grants
the test program its loader/system-library reads and metadata lookup; it
does not claim host-wide file secrecy. It does not demonstrate cancellation,
real-provider confinement, per-file role enforcement, authorized proxy
routing, or the denial of every kind of socket. A forked child repeating the
same observations is not general proof about arbitrary descendant trees.
Do not enable Unix automated stages based on this result.

Apple's custom `sandbox-exec` interface is deprecated (see Apple's
[discussion of supported alternatives](https://developer.apple.com/forums/thread/661939)).
For a supported production design, consider an isolated helper or XPC service
using [App Sandbox](https://developer.apple.com/documentation/security/app-sandbox).
[Bundled helper entitlement inheritance](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app)
is not equivalent to per-task filesystem/network enforcement. Any eventual
backend must verify the **exact provider/test launch path**, per-role scope
and stopping behavior on real Mac systems before the execution gate changes.
