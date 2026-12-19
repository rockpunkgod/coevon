# Unix stop evidence for the native preview

The Unix desktop preview does not launch an automated stage, independent
provider review, or external test. The host still returns
`UNIX_EXECUTION_CONFINEMENT_UNVERIFIED`. A green offline test below does not
change that decision.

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
Do not enable Unix execution from the fixture results alone.
