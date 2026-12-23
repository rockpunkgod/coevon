# Synthetic manual proposal broker

This is an offline fixture for **host-controlled proposal admission and human
confirmation**. It is not linked into Coevon, the AppKit package, the XPC
fixture, legacy Seatbelt checks, release workflows, or product gates.

## Run locally

On macOS or Linux with Python 3.11+ and Git with worktree support (Git 2.31+):

    python3 -I -B desktop/macos/proposal_broker_fixture/test_fixture.py -v

For the optional manual demonstration from a real terminal:

    python3 -I -B desktop/macos/proposal_broker_fixture/fixture.py --manual

All runs create and discard their own private temporary Git repository. There
is no input option for an existing checkout, task directory, executable,
provider, proposal program, signing identity, or model credential. The
terminal demonstration shows the synthetic task, exact relative file and
before/after text before accepting the fresh one-shot phrase. Blank input
cancels; non-TTY stdin/stdout is not verification (exit 77). The tests do use
a pseudo-terminal to simulate typing; no real human approval is claimed by an
automated test.

## Exercised boundary

- Two real linked Git worktrees A/B have distinct registered paths, root and
  Git worktree identities, the same nested target name **and identical old
  target bytes**, and different synthetic source material. Only A's known
  task and file descriptor in the fixture plan are assignable. B is a
  read-only control, even though the fixed data producer can distinguish its
  frozen source bytes without any pathname.
- The host freezes two bounded files. The fixed child receives a closed JSON
  envelope on a read-only anonymous input pipe, with an empty unrelated
  current directory, no authority token, worktree path, Git metadata, user
  settings, network destination or executable input. It has no file capability
  to the worktrees **from this protocol**. The child is trusted, fixed source,
  not a malicious provider. It returns only a versioned record with a known
  file ID, expected old SHA-256 and bounded text. The host cannot derive a path
  from this data. Extra fields, duplicate keys, wrong types, bad encodings or
  digests, unconstrained IDs and invalid content do not get a preview.
- The preview is read-only. The host stores the exact before/after snapshot,
  project/repository, task/attempt/stage, registered worktree, HEAD/index
  observations, one current session and selection generation, and a monotonic
  expiry. Only the terminal's manual protocol can submit the fresh approval;
  the producer receives neither preview nor approval values. A second session
  invalidates the first. Re-selecting A or returning A→B→A cannot revive a
  previous approval.
- A matching manual confirmation is consumed once, even on later error. The
  host reopens the exact preassigned directories and file with no symlink or
  hardlink target, rechecks both prior content and identity and Git binding,
  and stages only a private temporary replacement beside the known file after
  those checks. It rechecks just before atomic rename, reads back the actual
  result, and never stages or commits anything in Git. A before-rename error
  rejects; a failed or uncertain observation after the operation begins is
  reported as **unverified**, never success and never blindly retried. A late
  validation error may discard the owned staging file, but does not apply
  the proposal to the target.
- A separate oracle reads Git refs, the main/A/B HEADs and raw indexes,
  worktree registrations, affected and unaffected files (including ignored
  sentinels) and a separate external map. Before/after observations prove the
  selected case changes only A's assigned file, with no staging or commits,
  and that cancellation, expiry, changed selection/round/stage, reused
  confirmation, changed material/target, and the invalid records do not write
  to those observed files. Failure-path tests distinguish a rejected
  pre-rename error from an authorized replacement whose final readback
  could not be verified. Atime changes from observation are not asserted.

Worktree authorization here is **host logic in one serial, private fixture**:
there is no operating-system App Sandbox confinement of the child and no
arbitrary directory or provider authorization. Directory/file observation and
rename are not a compare-and-swap against arbitrary same-user writers. The
temporary harness does not model noncooperating concurrent processes, crash
durability, process-tree confinement, or formal review/acceptance in Coevon.
A future trusted app/host can be designed to mediate reads and human
application without granting a producer directory authority. Apple's
[App Sandbox file access](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox)
for user-authorized folders and
[Git's linked worktree administration](https://git-scm.com/docs/git-worktree#_details)
remain separate from this host correctness exercise.

There are no model requests. Provider execution and per-task OS workspace
confinement remain unverified. This fixture does not substitute for, run,
alter, or mark the legacy macOS confinement check as successful; the product's
Unix execution block remains in place.
