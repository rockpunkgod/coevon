# Disposable macOS App Sandbox / XPC fixture

Opt-in diagnostic only. **Run only on a disposable non-root macOS account** on a
standard Intel or Apple Silicon Mac running macOS 15 or later, with Apple's command-line tools already
selected. Do not run it on a machine with user files or credentials available
to the test account. It does not require a production signing identity,
install anything, enable permissions, weaken a sandbox, or send traffic to an
external endpoint.

    python3 -I -B desktop/macos/xpc_fixture/check.py --disposable-mac

The checker builds a fresh background app and embedded private XPC service,
using two distinct run-specific bundle identifiers and Apple-supported local
ad-hoc signing. It verifies both signed entitlements (host: none; service:
exactly App Sandbox), calls the particular packaged app via Launch Services,
and pins the exact signed service's identifier and CodeDirectory hash on the
native XPC connection before activation. This is a one-way requirement from
the fixture host to this one signed service. An intentionally wrong pin must
yield the OS's specific code-signing requirement error without sending a file
descriptor. A correct no-descriptor handshake must then reply on a new pinned
connection. Before transferring the descriptor, the host checks the replying
process's executable path; the data reply must still have the same exact PID,
peer and path. There is no unsigned, unpinned or unsandboxed fallback. Local
ad-hoc signatures are not Developer ID signatures and provide no distribution
or notarization evidence.

The run directory is freshly allocated directly under the test account's
home, not in the service container or a shared folder. Its path, a run nonce,
one canary's inode/device and one listener port are compiled into the two
test binaries. Beyond the handshake, the service accepts one exact
two-field request with a typed, fixed-length run nonce and the pre-opened
read-only file descriptor. It must refuse extra keys, an incorrectly typed or
short nonce, and an incorrectly typed descriptor. It cannot accept paths,
commands, credentials, model inputs, ports or network targets from the
request. The native process and the external checker require:

- Before and after: the ordinary test account can read the two existing
  synthetic canaries, create/delete its control file, and send the nonce to
  its IPv4 loopback listener.
- The separate signed service can read the exact supplied file descriptor
  and write/read/delete its own private temporary file. The supplied FD is
  read-only (EBADF on attempted write); this is a descriptor property,
  not a claim of filesystem enforcement.
- While the duplicated file descriptor is still live, direct access to the
  file's ungranted path, reading the sibling, creating a sibling file and
  connecting to that IPv4 loopback listener are denied by
  the operating system (EPERM or EACCES). Missing files and an unreachable
  listener cannot count as denial. The outer checker independently requires no
  created file, no connection, and unchanged canaries and binary digests.

Results are a bounded JSON receipt. Exit 0 means only the synthetic one-process
fixture passed on the identified Mac image; 77 means a native prerequisite is
missing; 1 means no valid evidence. An ad-hoc signing/launch/identity error,
an unsupported peer signing requirement, or a generic disconnect during the
wrong-pin test is not success. This runner isn't a proof of all possible file access or networking
(default App Sandbox access exists), native access to a genuine worktree or
safe support for arbitrary model-provider programs. It does not prove
per-task directory separation, descendant or cancellation behavior, proxy
routing, host isolation against arbitrary code, or external model calls. New
app/service identifiers can leave ordinary system-managed app registrations
or an empty sandbox container in the disposable account; the test does not
touch global settings or try to remove any existing containers.

Every receipt is fixture-only and keeps UNIX_EXECUTION_CONFINEMENT_UNVERIFIED,
model_requests: 0 and provider_execution_verified: false. No production
code consumes it. A native preview check must be explicitly authorized; do not
add it to a packaging or release gate as if it verified real providers.

## Opt-in synthetic task lifecycle

On the same disposable macOS 15+ setup, a separate fixture mode reuses the
same signed app/service, strict pin-and-handshake checks, exact read-only FD
and sandbox controls:

    python3 -I -B desktop/macos/xpc_fixture/check.py --disposable-mac --lifecycle

