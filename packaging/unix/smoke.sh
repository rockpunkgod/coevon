#!/bin/sh
# Install a Coevon tarball into a throwaway home and use it the way a person would: install (and install again), draw
# a small repository and this one, query this repository's own map, start the MCP server exactly as `coevon mcp-config`
# prints it, and uninstall. On Linux it also draws a map with no network at all, when `unshare -rn` is allowed.
#   sh packaging/unix/smoke.sh dist/Coevon-<version>-<platform>.tar.gz
# Needs git and Python 3 (PYTHON, default python3). Appends timings to $GITHUB_STEP_SUMMARY when that is set.
set -eu

if [ $# -ne 1 ] || [ ! -f "$1" ]; then
    echo "usage: sh smoke.sh Coevon-<version>-<platform>.tar.gz" >&2
    exit 2
fi
case $1 in
/*) archive=$1 ;;
*) archive=$(pwd)/$1 ;;
esac
repo=$(cd "$(dirname "$0")/../.." && pwd -P)
python=${PYTHON:-python3}
release=${archive##*/}
release=${release#Coevon-}
release=${release%.tar.gz}
label=${release#"${release%-*-*}"-}
version=${release%-*-*}

tmp_base=${TMPDIR:-/tmp}
work=$(mktemp -d "${tmp_base%/}/coevon-smoke.XXXXXX")
work=$(cd "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT

step() { printf '\n== %s\n' "$*"; }
check() { "$python" -B "$repo/packaging/unix/smoke_check.py" "$@"; }
fail() {
    printf 'smoke: %s\n' "$*" >&2
    exit 1
}
sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum <"$1" | cut -d' ' -f1
    else
        shasum -a 256 <"$1" | cut -d' ' -f1
    fi
}

# A private home: nothing here may read or change the runner's own settings or agent configurations.
export HOME="$work/home"
export COEVON_HOME="$work/coevon-data"
export COEVON_PREFIX="$HOME/.local"
export XDG_CONFIG_HOME="$HOME/.config" XDG_STATE_HOME="$HOME/.local/state" XDG_CACHE_HOME="$HOME/.cache"
export XDG_DATA_HOME="$HOME/.local/share"
unset COEVON_CBM ARCHMAP_CBM COEVON_MAPS COEVON_VERSION COEVON_NO_MODIFY_PATH CODEX_HOME CLAUDE_CONFIG_DIR
mkdir -p "$HOME" "$COEVON_HOME"
bin=$COEVON_PREFIX/bin/coevon
installer=$repo/packaging/install/install.sh

step "Install $release"
sh "$installer" --archive "$archive" --no-modify-path
[ -x "$bin" ] || fail "no coevon at $bin"
[ -x "$COEVON_PREFIX/share/coevon/tools/cbm-0.9.0/codebase-memory-mcp" ] || fail "no code reader"
installed=$(sha256 "$bin")

step "The background service and the window"
[ -x "$COEVON_PREFIX/bin/coevon-host" ] || fail "no background service"
ready=$("$COEVON_PREFIX/bin/coevon-host" </dev/null | head -n 1)
printf '%s\n' "$ready"
case $ready in
*'"event":"ready"'*) ;;
*) fail "the background service does not start" ;;
esac
if [ "$(uname -s)" = Darwin ]; then
    app=$HOME/Applications/Coevon.app
    codesign --verify --strict --deep --verbose=2 "$app"
    plutil -lint "$app/Contents/Info.plist"
else
    entry=$COEVON_PREFIX/share/applications/io.github.rockpunkgod.Coevon.desktop
    if ldd "$COEVON_PREFIX/bin/coevon-desktop" 2>&1 | grep -q 'not found'; then
        [ ! -e "$entry" ] || fail "a window that can't start is in the menu"
    else
        grep -F "$COEVON_PREFIX/bin/coevon-desktop" "$entry" || fail "the window is not in the menu"
    fi
fi

step "Install again"
again=$(sh "$installer" --archive "$archive" --no-modify-path)
printf '%s\n' "$again"
case $again in
*"already installed"*) ;;
*) fail "the second install did not say 'already installed'" ;;
esac
[ "$(sha256 "$bin")" = "$installed" ] || fail "the second install changed the binary"

