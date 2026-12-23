# Offline Linux VM fixture (opt-in, no release)

A green Linux GTK job does not validate the sandbox. Hosted Ubuntu can reject
Bubblewrap before the fixture starts. This lane measures the **same offline
fixture** under an unchanged supported guest OS instead of relaxing a runner's
security policy. This recipe does not enable a workflow. For the separate preview-only GitHub
lane, see [CI scope and retention](LINUX-FIXTURE-CI.md).

## Choose and prepare the measurement host

Use a matching Linux x86_64 or aarch64 machine or a short-lived [standard
GitHub-hosted Linux runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).
Use [QEMU full-system TCG](https://www.qemu.org/docs/master/system/introduction.html)
with stock distribution software; no KVM access or privileged QEMU launch is
required. Do not mount the repo, share a host socket or register a persistent
runner to a public repo. Do not use a privileged container or turn off any OS
security mechanism.

The base images accepted by this tool are the non-UKI [Fedora Cloud Base
45-1.4 QCOW2 binaries](https://fedoraproject.org/cloud/download/) for `x86_64`
and `aarch64`. Bring the matching signed Fedora CHECKSUM and the binary keyring
from the [Fedora signing page](https://fedoraproject.org/security/) as local
files. The utility checks the exact Fedora 45 signing fingerprint, complete
authenticated checksum text, and pinned SHA-256 of the QCOW2; don't replace
this with an unsigned digest or a moving image. The tool does not download
or boot anything.

Prepare a fresh throwaway overlay of the verified base, using only signed
Fedora packages (Bubblewrap, Python 3, gcc and glibc-static, and their
dependencies). Do this in a separate bootstrap phase without a source
checkout, model, provider credentials or deployment secrets. Do not edit the
guest kernel, SELinux, Bubblewrap binary permissions, or other security
settings. After dependencies are ready, shut it down. Use a new read-only
[NoCloud seed](https://docs.cloud-init.io/en/latest/reference/datasources/nocloud.html)
for the measurement boot of that overlay; its instance-id must differ
from any bootstrap seed. Match Fedora's architecture and supported firmware.

## Create the seed and collect results

From a reviewed Coevon Git checkout, first extract the launcher and sibling
inputs from the exact reviewed commit into a fresh read-only directory, as in
the [CI workflow](LINUX-FIXTURE-CI.md). The unchanged checkout remains
available for Git object reads and does not enter the guest. In the examples
\`FROZEN\` is that copy and the current directory is the checkout.

```sh
python3 -I -B "$FROZEN/packaging/unix/linux_fixture_vm.py" prepare \
    --repo . --commit "$REVIEWED_SHA" --arch "$GUEST_ARCH" \
    --image "$FEDORA_BASE" --checksum "$FEDORA_CHECKSUM" --keyring "$FEDORA_KEYRING" \
    --output "$NEW_EVIDENCE_DIR"
cloud-localds "$NEW_EVIDENCE_DIR/seed.img" \
    "$NEW_EVIDENCE_DIR/cidata/user-data" "$NEW_EVIDENCE_DIR/cidata/meta-data"
```

`REVIEWED_SHA` is the full commit ID present locally, not a branch. The seed
only carries its two exact Git fixture blobs, the exact guest driver and the run
record. The record binds the guest and host executable source digests. It creates a locked unprivileged fixture account and writes the
run receipt to the guest console. It neither fetches packages nor adds
credentials. Boot the prepared overlay as an ordinary host user with no NIC
(`-nic none`), no directory/device/socket pass-through, no QEMU monitor and
a bounded lifetime. Attach the seed as **read-only media**. Capture the
guest's serial console (typically `ttyS0` on x86_64 and `ttyAMA0` on virt
aarch64). The guest checks that only loopback exists before starting the test.
Keep the actual QEMU command with the base-image and preparation provenance.

```sh
python3 -I -B "$FROZEN/packaging/unix/linux_fixture_vm.py" collect \
    --repo . --run "$NEW_EVIDENCE_DIR/run.json" --serial "$GUEST_SERIAL_LOG"
```

The collector derives all three guest file digests from the exact reviewed Git
blobs. The host run record and console report must both agree with these
digests; agreeing with each other is not enough.

Retain a bounded console receipt, separate emulator/fixture exit statuses, run metadata, guest kernel
and Bubblewrap versions per architecture. Exit **0** means both modes were
observed for that disposable fixture; **77** remains **not verified**;
**1** (or malformed, mismatched or missing evidence) fails this lane. The
run identifier prevents accidentally matching a different boot; this is
not hardware attestation. No receipt can enable provider execution or
stand in for proof on the installed app, local process cancellation, or an
unsupported distro. Do not mix this result with the GTK acceptance job.
