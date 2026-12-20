# Native synthetic manual proposal

This candidate joins a fixed signed XPC producer to the same offline broker
admission, preview and terminal confirmation in ../fixture.py. It changes
no workflow, legacy Seatbelt check, AppKit package, release or provider gate.
There is no native run or signature evidence for this candidate yet.

Portable checks (no signing or network):

    python3 -I -B desktop/macos/proposal_broker_fixture/native/test_native.py -v
    python3 -I -B desktop/macos/proposal_broker_fixture/test_fixture.py -v

For a separately authorized native experiment, run the following on each
disposable non-root macOS 15 architecture (Intel and Apple Silicon), with
preinstalled native Python 3.12+ and Apple tooling:

    python3 -I -B desktop/macos/proposal_broker_fixture/native/check.py --disposable-mac --manual-proposal

The validator check_evidence.py takes the bounded JSON file, observed exit
code, expected architecture and expected macOS version. Wrong fields or
types, duplicate fields, older receipts, incomplete observations and process
exits 1 or 77 never pass. Non-native Linux/other targets are unsupported
before a fixture is seeded. Only temporary, single-slice, ad-hoc signed
fixture binaries are involved (the OS may create an empty container in the
disposable account). No purchase, production credentials or install. Native Git seeding and
the independent oracle use the same preflighted /usr/bin/git under a
clean /usr/bin:/bin PATH, not the invoking account's PATH lookup.

## Exact boundaries

- The host verifies the nested App Sandbox service and exact packaged
  identity, then checks the runtime identity on a successful no-FD Hello.
  A deliberately wrong pin must receive the OS's explicit code-signing
  error and sends only no-FD Hello. The rule validates **received** messages;
  neither this nor a prior valid reply guarantees **outgoing FD
  confidentiality**. See
  [Apple DTS](https://developer.apple.com/forums/thread/837286) and
  [XPC peer requirements](https://developer.apple.com/documentation/xpc/xpc_connection_set_peer_requirement).
  Only public synthetic data enters the service, never real materials,
  credentials, original paths or Git metadata. Unknown interruption,
  timeout, or missing proof before terminal completion aborts admission;
  do not reconnect for that result, resend an old FD, or substitute the
  standalone Python producer.
- For each owned frozen copy the host closes its writer, records exact
  identity, and passes only one bounded read-only file. Copies are filled
  after final signing. The fixed format, expected old target and A/B marker
  classes are predeclared fixture literals; **only the fresh per-slot
  witness** is never compiled in or placed in arguments, environment, or
  the XPC request. This proves a real bounded read of these fixed synthetic
  bytes, not arbitrary-data production. The producer receives no
  original task path, directory FD, writable/output FD, external bookmark,
  provider or commands. Even negative controls never send a writable or
  directory FD; they use malformed no-FD fields or a different harmless
  read-only inode. The copy is protected by the closed fixture assumptions,
  not claimed immutable against other same-user writers.
- The native service measures real Begin read and closes its duplicate
  before typed Stop with no proposal or typed Finish with a bounded result.
  Wrong nonce, stale slot, wrong descriptor and repeated controls cannot
  act on the current run. Actual A/B source witnesses differ despite equal
  old target bytes and basename; B cannot arm A/B writing. FD closure
  applies only to this descriptor, not every FD, memory or process-tree
  termination. For the API contracts see
  [Apple's descriptor ownership](https://developer.apple.com/documentation/xpc/xpc_dictionary_dup_fd(_:_:).md)
  and [transaction lifetime](https://developer.apple.com/documentation/xpc/xpc_transaction_begin().md).
- The exact client bridge emits a guarded bounded private receipt; the
  service only replies in memory. The trusted orchestrator matches
  slot/session/witness to the frozen snapshot and does not reconstruct new
  proposal bytes with a local stub. The same broker consumes actual native
  data and the test PTY uses the same separate terminal confirmation.
  This is simulated consent, not verification of a human's identity or a
  real AppKit UI approval.
- The independent Git/working-tree observer checks no changes before
  approval and after every rejection (including cancel, return A→B→A,
  modified original, expiry and repeat use). A distinct, genuine native-fed
  preview exercises expiry with a private deterministic offset of the
  synthetic broker's monotonic clock; only this fixture uses that offset.
  Native RPC/terminal watchdogs remain in real time. The test does not
  conflate the PTY timeout with preview expiry. A test-actor's explicit
  stale stimulus is checked from its own baseline. Exactly one final A file may be
  replaced; B, the Git refs/index/worktree registration, unassigned files
  and external map must stay unchanged, with no staging or commit.

Normalized output contains no paths, PID, nonce, raw frozen material/witness
or proposal. Per-task OS workspace confinement, outgoing FD confidentiality
and provider execution remain false; model requests remain zero and the
old Unix gate remains in force.

A failed hosted validation remains red. For exit 1 the validator may print a
fixed enum for the last entered native check, or the existing exact one-byte
bridge marker if available. It is a triage stage, not a root cause, proof of
protection, or evidence of passing any later check. Malformed receipts,
unsupported native runs (77), and other exits never emit a positive result.
No raw compiler/process output, paths, exception text or bridge data appear in
the failure projection; the compiler's existing bounded private summary stays
private. A signed-host launch failure with no recognized existing bridge marker
adds only the fixed opener outcome (spawn error, nonzero exit, signal, or
timeout) and the known experiment group. Spawn error denotes an OS error
from invoking the opener, not proof the app never ran. A group name is not a
device, slot identity, cause, signal number, or proof the app entered main. Group
`stop-and-independent-b` includes both stopped A and separately completed B
controls. The group-four nonzero-opener case may also report an exact
private fixture-main-entry observation. The disposable signed host writes one
best-effort, exclusive marker in the existing owned temporary directory after
validating its arguments and before starting the XPC client. The harness checks
freshness, owner, type, mode, links and the fixed launch witness only on this
already-failed path, after giving an existing valid failure marker precedence.
An unobserved marker never proves that main did not run, nor does an observed
marker prove a peer, scope, consent, or successful launch lifecycle. This
relies on the same private fixture custody, not a hostile same-user attestation.
No witness, path, process output or identifier is emitted. The marker is
removed with the same temporary directory; a marker error cannot prevent the
host from completing or change any positive receipt check. The same closed
positive receipt is still required for success.

Only when the one-shot opener exits nonzero and no recognized bridge fault
takes precedence, the harness also inspects the group's existing private
bridge file once. It reports only whether a full receipt matched the current
run, group, slot, attempt, witness and frozen proposal at that instant.
Unobserved covers absence, incomplete writes, unreadable or invalid data;
it does not prove the host never ran. A match is not proof of normal exit,
post-launch checks, consent or broker completion. Neither outcome permits
a retry or use of the proposal; the invocation remains failed. No raw receipt,
paths, timings, nonces or process output are exported.
