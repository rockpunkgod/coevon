# Native desktop parity: macOS and Linux

WinUI 3 is the behavioral reference. This document covers the native Unix workbench and its separate acceptance gates. A Unix CLI or browser bundle does not count as desktop delivery.

## Architecture

- macOS uses AppKit; Linux uses system GTK controls. The first Linux client uses the system GTK
  introspection bindings for fast integration; final packaging and distro support remain open.
- Both clients speak the same versioned stdio protocol as WinUI. They launch the matching
  coevon-host, which owns state, Git operations and decisions. No local HTTP server or webview.
- The initial slice opens a real map, refreshes the task board and shows task round, status,
  worktree, base, requirements and available change preview. The dispatch preview renders the
  host's plan, blockers and preflight result. It forwards an explicit review revision only after
  a successful preflight and user confirmation. Native editors send one revision-bound role setting,
  file permission, stage dependency or required test at a time. The host rejects stale edits and
  binds a passed check to the reviewed revision.
- The native task panels show stage delivery notes/files and recent activity. Manual stage review
  requires the loaded, untruncated changes, explicit acknowledgment, a verdict and basis for each
  item, and the exact host task/round/content stamp. Stop targets the currently selected running
  stage and its start timestamp; it does not reset the worktree.
- The task panel can read recorded required tests without running their commands. Stage start
  and independent review identify the exact task, round, next action and stage. Current Unix
  hosts report disabled execution and reject these operations before creating a worker.
  This is not a verified Unix execution backend.
- The acceptance preview reads the current task's evidence and requires a non-empty reason for
  each item the host permits a human to waive. Both clients check the selected task, round,
  acceptance stamp and evidence again after the dialog. The host then revalidates the request
  before preparing a read-only integration preview.
- A separate snapshot confirmation shows the round-bound branch, base, file list and exact digest.
  A non-empty note is required, and updating an external map requires an unchecked-by-default
  confirmation of its displayed path and complete diff. Missing or truncated evidence blocks
  confirmation. Closing or discarding a preview does not run an integration.
- Full parity still requires an isolated Unix agent and test backend, native end-to-end proof,
  and operator acceptance on the supported desktops. Both clients already let the user edit
  run limits; editing a limit invalidates the previous permission check.
- The macOS app embeds its host in Contents/Helpers. The Linux development entry point
  requires an explicit absolute executable path. Never start a host from an untrusted project.

The write lease still requires exclusive acquisition on a stable inode. The Unix change explicitly
releases it when its owner drops the guard, so briefly inherited descriptors cannot delay the next
writer unnecessarily. Reject a second writer while any guard owns the lock.

## Release gate (not yet fulfilled)

| Slice | Required native evidence |
| --- | --- |
| Project workspace | AppKit/GTK visible windows, keyboard operation, DPI/scaling and spaced/non-ASCII paths. Map and task worktrees displayed through the real host. |
| Dispatch and terminal review | Exact files, graph scope, roles, dependencies and required tests. Confirm only the host's current revision. Refuse dirty or changed baselines, stale selection, conflicting scope and replaced reviews without moving original HEAD. |
| Provider and tests | Verify platform-specific file confinement and authorizations with disposable fixtures. No write outside scope or unapproved network. Keep an unverified capability off. The current guarded strict executor is Windows-only. |
| Multiple worktrees | Two real isolated Git worktrees; conflict rules, stage order, resume, cancel and one writer per worktree under concurrency. |
| Strict acceptance and integration | Refuse missing/stale evidence and mismatched receipts. Require the exact reviewed snapshot, target and commit message; confirm original external map separately; cancel must not move HEAD. |
| Packaging | Run bundled windows on Apple Silicon, Intel and supported Linux desktops on x64 and ARM64; build-only status is insufficient. No signing or publishing from the CI-only branch. |

Follow the existing Windows desktop criteria in [migration/ACCEPTANCE.md](../migration/ACCEPTANCE.md).

## Reading the CI evidence

These are separate checks, not interchangeable meanings of “passed”. For the
candidate under review, use the runs for **its exact commit SHA**. An earlier
green run, a compile, a headless host test or an uploaded archive is not proof
that a later native window passed.

| Check | What a passing result establishes | What it does not establish |
| --- | --- | --- |
| Windows `CI` → WinUI 3 Desktop | The x64 WinUI client builds. The Rust job separately exercises the host contract. | A Windows GUI, installed app or real provider ran in that workflow. See the [Windows evidence](../migration/ACCEPTANCE.md) for separate operator runs. |
| Native preview → package and protocol, all six runners | The archive and unpacked file hashes pass. The protocol suite drives the release `coevon-host` selected from that unpacked bundle, with the bundled reader. It tests revision, selected worktree, evidence and explicit confirmation through real Git and host requests. | That the UI exposes each host operation correctly, or any model ran. |
| Native preview → Linux GTK | The archive launcher maps a window. Real GTK controls exercise selection across distinct worktrees, read-only test evidence, refused stale acceptance, manual review, cancel/discard and a separately confirmed merge into a disposable repository. | Physical desktop integration, Wayland/assistive-technology coverage or in-app automated workers. |
| Native preview → macOS AppKit | The first smoke opens the packaged app, reviews only selected items, then cancels without changing Git. The separate workflow smoke must drive the packaged app on each architecture and demonstrate the worktree/review/integration path; the first smoke alone is not sufficient. | Developer ID/notarization, physical-mac accessibility or general end-to-end provider support. |