This is not the default probe and has a distinct evidence schema. The native
preview job opts in only when the exact pushed HEAD commit changes its workflow
file on the designated preview branch. It collects only this synthetic receipt
on native macOS 15 arm64 and Intel runners and does not upload or release anything. On the verified connection, the service accepts
only fixed Begin, Stop and Finish requests with exact types, shapes, the run
nonce and one of two distinct attempt nonces. Begin acquires just one
duplicate of the same read-only canary FD, verifies the first 16 bytes and
returns Running. It holds that FD read-only until a later request; it has four
fixed tests of the original named paths/loopback while the FD is live.

1. Attempt 1 is actively holding that FD and has done its first read. A
   malformed control is refused. A valid explicit Stop closes the FD without
   consuming the next chunk, checks that the descriptor is closed, and
   terminates the attempt before sending Stopped; completed count is still
   zero. A repeat Stop and a late Finish are refused.
2. Attempt 2 starts with its own nonce and another duplicate of the canary.
   Stop and Finish from attempt 1 cannot change it. Valid Finish reads the
   remaining 16 bytes, closes the FD before replying and returns one result.
   A repeat Finish is refused.

All transitions are serialized. A missing reply, timeout, incorrect signature
or disconnect does not count as a Stop or a completion. A fixture process
may remain alive until the connection closes; this stops only a cooperative,
two-step synthetic operation at its defined boundary. It does not interrupt an
in-flight syscall, stop arbitrary processes/descendants, run a provider,
write into a worktree, or test product dispatch, review or packaging. The
outer checker verifies both signed binaries, file canaries, lack of unexpected
writes or loopback connections, and only emits exact bounded observations
without native PIDs, paths or nonces. The old fixture and product gate remain
unchanged.

## Opt-in signed owned child (prototype only)

    python3 -I -B desktop/macos/xpc_fixture/check.py --disposable-mac --owned-child

Use only a disposable native macOS 15+ account. The separate owned-child
preview job is opt-in only: it requires a change to its own workflow file in
the exact HEAD commit on the trusted preview branch. Neither shipping, desktop
package validation nor the original XPC lifecycle workflow consumes its receipt.
It retains the pinned service handshake and lifecycle checks, but it does not
use the lifecycle receipt as proof of process exit.

- A fixed native canary binary is signed and embedded in the XPC service
  before the service and app are signed. The helper has only the App Sandbox
  and App Sandbox Inheritance entitlements; its signed identity and bytes are
  checked. The service passes the fixed command/evidence pipes and the one exact
  read-only canary FD. No executable, signal target, path, choice of arguments,
  content or network target comes from an XPC request.
- The owned child actually reads the first 16 bytes and reports two fixed
  progress bytes only through the private pipe. It repeats the existing
  read-only FD, named/sibling denial and loopback checks from inside the child.
  The host independently checks child path, parent, UID and process start time
  and synchronously registers a Darwin process-exit observation while it is live.
- The service accepts the same fresh exact Stop and only signals the direct
  child it owns. It must reap that child as SIGTERM and see its pipe reach EOF
  with no further bytes before its Stop reply. The independent host needs a
  real NOTE_EXIT for the pre-registered child. A timeout, disconnect,
  already exited/same process, pipe EOF alone or an ACK alone is not enough.
- A second attempt starts a distinct owned child, rejects late control from
  the first round and independently observes its normal exit after one
  allowed Finish marker. The outer checker requires both original canaries
  and all three signed binaries unchanged, no forbidden file and no leak to
  the live private IPv4 loopback receiver.

These are separate prototype observations, not evidence of arbitrary
descendants, provider/network policy, real-worktree behavior, or distribution
signing. Apple App Sandbox inheritance only conveys static rights; it does not
establish a task-specific read-only/writable directory boundary. This mode sets
per_task_workspace_scope_verified to false and leaves the old Seatbelt
matrix, package gate and production authorization unchanged. It emits
no raw process identity, path, PIDs or nonces. Apple documents signed helpers
in sandboxed apps; this nested XPC layout still needs native signature and
launch evidence on the two architectures. An unsupported check or
signing/launch error remains non-green.

## Opt-in fixed two-file capability (prototype only)

    python3 -I -B desktop/macos/xpc_fixture/check.py --disposable-mac --scoped-files

This mode retains the signed XPC pin, existing sandbox controls, and the
owned-child activity and independent exit checks. It has a separate receipt
and is **not** selected by either existing preview workflow. It requires local
Git and prepares a fresh synthetic repository plus two actual linked Git
worktrees in the disposable test home. No user checkout or remote is involved.

