#!/bin/sh
# Compile the Foundation-only code used verbatim by the AppKit app.
set -eu
here=$(cd "$(dirname "$0")" && pwd -P)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/coevon-saved-tests-contract.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
printf 'import Foundation\n' > "$tmp/SavedTests.swift"
awk '
  /^\/\/ BEGIN portable saved-test contract$/ { active=1; begin++ ; next }
  /^\/\/ END portable saved-test contract$/ { active=0; finish++; next }
  active { print }
  END { if (begin != 1 || finish != 1 || active) exit 2 }
' "$here/../main.swift" >> "$tmp/SavedTests.swift"
# Match the app build: invoking the Xcode tool through xcrun selects the SDK,
# whereas xcrun --find only returns a binary path.
case "$(uname -s)" in
    Darwin) set -- xcrun --sdk macosx swiftc ;;
    *) set -- "${SWIFTC:-swiftc}" ;;
esac
"$@" -module-cache-path "$tmp/ModuleCache" \
    "$tmp/SavedTests.swift" "$here/SavedTestsContract.swift" -o "$tmp/contract"
"$tmp/contract"