The macOS and Linux workflow fixtures seed delivery/test evidence offline.
Always distinguish **reading evidence** from **running a required command**, and
**a reviewed human merge in a disposable repo** from **publishing a release**.
A fixture result cannot arm the Unix provider or independently authorize network
access. The host must still refuse automated implementation/review and external
test execution without the necessary production guarantees.

Each successful preview artifact also includes a separate
`confinement-<platform>.json` diagnostic (not part of the runtime archive).
Exit 0 plus `verified` applies **only to the disposable probe**; exit 77 plus
`unsupported` is **not verified**, even if the UI job passes. macOS and
Ubuntu 26.04 require a verified probe to upload a runnable preview; only the two
Ubuntu 24.04 jobs may upload a compatibility preview with a valid `unsupported`
receipt. The raw report and stderr stay in the runner's private temporary
directory, not in the job log or artifacts. The log and diagnostics contain a
bounded public projection of observations. A failed, malformed or inconsistent
report fails the job. When available, a separate diagnostics-only artifact
retains the projection or a fixed invalid-receipt record, without publishing
the desktop package. If required public evidence cannot be published, the package
is blocked separately from the probe's verdict. Neither a successful probe nor a green UI build certifies that
an installed provider or its descendants can safely execute or be stopped.

## macOS: what the authorization boundary must prove

For Intel and Apple Silicon, keep the native window, a fixed signed helper, and
an arbitrary provider as **three different capabilities**. The macOS UI can
review a host-owned task without authorizing execution. Apple documents a
supported primitive for several steps below; that does not make the combined
production backend verified.

| Decision | Supported building block | What is still blocked |
| --- | --- | --- |
| Open a project; approve a change | AppKit's system file chooser can grant the selected item to the requesting app. The host binds a proposed file list to the current map, task, round and review. | A selected **directory** can grant its subtree recursively. A project selection, bookmark, or service entitlement is not permission to edit every file in a feature, run a tool, or forward the directory to a worker. |
| Separate a worker from the host | An embedded XPC service can have its own signed App Sandbox entitlements. A read-only descriptor for a fixed synthetic input and a typed reply are narrower than a directory grant. | The service has a writable container of its own. Its identity is not a new OS storage boundary for each task. Do not claim cross-worktree or independent-review confidentiality from different task IDs, nonces or one clean VM. |
| Authorize an IPC operation | A signing requirement checks the peer of **received** XPC messages. Validate the operation against the host's current grants separately. | A passing handshake and the same reported PID do not guarantee the recipient of a subsequent outgoing FD or bytes. No real source, credentials, project bookmark, or general-purpose command goes on this fixture channel. |
| Stop one attempt | XPC manages service lifetime. The fixed lifecycle fixture checks its own typed Stop. | Disconnect, idle termination, or an acknowledged Stop is not proof that every owned descendant stopped or that another task kept running. Require independent exit and no-further-writes evidence for the exact launch. |
| Network and promotion | Keep networking out of the fixed worker. A refusal against the controlled IPv4 loopback listener is evidence about that endpoint. | A fixed refusal does not prove general egress, proxy authorization or provider execution. Keep `UNIX_EXECUTION_CONFINEMENT_UNVERIFIED` for both modes until the actual product entry point satisfies every required boundary. Do not use custom SBPL as a supported production contract. |

**Next distinct fixture:** exercise two disposable tasks through the same
installed service identity, not two fresh app identities. Include a service
relaunch between attempts and an independent reviewer. Require B's allowed
work to succeed without seeing A's task-private state, reusing its grants or
changing its canaries. The external host must check both worktrees and refuse
stale receipts. Use synthetic material only. If shared container state makes
that guarantee impossible for a design, record **unsupported** and change
the design; clearing a directory between tests is not an isolation guarantee.

At [`cf68b58` in the Intel lifecycle experiment](https://github.com/rockpunkgod/coevon/actions/runs/50734218651),
both Foundation and AppKit completed the fixed fixture on **separate** matched
VMs. This does not establish that changing the lifecycle fixed the earlier
intermittent failure. The [strict native check on that same commit](https://github.com/rockpunkgod/coevon/actions/runs/50734218413)
still failed on both Mac architectures. Neither result is a release decision.

Apple references: [App Sandbox file grants and app containers](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox),
[XPC service isolation and lifecycle](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html),
[direction of XPC code-signing checks](https://developer.apple.com/forums/thread/837286),
and [the support status of custom SBPL](https://developer.apple.com/forums/thread/777509).

## Preview entry points

- Linux: run desktop/linux/coevon_desktop.py with system Python 3, --host /absolute/path/to/coevon-host,
  and optionally --map /absolute/path/to/map.json. The Debian-family preview needs python3-gi
  and gir1.2-gtk-3.0. With a display, run desktop/linux/smoke.py with the absolute host path
  to open a throwaway fixture and verify its Git state stays unchanged.
- macOS: on a Mac, run sh desktop/macos/build.sh /path/to/coevon-host /path/to/new/Coevon.app.
  This is an unsigned development bundle, to be built and exercised natively before any support claim.