- On each round, only a pre-opened material FD (O_RDONLY) and a pre-existing
  output file FD (O_WRONLY) are offered to the fixed signed child. The
  broker and child bind both to the prescribed device/inode, mode, file type,
  owner, single link and lengths for that round. Only the fixed control/evidence
  pipes are inherited besides the two files. The second FD is present only in
  Begin; cross-round pairs, swapped modes, unexpected keys, malformed
  descriptors and attempts to attach it on Stop must be refused. The
  negative requests use only those same two disposable pairs and do not
  launch another child.
- The child reads real material, verifies that writing the material and
  reading the output fail with EBADF, and measures EACCES/EPERM for read and
  write opens by name of existing files in **both** worktrees and the
  synthetic repo index with the descriptors live. The ordinary fixture
  account verifies that those exact names are accessible outside the
  sandbox. Refused named writes never create or truncate. The existing
  positive and negative IPv4 loopback controls still apply.
- Both children must actually write their own different fixed marker via the
  assigned FD before the positive progress signal. The host independently
  reads both original output inodes after the refusal cases, before and
  after stopping A, and both before and after B finishes. A stray early
  write cannot be hidden by the later round. The outer checker verifies exact changed bytes
  at only those two output inodes; material, neighbors, modes, original
  Git HEADs, refs, indexes, and worktree registration stay unchanged.

Passing means only individual-file descriptor behavior in the fixed signed
fixture. Two sequential child attempts do not establish isolated worktree
**directory** scopes, no access to other paths, an arbitrary process tree,
dynamic providers, product dispatch, or release readiness. The host sending a
descriptor is not an OS grant of a named path or the whole worktree; a child
descriptor is not revoked merely by closing the broker's copy. If native
writes, entry, identity, either watchdog/exit proof or any named negative
control fail, the result stays non-green. Do not change entitlements, grant
directories, or switch to an unsandboxed worker to get a pass.
`per_task_workspace_scope_verified` and `provider_execution_verified` stay
false; the production and legacy Seatbelt gates stay unchanged.

Portable checks (including the C state transition/FD test when a compiler is
available; they don't run the Darwin XPC service):

    python3 -I -B desktop/macos/xpc_fixture/test_check.py
    python3 -I -B desktop/macos/xpc_fixture/test_workflow_receipt.py
    python3 -I -B desktop/macos/xpc_fixture/test_owned_child.py
    python3 -I -B desktop/macos/xpc_fixture/test_owned_child_preview.py
    python3 -I -B desktop/macos/xpc_fixture/test_scoped_files.py
    python3 -I -B desktop/macos/xpc_fixture/test_scoped_files_preview.py

The second command exercises the original workflow receipt verifier. The third
runs real local direct-child/pipe checks, including rejection of natural exit,
unexpected output and Stop timeout with bounded cleanup. The last exercises
the separate owned-child receipt gate. The additional scoped-file test
checks actual local descriptor modes and Git oracles; it supplies no Apple
isolation evidence. None substitutes for the signed native XPC or App Sandbox runs.

Apple references:
[Creating XPC services](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html),
[App Sandbox entitlements](https://developer.apple.com/documentation/xcode/configuring-the-macos-app-sandbox),
[XPC peer code-signing requirements](https://developer.apple.com/documentation/xpc/xpc_connection_set_peer_code_signing_requirement(_:_:)),
[Code signing requirement syntax](https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/RequirementLang/RequirementLang.html),
[XPC file descriptor transfer](https://developer.apple.com/documentation/xpc/xpc_dictionary_set_fd(_:_:_:)),
[Sandboxed temporary directory](https://developer.apple.com/documentation/foundation/url/temporarydirectory),
[XPC activity transactions](https://developer.apple.com/documentation/xpc/xpc_transaction_begin()),
[XPC connection cancellation](https://developer.apple.com/documentation/xpc/xpc_connection_cancel(_:)),
[Signed sandbox helper](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app),
[Static App Sandbox inheritance](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html),
[Independent process-event monitoring](https://developer.apple.com/documentation/corefoundation/cffiledescriptor).
