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
- A fresh overlay boots once with ordinary outbound user networking solely for
  stock Fedora 45 release RPM provisioning: Bubblewrap, Python 3, gcc,
  glibc-static. This NAT is not a destination-level network allowlist.
  Package signatures and HTTPS verification are enabled; this does not claim
  independently signed repository metadata or byte-pinned RPMs and firmware.
  Both boots must agree on the full installed RPM NEVRAs (including epoch)
  and guest kernel. The runner records QEMU and firmware package versions.
  On ARM the provisioning NIC uses the stock Ubuntu
  [`ipxe-qemu` ROM](https://packages.ubuntu.com/noble/all/ipxe-qemu/filelist);
  its package version and digest are recorded. That NIC and ROM are never
  attached to the measurement boot. No repository source, account secrets,
  model assets or port forwards enter the bootstrap guest.
  Do not relax host or guest security settings to get a passing result.
- The second boot has **no virtual NIC** and no host mounts, socket, monitor or
  pass-through. The only devices attached are the guest overlay and a fresh
  read-only NoCloud seed carrying the exact SHA's two fixture blobs, guest
  runner and run record. The CI bootstrap extracts each executable input from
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
