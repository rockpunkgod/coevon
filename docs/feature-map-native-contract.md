# Feature Map native desktop contract

The three windows (WinUI 3 in `win/`, AppKit in `desktop/mac`, GTK 4 in
`desktop/gnome`) present the same Feature Map workflow. All of them use the
shared Rust projection and host. A window must not recalculate permissions or scan the source themselves. Existing expert views
remain available. A CLI-only result is not desktop acceptance.

## Project and projection

- A newly opened project with a map starts on Feature Map; an existing project
  may restore its last view. An unmapped checkout needs the existing first-map
  action, not an empty writable map.
- Run `coevon --repo <checkout> --map <map> guide` with separate arguments.
  `revision`, `groups`, `links` and `coverage` come from this command. It
  agrees with read-only MCP `feature_map`. Host project identity is the
  canonical `map`, `repo` and `revision`. Ignore an old response if either
  the identity or the active load changed. While missing, stale, or failed,
  the map offers retry or details but no write action.
- `groups[i].id` is the group key. `ids` are underlying map step/module keys
  for the original detail view, not grant keys. `links[].from/to`, `shared`
  and `affected` are zero-based group indices. Resolve them against this
  projection only; do not persist an index as authorization. `files`,
  `readOnlyFile`, `routes[].file`, `links[].file/targetFile` are Git-relative,
  with positive lines starting at 1. Map-only links may have no source
  location. Coverage is partial static evidence, not an access policy.
- Each grant starts locked. Searching, opening Details, inspecting evidence or
  drafting an explanation grants nothing. Dependencies remain locked unless
  independently selected. Share a file only when every owning group is
  selected. If any selected group is left with no allowed files, block a trial.
  Treat the rendered file list as a preview: the host validates the exact
  canonical set again. Clear grants on reload/project change; keep the goal
  during same-project reload, never across projects.

## Action boundaries

| User action | Expected boundary |
| --- | --- |
| Explain | Draft against the selected feature's map-step or source evidence. Preserve an existing draft/attachments. Never start a model request from opening the draft. |
| Add to map | Only `readOnlyFile` can be proposed. Confirm the file, name and map path before `addFeature {map,repo,revision,file,name}`. On success reload, preserve the goal and reset grants. A map write is not a Git commit or a grant. |
| Try it | Confirm enabling strict checks if needed. Submit `prepareTrial {map,repo,revision,groups,files,note}` with the selected group keys, exact Git-relative files and a nonempty goal. It requests a review asynchronously. Wait for the host review matching the project revision and trial selection; the RPC response by itself is not a review. Show the proposed scope before the existing explicit `freezeReview {revision}` action. Never include saved to-dos, auto-start an agent, or relax a host check. |
| Inspect / accept | Show the goal and current host scope verdict. Only verified `redlines.rows` count as recorded test results; keep delivery notes distinct. A missing result is not a pass. Expose the worktree, baseline, diff, and manual check; use the existing review and integration controls. Out-of-scope changes require rework, not a new permission. |
| Export / undo | Send `exportTaskDiff {seen:{task,attempt}}` against the displayed attempt. Undo is for host-recorded eligible integrations; show a selected task and its attempt, call `runTask` with `action:"prepareRevert"` to preview, then a separate reason and confirmation for revert. A conflict or stale review must not update the primary checkout or branch. |
| Connect tools | `connect` only detects. Show config path and scope, require explicit confirmation before `--apply`, and keep the connection read-only. Do not configure a real editor or send requests in automated tests. |

This contract does not establish provider confinement. The host checks the
sandbox on that computer before each run and starts nothing when the check
fails, see [sandbox and stop evidence](coevon-unix-stop-proof.md). A manual
preview and synthetic host evidence must not be reported as a live provider run.

## Reproducible fixture

```sh
python3 tests/feature_map_smoke.py --cli /absolute/path/to/coevon
python3 tests/feature_map_smoke.py --prepare /new/empty/directory
```

The first command checks actual CLI/MCP equivalence, the checkout→Pay→orders
chain, refunds independence, read-only discovered help, and no checkout/map
changes. The second prints JSON with fixture `repo` and `map`; both paths have
spaces, the map lives outside the checkout and the source root is `src`.

Use the same fixture in each real native window with isolated desktop state,
task and activity directories. First open without a view override, verify all
grants locked, select just `file:api/orders.py`, inspect
`src/api/orders.py` and the impact/evidence for checkout and Pay, and return from
the original Details view with no new grant. The discovered help card cannot be
selected. An independent native/host test can exercise add/reload, stale review,
and a strict/manual change report in a disposable worktree without running a
real agent. Keep those results separate from packaging and confinement.
