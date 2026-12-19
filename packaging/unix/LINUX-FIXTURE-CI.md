# Preview-only Linux fixture evidence

This independent [workflow](../../.github/workflows/linux-offline-fixture-evidence.yml)
is only for the existing public preview branch. It is not a release gate,
does not publish Pages or release assets, and never enables providers.

## What this would run

- [GitHub Standard Linux runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
  are free on this public repository: `ubuntu-24.04` and `ubuntu-24.04-arm`.
  Do not use a larger or self-hosted runner. The runner package manifests do
  not guarantee QEMU; install official Ubuntu packages during runner setup,
  then launch QEMU **without sudo**. Use full-system TCG, not a container,
  user-mode emulation or nested KVM.
- Use the Fedora Project's [Cloud Base 45-1.4](https://fedoraproject.org/cloud/download/)
  non-UKI QCOW2 for each architecture, its signed CHECKSUM and the Fedora 45
  [release key](https://fedoraproject.org/security/). The runner checks the
  pinned signing fingerprint and the exact signed, pinned bytes before boot.
- The fresh x64 overlay provisions stock Fedora 45 RPMs through ordinary
  outbound user networking as before: Bubblewrap, Python 3, gcc and glibc-static.
  This NAT is not a destination-level network allowlist. Package signatures and
  HTTPS verification stay enabled; x64 does not claim byte-pinned RPMs.
  On ARM, the public CI host fetches 14 exact release RPMs (73,463,537 bytes) into
  a fresh private directory under a separate two-minute step cap. The two
  ARM boots attach no NIC. Only the first NoCloud seed carries the locked RPMs;
  it is read-only and mounted inside the bootstrap guest without execution,
  device or set-ID interpretation. Neither boot receives credentials, model
  assets, port forwards or host shares.
  Do not relax host or guest security settings to get a passing result.
- The second boot has **no virtual NIC** and no host mounts, socket, monitor or
  pass-through. The only devices attached are the guest overlay and a fresh
  read-only NoCloud seed carrying the exact SHA's two fixture blobs, guest
  runner, run record and reviewed read-only ARM witnesses when applicable. The CI bootstrap extracts each executable input from
  the full reviewed Git SHA into a private read-only copy, not the checkout.
  The launcher independently loads its host helper and checker from those
  exact Git objects; receipts bind all six source digests. The unprivileged
  guest checks loopback-only, enforcing
  SELinux, matched file digests, architecture and Fedora release. The host
  correlates the package bootstrap and the measurement's exact run, kernel
  and package versions. Each QEMU exit is recorded separately from the fixture
  subprocess exit. Console/QEMU output is streamed into a 4 MiB cap per boot;
  limit or time exceedance stops the process. The measurement seed stops
  only its guest serial login prompt and frames a new strict receipt line;
  a missing, duplicate or malformed line remains a failure. Retention rechecks regular-file
  size limits, copies only approved evidence into a new directory, and never
  turns overflow into verified evidence.
- Budgets for a first trial: 15 min bootstrap, 5 min measurement, 40 min job cap with separate step caps.
  Budget assumes roughly 0.6 GB image transfer per job, one local copy, a
  disposable overlay and two sequential 2.5 GiB TCG boots. x64 stays at two
  vCPUs; the bounded ARM comparison uses four multi-threaded TCG vCPUs and
  refuses to start if runtime CPU affinity exposes fewer than four. The
  previous ARM attempt reached stock Fedora's device timeouts before udev
  coldplug completed. Additional CPU capacity is a hypothesis, not a
  demonstrated fix. No boot, measurement, or job timeout is extended; any
  timeout or incomplete run stays red.

### ARM device readiness

The same stock image reached the root filesystem in both the successful and
slower failed trials. `udev-trigger` had returned before the failure but
does not await completion of its event queue. Only the two required disk UUID
aliases of this specific signed image receive a finite 120-second systemd
device-job allowance. It is delivered as two public static SMBIOS type 11
configuration strings with only `JobRunningTimeoutSec=`; the base, fstab,
mount rules, SELinux, and the 900/300-second process limits are unchanged.
No global `udevadm settle`, service masking or missing-mount skip is used.

Both ARM boots must observe the effective wait and active devices, and verify
the exact required mountpoints, filesystem roots and types against the actual
block devices behind the two UUIDs. The bootstrap read-only check precedes
package installation; measurement validates the same checks as the ordinary
fixture user before running the existing probe. A missing check or mismatch
is a failure. This tolerates a slower guest startup; it is not a claim about
physical devices or proof of the runner's underlying slowdown.

### ARM stock provisioning lock

R21 verified both device waits and all five required mounts, then ran out of
its unchanged 900-second bootstrap budget during RPM installation. All 14
RPM downloads had completed. The archive shows a 313.6-second gap between
Fedora metadata transfer completion and the repository-loaded message; it
does not identify the runner's CPU/disk cause. Running the full package-index
parser inside TCG is unnecessary once the exact stock transaction is fixed.

The lock in the reviewed launcher contains exact RPM URL paths, sizes, SHA-256
digests and full NEVRAs (including epoch) from the successful
[R19 ARM job](https://github.com/rockpunkgod/coevon/actions/runs/50460930857/job/155700121210).
Every member matched the official release primary metadata and was also
independently checked locally with the exact Fedora 45 release certificate
in an isolated stock RPM key database. Fedora MirrorManager matched the
release repomd SHA over HTTPS; this is not an OpenPGP signature on repository
metadata. The runtime does not consume that mutable repository index.

The ARM guest rejects missing, extra, substituted or symlinked package data.
It uses the Fedora certificate in the independently verified image, checks
the isolated RPM database contains only the exact pinned Fedora 45 fingerprint,
and requires signatures and digests for every RPM. It then installs only
those files with no repositories/plugins, local signature verification on
and no weak dependencies. It checks and journals all 14 installed NEVRAs;
a separately nonce-bound unprivileged measurement witness rechecks that
inventory. This evidence supplements, never replaces, the existing mount,
package/kernel, confinement and QEMU receipts. The installer and RPM bytes
never enter the second seed, Git, the artifact or any product release.

### Separately opted-in Linux lifecycle evidence

The exact preview workflow can explicitly request the existing workspace-write
fixture's owned-wrapper lifecycle section. This does not add a third boot,
new packages, a network device, inherited control descriptors or a new
runtime command. The CI launcher selects the fixture option and the already
existing fresh host nonce in its own read-only NoCloud input; the guest
forwards neither environment options nor caller CLI options to the probe.

For exit zero, the collector validates the exact nested lifecycle schema,
matches that host nonce, and checks all independent observed facts: two
live leases, rejection of a different start binding, both heartbeats still
advancing after that refusal, reaping of the owned wrapper, both original
leases released, and no subsequent write observed in the bounded quiet
window. Missing, stale, duplicate or partial receipts fail verification.
Exit 77 remains NOT VERIFIED; ordinary fixtures without the explicit flag
follow the pre-existing checks. No new artifacts or raw process identities
are retained. This is not the packaged desktop StopTask path, cross-task
isolation or a real provider/process-tree or service-side stop proof.

### Optional ARM host boot timing

`--arm-host-boot-diagnostics` emits one `COEVON-ARM-HOST-BOOT` line of JSON
on stderr after the measurement child is known to be reaped, including
after a timeout with successful cleanup. If launch or cleanup fails without
confirming that wait, it emits nothing. Plan mode and x64 are unchanged.
The line is under 4 KiB and contains only fixed
fields: first **host-monotonic** whole-second sightings of allowlisted boot
markers, elapsed host seconds, and CPU milliseconds / block I/O operation
deltas from Linux waited-child accounting. Only the synchronous measurement
child is waited for in that interval. These are neither guest-clock values
nor per-device or cgroup measurements. Missing observations are null; a
serial sighting is not an authenticated guest receipt.

The optional collector observes bytes that the existing capture already read;
it does not poll the VM or change the 300-second bound, process environment,
capture, shutdown, result, or evidence inventory. A slow or missing marker can
localize a timeout but cannot by itself distinguish CPU throttling, disk
wait, and a guest initialization issue. It emits no serial text, process or
host identifiers, paths, or receipt payloads.

### Optional ARM measurement vCPU comparison

The disabled-by-default `--arm-measurement-vcpu3` option changes only the
ARM measurement's `-smp` value, from four to three. It is invalid for
x64 and does not grant permission to execute a plan. The ARM bootstrap
still uses four vCPUs, and both options still require at least four
host CPUs in the process's effective affinity. Affinity is not proof of
four dedicated CPUs. The emulator, disk and seed, kernel and signed
RPMs, device and mount checks, unprivileged offline probe, exact receipts
and the 900/300-second boot limits remain unchanged.

The hypothesis is that one fewer emulated vCPU leaves more scheduling
headroom for the VM's main and I/O threads on a standard runner. The
regular fixture does not enable this option. If separately approved, the
[one-off preview workflow](../../.github/workflows/linux-arm-vcpu-pair-preview.yml) compares the
two distinct plans sequentially on the same standard worker with fresh,
independently verified fixture state, and compare host boot milestones
and valid final receipts. Do not infer an improvement from a single
green run on a faster worker. Two complete trials are not guaranteed to
fit the current 22-minute measurement step or 40-minute job bound;
do not extend either VM deadline, reuse a receipt, or count an
unfinished comparison as a success. The separate workflow uses two
bounded 22-minute steps in a 65-minute job. Each leg independently
provisions the signed image with a new nonce, overlay and seed; only
the immutable incoming files are shared. Bootstrap stays bounded at
900 seconds and measurement at 300 seconds. It never reruns a variant.

The trial step is admitted after the host rechecks the control receipts
and bounded inventory, confirms its measurement wait, and removes only
its four privately owned disk/ISO files. A control-leg inner timeout
before the fixture/Final output is eligible for comparison only with
its valid bootstrap and the wait-bound observation; the control step
still fails. Unsupported, ambiguous or externally stopped runs do not
admit the trial. This does not attest to arbitrary process descendants.
Analysis checks the same observed host configuration and two comparable
slow four-vCPU bootstrap timestamps. Both measurements must also have
ordered kernel, systemd and init-local sightings; the control's
init-local must be in the slow band. A timeout without this progress
may permit the trial but cannot establish a matched slow comparison.
Neither comparison implies that CPU quota or contention caused the
slow run, or alters normal fixture acceptance.

## Trigger, trust and retention

The workflow accepts only a non-forced push to
`rockpunkgod/coevon:codex/coevon-native-max-20261218` that changes the exact
workflow file. No PR, tag, scheduled or manual trigger is enabled. A first
step anonymously fetches the recorded before/after Git objects, verifies the
two-point diff against that one path, and checks out the exact triggering SHA.
This rejects missing/unproved changes even when GitHub's platform diff limits
can cause a path-filtered workflow to be dispatched.

The workflow grants no repository token permissions. Neither the Git checkout
nor the guests use private credentials. The pinned GitHub-published
artifact action uses the hosted platform's artifact channel only; that
credential is not passed to the fixture. Distro installs use the runner's
stock signed Ubuntu package configuration; no extra repository, key,
security exception or hardware virtualization is added. There is no provider
setup, request or deployment in either job.

There is a separate seven-day artifact per architecture and attempt. It
contains only the helper's bounded `retained/` records, not the QCOW2,
overlay, ISO or checkout. The job is green only for a verified fixture with a
retained result. Fixture exit **77** remains **NOT VERIFIED** and fails the job;
assertion failures, missing evidence and timeouts also fail it. This is
not a required desktop-preview/release check.

No claim of verified confinement is made until **both real jobs** complete
the two boots and produce independently matched receipts. Even then the
claim is limited to these Fedora synthetic fixtures, not the Ubuntu GTK app,
physical hardware, live providers or production process cancellation.
