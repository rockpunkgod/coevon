#!/bin/sh
# Xcode drives the exact unmodified packaged app from a separate test runner;
# the shipping executable has no fixture-specific acceptance or merge command.
set -eu
if [ "$(uname -s)" != Darwin ] || [ "$#" -ne 2 ]; then
    echo 'usage (macOS with Xcode and a GUI session): workflow_smoke.sh /path/Coevon.app /path/ledger_seed' >&2
    exit 2
fi
bundle=$(cd "$1" && pwd -P)
test -x "$bundle/Contents/MacOS/Coevon"
test -x "$bundle/Contents/Helpers/coevon-host"
here=$(cd "$(dirname "$0")" && pwd -P)
# Exercise the Foundation-only projections before opening the packaged app.
SWIFTC="$(xcrun --find swiftc)" sh "$here/workflow_ui/saved_tests_contract.sh"
temp=$(mktemp -d "${TMPDIR:-/tmp}/coevon-appkit-ui.XXXXXXXX")
root=$(cd "$temp" && pwd -P)
cleanup() {
    code=$?
    if [ "$code" -ne 0 ] && [ -d "$root/Workflow.xcresult" ]; then
        # Keep only Xcode's failure evidence until the runner is disposed.
        cp -R "$root/Workflow.xcresult" "$temp.xcresult" || :
        echo "AppKit failure result: $temp.xcresult" >&2
    fi
    rm -rf "$temp"
}
trap cleanup EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
cp -R "$here/workflow_ui" "$root/runner"
config="$root/runner/fixture.json"
python3 -I -B "$root/runner/fixture.py" setup "$root" "$bundle" "$2" "$config"
python3 -I -B "$root/runner/fixture.py" check "$config" lifecycle-before
shasum -a 256 "$bundle/Contents/MacOS/Coevon" "$bundle/Contents/Helpers/coevon-host" > "$root/before.sha256"
# Keep Git outside XCTest's App Sandbox, without changing any permissions.
python3 -I -B "$root/runner/fixture.py" xcode "$config" \
    -project "$root/runner/WorkflowUITests.xcodeproj" -scheme WorkflowUITests -configuration Debug \
    -destination 'platform=macOS' -parallel-testing-enabled NO -derivedDataPath "$root/derived" \
    -resultBundlePath "$root/Workflow.xcresult" test
# The shell oracle above already requires every checkpoint plus completion.
# Independently recheck the final state and the exact app/host bytes.
python3 -I -B "$root/runner/fixture.py" check "$config" reverted
shasum -a 256 -c "$root/before.sha256"
echo 'Packaged AppKit: native worktree selection, recovery and rework, read-only evidence, stale denial, manual review, acceptance, explicit integration and explicit revert passed.'