step "Version"
reported=$("$bin" --version)
printf '%s\n' "$reported"
[ "$reported" = "coevon $version" ] || fail "expected 'coevon $version'"

step "Draw a small C repository"
fixture=$work/fixture
mkdir -p "$fixture"
printf 'typedef int count_t;\n' >"$fixture/types.h"
printf '#include "types.h"\ncount_t next(count_t value);\nint main(void) { return next(1) == 2 ? 0 : 1; }\n' \
    >"$fixture/entry.c"
printf '#include "types.h"\ncount_t next(count_t value) { return value + 1; }\n' >"$fixture/util.c"
git -c init.defaultBranch=main init -q "$fixture"
git -C "$fixture" add -A
git -C "$fixture" -c user.name=Coevon -c user.email=smoke@coevon.invalid commit -q -m fixture
fixture_seconds=$(check timed "$work/fixture-map.json" -- "$bin" map "$fixture" --no-open --json)
fixture_summary=$(check map "$work/fixture-map.json" --kind draft --min-steps 1)
printf '%s\n' "$fixture_summary"
[ -z "$(git -C "$fixture" status --porcelain --ignored)" ] || fail "coevon map wrote into the repository"

step "Draw this repository"
before=$(git -C "$repo" status --porcelain --ignored)
repo_seconds=$(cd "$repo" && check timed "$work/repo-map.json" -- "$bin" map . --no-open --json)
repo_summary=$(check map "$work/repo-map.json" --min-steps 1)
printf '%s\n' "$repo_summary"
[ "$(git -C "$repo" status --porcelain --ignored)" = "$before" ] || fail "coevon map wrote into this repository"
first_seconds=$(check timed "$work/first-map.out" -- "$bin" --repo "$repo" first-map --out "$work/first-map.json")
[ -s "$work/first-map.json" ] || fail "first-map wrote no map"
printf 'map . took %s s, first-map took %s s\n' "$repo_seconds" "$first_seconds"

step "Query this repository's own map"
(cd "$repo" && "$bin" --map docs/arch-map.json --repo . check)
(cd "$repo" && "$bin" --map docs/arch-map.json --repo . where H1)

step "Start the MCP server the way mcp-config tells an agent to"
(cd "$HOME" && "$bin" mcp-config --print --client cursor) >"$work/cursor.json"
cat "$work/cursor.json"
"$python" -B "$repo/packaging/unix/mcp_probe.py" --config "$work/cursor.json" --cwd "$fixture" --expect-command "$bin"

offline="not checked"
if [ "$(uname -s)" = Linux ]; then
    if unshare -rn true 2>/dev/null; then
        step "Draw a map with no network"
        unshare -rn "$bin" --repo "$fixture" first-map --out "$work/offline.json"
        [ -s "$work/offline.json" ] || fail "first-map without network wrote no map"
        offline=passed
    else
        echo "unshare -rn is not allowed here; the no-network check was skipped"
    fi
fi

step "Uninstall"
sh "$installer" --uninstall --yes
[ ! -e "$bin" ] || fail "uninstall left $bin"
for left in "$COEVON_PREFIX/bin/coevon-host" "$COEVON_PREFIX/bin/coevon-desktop" "$HOME/Applications/Coevon.app" \
    "$COEVON_PREFIX/share/applications/io.github.rockpunkgod.Coevon.desktop"; do
    [ ! -e "$left" ] || fail "uninstall left $left"
done
[ ! -e "$COEVON_PREFIX/share/coevon" ] || fail "uninstall left $COEVON_PREFIX/share/coevon"

if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    {
        printf '### Coevon %s on %s\n\n' "$version" "$label"
        printf '| What | Seconds | Result |\n|---|---|---|\n'
        printf '| %s | %s | %s |\n' "coevon map on a 3-file C repository" "$fixture_seconds" "$fixture_summary"
        printf '| %s | %s | %s |\n' "coevon map . on this repository" "$repo_seconds" "$repo_summary"
        printf '| %s | %s | |\n' "coevon first-map on this repository" "$first_seconds"
        printf '| first-map with no network | | %s |\n\n' "$offline"
    } >>"$GITHUB_STEP_SUMMARY"
fi
printf '\nsmoke: every check passed for %s\n' "$release"
