#!/bin/sh
# Run the actual bundled AppKit entry point against an isolated real Git repository.
set -eu
if [ "$(uname -s)" != Darwin ]; then
    printf '%s\n' 'AppKit smoke requires a macOS desktop session.' >&2
    exit 2
fi
if [ "$#" -ne 1 ] || [ ! -x "$1/Contents/MacOS/Coevon" ] || [ ! -x "$1/Contents/Helpers/coevon-host" ]; then
    printf '%s\n' 'usage: smoke.sh /absolute/path/to/Coevon.app' >&2
    exit 2
fi
case $1 in
    /*.app) executable="$1/Contents/MacOS/Coevon" ;;
    *) printf '%s\n' 'Provide the absolute path to the development app.' >&2; exit 2 ;;
esac

temp=$(mktemp -d "${TMPDIR:-/tmp}/coevon-appkit.XXXXXXXX")
root=$(cd "$temp" && pwd -P)
trap 'rm -rf "$temp"' EXIT HUP INT TERM
repo="$root/源 fixture"
mkdir -p "$repo" "$root/home" "$root/hooks"
export HOME="$root/home"
export GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=/dev/null
git -C "$repo" init -q -b main
printf '%s\n' 'def first(): return 1' > "$repo/first.py"
printf '%s\n' 'def second(): return 2' > "$repo/second.py"
git -C "$repo" add -- first.py second.py
git -C "$repo" -c user.name='Coevon smoke' -c user.email=smoke@example.invalid \
    -c core.hooksPath="$root/hooks" commit -qm 'Fixture baseline'
before=$(git -C "$repo" rev-parse HEAD)
cat > "$root/汇总 map.json" <<'MAP'
{
  "schema": 2,
  "project": "AppKit dispatch fixture",
  "stages": [
    {"id":"A","main":true,"name":"Fixture","nodes":[
      {"id":"A1","title":"First step","what":"First","code":["first.py:first"]},
      {"id":"A2","title":"Second step","what":"Second","code":["second.py:second"]}
    ]}
  ]
}
MAP
export COEVON_APPKIT_SMOKE_ROOT="$root"
export ARCHMAP_DESKTOP_STATE="$root/state/workspace.json"
export ARCHMAP_TASK_ROOT="$root/tasks"
export ARCHMAP_ACTIVITY_ROOT="$root/activity"
export ARCHMAP_DATA_DIR="$root/data"
export ARCHMAP_LEGACY_DATA_DIR="$root/legacy"
export ARCHMAP_EXTENSIONS=strict
"$executable" --smoke > "$root/appkit.log" 2>&1 &
app_pid=$!
(
    sleep 40
    kill "$app_pid" 2>/dev/null || :
) &
watchdog_pid=$!
result=0
wait "$app_pid" || result=$?
kill "$watchdog_pid" 2>/dev/null || :
wait "$watchdog_pid" 2>/dev/null || :
cat "$root/appkit.log"
test "$result" = 0
grep -q '^COEVON_APPKIT_SMOKE_OK ' "$root/appkit.log"
test "$(git -C "$repo" rev-parse HEAD)" = "$before"
test -z "$(git -C "$repo" status --porcelain=v1 --untracked-files=all)"
test "$(git -C "$repo" worktree list --porcelain | grep -c '^worktree ')" = 1
printf '%s\n' 'Native AppKit preview did not change the original repository.'
