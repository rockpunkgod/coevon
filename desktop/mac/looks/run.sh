#!/bin/bash
# Goes through the window by each list of steps beside this file, on a copy of the sample shop. `run.sh OUT [NAME...]`
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
out=$1
shift
mkdir -p "$out"
export PYTHONUTF8=1 ARCHMAP_WORDS="$root/assets/i18n" ARCHMAP_SAMPLE="$root/desktop/core/sample" ARCHMAP_CLI="$root/target/debug/coevon" ARCHMAP_HOST="$root/target/debug/coevon-host" ARCHMAP_NOTIFY=0 ARCHMAP_TIPS=0
wrong=0
[ $# -gt 0 ] || set -- $(cd "$here" && ls ./*.txt | sed 's/^..//; s/.txt$//')
for name in "$@"; do
  own=$(mktemp -d)
  language=$(sed -n "s/^# language: //p" "$here/$name.txt")
  cp -R "$root/tests/fixtures/shop" "$own/shop"
  (cd "$own/shop" && git init -q && git add -A && git -c user.name=ci -c user.email=ci@example.invalid commit -qm sample)
  export ARCHMAP_ACTIVITY_ROOT="$own/activity" ARCHMAP_DESKTOP_STATE="$own/state/state.json" ARCHMAP_DRIVE="$here/$name.txt" ARCHMAP_DRIVE_OUT="$own/out"
  LOOKS_SCENE=$(sed -n "s/^# scene: //p" "$here/$name.txt")
  export LOOKS_SCENE LOOKS_HOST="$root/target/debug/coevon-host" ARCHMAP_HOST="$root/target/debug/coevon-host"
  [ -z "$LOOKS_SCENE" ] || ARCHMAP_HOST="$here/scenes.py"
  mkdir -p "$own/activity" "$own/state/window" "$own/out"
  echo "{\"language\":\"${language:-zh-CN}\"}" >"$own/state/window/window.json"
  "$root/desktop/mac/.build/debug/coevon-desktop" --map "$own/shop/docs/arch-map.json" >"$out/$name.log" 2>&1 &
  id=$!
  # A window that hangs is ended after a while.
  (sleep "${LIMIT:-240}"; kill -9 $id 2>/dev/null) &
  guard=$!
  wait $id
  code=$?
  kill $guard 2>/dev/null
  [ $code -eq 0 ] || { echo "$name ended with $code"; wrong=1; }
  tail -60 "$out/$name.log"
  for p in "$own/out"/*.png; do [ -f "$p" ] && mv "$p" "$out/$name-$(basename "$p")"; done
done
exit $wrong
