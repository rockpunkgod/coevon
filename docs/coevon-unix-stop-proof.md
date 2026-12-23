# Sandbox and stop evidence on macOS and Linux

Automated stages, reviews, required tests, trial runs and boundary tests are no longer refused because of the operating
system. As on Windows, each run first checks the sandbox of this very computer and starts nothing when the check fails.

The check goes through the installed Codex, the way the run itself does (`agents/confinement.rs`):

- Writing in a disposable worktree succeeds only when the run may write. Writing beside it is refused.
- Connecting to a listener that is known to answer is refused.
- Stop ends a helper that detached itself, observed by the file it kept writing to.

A watcher process stands between Coevon and the program (`agents/contained.rs`). A turn ends only when everything the
program started has ended, and everything is killed when the run is stopped or Coevon itself is gone. On Linux the watcher
is the child subreaper. On macOS it finds processes by their responsible process.

The `Agent sandbox` workflow runs this with the real Codex and Claude Code programs on macOS and Linux, offline. It does
not show that a provider answered, and local process exit does not prove that the service stopped or billed nothing.
Claude Proxy Guard exists only for Windows; elsewhere Claude Code uses the computer's own network settings. Antigravity
stays off outside Windows, because no build of it has been checked there.

The rest of this page describes a narrower test that needs no agent program.

## What the offline test demonstrates

Run `cargo test --locked -p archmap-infra --lib agents::tests::unix_stop` on
Linux and macOS. The tests call the same Rust process supervisor used by agent
adapters without invoking an installed provider. A local test executable starts
a helper in its ordinary process group. Both hold independent leases on private
fixture files. The observer sees both leases held before it requests stop and
sees both released after the supervisor returns. The helper has no inherited
stdio, so EOF or a returned cancellation error cannot satisfy the lease
assertions. No account, credentials, network, or repository writes are used.

The cases cover in-memory cancellation during silence, a durable stop or
failed stop read during silence, and refusal to start when a durable stop is
already set or cannot be read. The prelaunch check is an additional guard,
not an atomic guarantee against a concurrent stop; in-flight polling remains
in effect.

## Linux owned-wrapper lifecycle (separate opt-in)

The extra Linux synthetic witness is selected explicitly only by the separate
offline Fedora preview experiment. Ordinary probe invocations remain
unchanged. The reviewed CI host sets the choice and its existing fresh run
nonce in the read-only seed; the ordinary guest user cannot opt in through an
environment variable or a launcher argument. It uses the same filesystem and
network policy and does not install or run a provider.

The already-validated workspace-write wrapper runs one cooperating process
and one ordinary helper. Each opens its own lease and writes only one fixed
size heartbeat in the assigned temporary directory. The observer verifies
both independent locks, refuses an old start binding without signalling
anything, and verifies that both counters keep advancing. It then stops only
its own wrapper via the pidfd of the freshly spawned direct child. A valid
receipt requires the wrapper to be reaped after that signal **and** both
original leases to be released with no further write observed over a bounded
interval. Reaping, EOF or a status message by itself cannot be a pass. The
two witness processes have a timeout backstop later than the observer's
success window; a failure never enables a weaker verification fallback.

The host checks the exact nested schema and each observation against the run
record it created before launching the guest. A missing, partial, misframed
or stale receipt is not a pass even if the probe exits zero. The already
bounded fixture receipt reuses the VM's run nonce; the process start binding,
PIDs and heartbeat files are not published. There is no second
live task in this experiment, so it does **not** prove between-task isolation
or selective stopping of another running task. It also does not prove desktop
StopTask, real provider/process-tree stop, service-side cancellation or
billing. The normal fixture run and its status are unchanged when this
experiment is not requested. The production gate remains closed.

## What still needs native execution evidence

- The **exact packaged launcher and provider**, separately for each supported
  OS, architecture, provider/version and permission mode. Observe allowed
  worktree use and denied out-of-scope writes and unauthorized network through
  the real platform boundary. Treat a missing/unsupported check as blocked.
- **Actual local stop**, on a disposable fixture begun through the intended
  native entry point: record the running task, attempt, stage and start
  identity; show a stale stop is rejected; stop that exact run and confirm
  independent process-exit and no further fixture writes before reporting
  completion. A different task's worktree/run must remain untouched.
- Repeat under silent provider output, timeout and graceful app closure;
  demonstrate cleanup and truthful interruption state without modifying the
  source checkout or delivering a partial acceptance receipt.

A process-group signal is not a filesystem, network, or complete process
containment proof. An in-window “stopped” status is not an exit observation,
and local process exit is not proof of cancellation or billing at the service.
The fixture results alone never enabled execution.
