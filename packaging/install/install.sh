#!/bin/sh
# Coevon installer for macOS and Linux.
#
#   curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh
#   curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh -s -- --version 1.2.0
#   sh install.sh --archive Coevon-1.2.0-linux-x86_64.tar.gz      (offline: needs the .sha256 file beside it)
#   curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh -s -- --uninstall
#
# It puts coevon, its background service and its window in ~/.local/bin (on a Mac the window is ~/Applications/Coevon.app)
# and the pinned code reader in ~/.local/share/coevon, without sudo. Every file is
# checked against the release's SHA-256 checksums before anything is replaced, an install that stops half way is
# undone, and running it again is safe.
# Written for POSIX sh (dash, bash, busybox ash, macOS sh). All work happens in main, called on the last line, so a
# download that breaks off half way runs nothing.

set -eu
umask 022

REPO=rockpunkgod/coevon
SITE=https://rockpunkgod.github.io/coevon
MARK='# added by Coevon installer'

VERSION_REQ=${COEVON_VERSION:-latest}
PREFIX=${COEVON_PREFIX:-}
ARCHIVE=
MODIFY_PATH=1
UNINSTALL=0
PURGE=0
YES=0
FORCE=0
VERBOSE=0
TMP=
LOCK=
CUR_TMP=
NEW_BIN=
UNDO=0
SAVED=0
RC_FILE=
RC_LINE=
RC_ADDED=0
RC_CREATED=0
PATH_NOTE=
APP_DIR=
WINDOW=none

usage() {
    cat <<EOF
Install Coevon on macOS or Linux.

Usage: install.sh [options]
  --version X         install this version (default: the latest release)
  --archive FILE      install from a downloaded Coevon-<version>-<platform>.tar.gz;
                      FILE.sha256 must be next to it
  --prefix DIR        install into DIR/bin and DIR/share/coevon (default: ~/.local)
  --no-modify-path    do not add DIR/bin to PATH in your shell's startup file
  --force             reinstall even if this version is already installed
  --uninstall         remove Coevon (asks first; add --yes to skip the question)
  --purge             with --uninstall: also delete saved maps, settings and caches
  -y, --yes           answer yes to questions
  -v, --verbose       show download addresses and checksums
  -h, --help          show this help

Environment: COEVON_VERSION, COEVON_PREFIX, COEVON_NO_MODIFY_PATH=1, and
COEVON_DOWNLOAD_BASE for a mirror of https://github.com/$REPO/releases/download
(files under <base>/v<version>/; give --version too if github.com is out of reach).
EOF
}

say() { printf '%s\n' "$*"; }
warn() { printf 'Warning: %s\n' "$*" >&2; }
die() {
    printf 'Error: %s\n' "$*" >&2
    exit 1
}
detail() {
    if [ "$VERBOSE" = 1 ]; then
        printf '  %s\n' "$*"
    fi
}

# Called only from the traps set in main. An install that stops before the new coevon took its place is undone here,
# so the user keeps the old installation, or an empty prefix.
# shellcheck disable=SC2317
cleanup() {
    set +e
    cleanup_undo=$UNDO
    UNDO=0
    if [ "$cleanup_undo" = 1 ]; then
        undo_files
    fi
    if [ -n "$CUR_TMP" ]; then
        rm -f "$CUR_TMP"
    fi
    if [ -n "$NEW_BIN" ]; then
        rm -f "$NEW_BIN"
    fi
    if [ -n "$LOCK" ]; then
        rmdir "$LOCK" 2>/dev/null
    fi
    if [ "$cleanup_undo" = 1 ]; then
        undo_dirs
    fi
    if [ -n "$TMP" ]; then
        rm -rf "$TMP"
    fi
    CUR_TMP=
    NEW_BIN=
    TMP=
    LOCK=
}

# Removes the files the unfinished install added, puts back the ones it replaced and takes out the PATH line it wrote.
# shellcheck disable=SC2317
undo_files() {
    if [ -f "$TMP/added" ]; then
        while IFS= read -r undo_rel; do
            rm -f "$PREFIX/$undo_rel"
        done <"$TMP/added"
    fi
    if [ -f "$TMP/saved" ]; then
        undo_n=0
        while IFS= read -r undo_rel; do
            undo_n=$((undo_n + 1))
            if cp -p "$TMP/saved.d/$undo_n" "$PREFIX/$undo_rel.coevon-old.$$"; then
                mv -f "$PREFIX/$undo_rel.coevon-old.$$" "$PREFIX/$undo_rel"
            else
                warn "could not put back $PREFIX/$undo_rel"
            fi
        done <"$TMP/saved"
    fi
    if [ "$RC_ADDED" = 1 ] && [ -f "$RC_FILE" ]; then
        drop_path_line "$RC_FILE" "$RC_CREATED" "$RC_LINE"
    fi
}

# Removes the folders the unfinished install created, deepest first, where they are empty again.
# shellcheck disable=SC2317
undo_dirs() {
    if [ -z "$TMP" ] || [ ! -f "$TMP/new_dirs" ]; then
        return 0
    fi
    # A folder's path is always longer than its parent's, so sorting by length puts children first.
    awk '{ print length($0) " " $0 }' "$TMP/new_dirs" | sort -rn | cut -d' ' -f2- >"$TMP/new_dirs.sorted"
    while IFS= read -r undo_dir; do
        rmdir "$undo_dir" 2>/dev/null
    done <"$TMP/new_dirs.sorted"
}

# note_new_dirs DIR: remembers the folders on the way to DIR that do not exist yet, for undo_dirs.
note_new_dirs() {
    new_dir=$1
    while [ ! -e "$new_dir" ] && [ ! -L "$new_dir" ] && [ "$new_dir" != / ] && [ "$new_dir" != . ]; do
        printf '%s\n' "$new_dir" >>"$TMP/new_dirs"
        new_dir=$(dirname "$new_dir")
    done
}

parse_args() {
    case ${COEVON_NO_MODIFY_PATH:-} in
    '' | 0 | false | no) ;;
    *) MODIFY_PATH=0 ;;
    esac
    while [ $# -gt 0 ]; do
        case $1 in
        --version | --archive | --prefix)
            if [ $# -lt 2 ]; then
                die "$1 needs a value"
            fi
            case $1 in
            --version) VERSION_REQ=$2 ;;
            --archive) ARCHIVE=$2 ;;
            --prefix) PREFIX=$2 ;;
            esac
            shift 2
            continue
            ;;
        --version=*) VERSION_REQ=${1#*=} ;;
        --archive=*) ARCHIVE=${1#*=} ;;
        --prefix=*) PREFIX=${1#*=} ;;
        --no-modify-path) MODIFY_PATH=0 ;;
        --uninstall) UNINSTALL=1 ;;
        --purge) PURGE=1 ;;
        --force) FORCE=1 ;;
        -y | --yes) YES=1 ;;
        -v | --verbose) VERBOSE=1 ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) die "unknown option $1 (see --help)" ;;
        esac
        shift
    done
    if [ "$PURGE" = 1 ] && [ "$UNINSTALL" = 0 ]; then
        die "--purge only goes with --uninstall"
    fi
    if [ "$UNINSTALL" = 1 ] && [ -n "$ARCHIVE" ]; then
        die "--archive does not go with --uninstall"
    fi
}

# Coevon's folders. The binary is a real file, not a link, so agent settings that name it stay valid after upgrades.
setup_prefix() {
    if [ -z "$PREFIX" ]; then
        if [ -z "${HOME:-}" ]; then
            die "HOME is not set; choose a folder with --prefix DIR"
        fi
        PREFIX=$HOME/.local
    fi
    case $PREFIX in
    /*) ;;
    *) die "--prefix needs an absolute path, not $PREFIX" ;;
    esac
    while [ "${PREFIX%/}" != "$PREFIX" ]; do
        PREFIX=${PREFIX%/}
    done
    if [ -z "$PREFIX" ]; then
        die "--prefix cannot be the root folder"
    fi
    BIN_DIR=$PREFIX/bin
    SHARE_DIR=$PREFIX/share/coevon
    RECEIPT=$SHARE_DIR/receipt
}

detect_os() {
    os_name=$(uname -s)
    case $os_name in
    Linux) OS=linux ;;
    Darwin) OS=macos ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT)
        die "this installer is for macOS and Linux. On Windows, run in PowerShell: irm $SITE/install.ps1 | iex"
        ;;
    *) die "Coevon has no build for $os_name. It runs on macOS, Linux and Windows." ;;
    esac
}

detect_arch() {
    arch_name=$(uname -m)
    case $arch_name in
    x86_64 | amd64) ARCH=x86_64 ;;
    aarch64 | arm64) ARCH=arm64 ;;
    *) die "Coevon has no build for $arch_name processors. It runs on x86_64 and arm64." ;;
    esac
    if [ "$OS" = macos ] && [ "$ARCH" = x86_64 ]; then
        # A shell running under Rosetta reports x86_64 on Apple silicon; the native build is the right one there.
        if [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || :)" = 1 ]; then
            ARCH=arm64
        fi
    fi
    LABEL=$OS-$ARCH
    case $LABEL in
    linux-x86_64) PLATFORM_NAME="Linux (x86_64)" ;;
    linux-arm64) PLATFORM_NAME="Linux (arm64)" ;;
    macos-arm64) PLATFORM_NAME="macOS (Apple silicon)" ;;
    macos-x86_64) PLATFORM_NAME="macOS (Intel)" ;;
    esac
}

check_macos_version() {
    if [ "$OS" != macos ] || ! command -v sw_vers >/dev/null 2>&1; then
        return 0
    fi
    mac_version=$(sw_vers -productVersion 2>/dev/null || :)
    mac_major=${mac_version%%.*}
    case $mac_major in
    '' | *[!0-9]*) return 0 ;;
    esac
    if [ "$mac_major" -lt 11 ]; then
        die "Coevon needs macOS 11 or later; this Mac has $mac_version."
    fi
}

# A version is 1.2.3, optionally followed by -label (1.2.3-rc.1). Anything else is refused before it reaches a path.
valid_version() {
    case $1 in
    '' | *[!0-9A-Za-z.-]*) return 1 ;;
    esac
    printf '%s\n' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'
}

pick_hasher() {
    if command -v sha256sum >/dev/null 2>&1; then
        HASHER=sha256sum
    elif command -v shasum >/dev/null 2>&1; then
        HASHER=shasum
    elif command -v openssl >/dev/null 2>&1; then
        HASHER=openssl
    else
        die "this installer needs sha256sum, shasum or openssl to check downloads"
    fi
}

# Prints the SHA-256 of a file as 64 lowercase hex digits. Reading stdin avoids any quoting of the file name.
sha256_of() {
    case $HASHER in
    sha256sum) hash_line=$(sha256sum <"$1") ;;
    shasum) hash_line=$(shasum -a 256 <"$1") ;;
    openssl) hash_line=$(openssl dgst -sha256 -r <"$1") ;;
    esac
    hash_value=$(printf '%s' "${hash_line%% *}" | tr 'A-F' 'a-f')
    case $hash_value in
    *[!0-9a-f]*) die "could not compute the SHA-256 of $1" ;;
    esac
    if [ ${#hash_value} -ne 64 ]; then
        die "could not compute the SHA-256 of $1"
    fi
    printf '%s\n' "$hash_value"
}

pick_downloader() {
    if command -v curl >/dev/null 2>&1; then
        DOWNLOADER=curl
    elif command -v wget >/dev/null 2>&1; then
        DOWNLOADER=wget
        # GNU wget can refuse redirects away from https; busybox wget has no such switch.
        WGET_HTTPS_ONLY=0
        if wget --help 2>&1 | grep -q -- '--https-only'; then
            WGET_HTTPS_ONLY=1
        fi
    else
        die "Coevon needs curl or wget to download. Install one, or download the archive and its .sha256 file yourself and run: sh install.sh --archive FILE"
    fi
    BASE=${COEVON_DOWNLOAD_BASE:-https://github.com/$REPO/releases/download}
    while [ "${BASE%/}" != "$BASE" ]; do
        BASE=${BASE%/}
    done
    case $BASE in
    https://*) ;;
    *) die "COEVON_DOWNLOAD_BASE must start with https://" ;;
    esac
}

# fetch URL FILE: https only, including redirects.
fetch() {
    case $1 in
    https://*) ;;
    *) die "refusing to download over anything but https: $1" ;;
    esac
    detail "GET $1"
    if [ "$DOWNLOADER" = curl ]; then
        curl --proto '=https' --proto-redir '=https' --tlsv1.2 -fsSL --retry 3 -o "$2" "$1"
    elif [ "$WGET_HTTPS_ONLY" = 1 ]; then
        wget --https-only --tries=3 -q -O "$2" "$1"
    else
        wget -q -O "$2" "$1"
    fi
}

# The latest release comes from GitHub's releases/latest redirect, which has no API rate limit.
resolve_version() {
    if [ "$VERSION_REQ" != latest ]; then
        VERSION=${VERSION_REQ#v}
        if ! valid_version "$VERSION"; then
            die "--version expects a version such as 1.2.0, not $VERSION_REQ"
        fi
        return 0
    fi
    latest_url=https://github.com/$REPO/releases/latest
    detail "GET $latest_url"
    if [ "$DOWNLOADER" = curl ]; then
        latest_final=$(curl --proto '=https' --proto-redir '=https' --tlsv1.2 -fsSLI --retry 3 -o /dev/null \
            -w '%{url_effective}' "$latest_url" 2>/dev/null || :)
    else
        latest_final=$(wget -S --spider "$latest_url" 2>&1 | tr -d '\r' |
            sed -n 's/^ *[Ll]ocation: *\([^ ]*\).*/\1/p' | grep '/releases/tag/' | tail -n 1 || :)
    fi
    case $latest_final in
    */releases/tag/v*) ;;
    *) die "could not find the latest Coevon release. Choose one with --version X: https://github.com/$REPO/releases" ;;
    esac
    VERSION=${latest_final##*/releases/tag/v}
    if ! valid_version "$VERSION"; then
        die "the latest release has an unexpected name"
    fi
}

# --archive FILE: the version and platform come from the file name, which must be the one the release published.
archive_version() {
    case $ARCHIVE in
    /*) ;;
    *) ARCHIVE=$(pwd)/$ARCHIVE ;;
    esac
    if [ ! -f "$ARCHIVE" ]; then
        die "no file at $ARCHIVE"
    fi
    if [ ! -f "$ARCHIVE.sha256" ]; then
        die "$ARCHIVE.sha256 is missing; download it from the same release"
    fi
    archive_base=${ARCHIVE##*/}
    case $archive_base in
    Coevon-*.tar.gz) ;;
    *) die "--archive expects a file named Coevon-<version>-<platform>.tar.gz" ;;
    esac
    archive_rest=${archive_base#Coevon-}
    archive_rest=${archive_rest%.tar.gz}
    case $archive_rest in
    *-"$LABEL") ;;
    *) die "$archive_base is not the $LABEL build this computer needs" ;;
    esac
    VERSION=${archive_rest%-"$LABEL"}
    if ! valid_version "$VERSION"; then
        die "$archive_base does not name a Coevon version"
    fi
    ARCHIVE_FILE=$ARCHIVE
    SUM_FILE=$ARCHIVE.sha256
}

download_release() {
    release_name=Coevon-$VERSION-$LABEL.tar.gz
    release_url=$BASE/v$VERSION/$release_name
    say "Downloading Coevon $VERSION for $PLATFORM_NAME"
    if ! fetch "$release_url.sha256" "$TMP/$release_name.sha256"; then
        die "Coevon $VERSION has no download for $PLATFORM_NAME, or the download site could not be reached. Releases: https://github.com/$REPO/releases"
    fi
    if ! fetch "$release_url" "$TMP/$release_name"; then
        die "could not download $release_url"
    fi
    ARCHIVE_FILE=$TMP/$release_name
    SUM_FILE=$TMP/$release_name.sha256
}

# check_archive ARCHIVE SUMFILE: the .sha256 line must name this archive, and the archive must match it.
check_archive() {
    sum_name=${1##*/}
    sum_line=$(head -n 1 "$2" | tr -d '\r')
    sum_want=${sum_line%% *}
    case $sum_line in
    "$sum_want  $sum_name" | "$sum_want *$sum_name") ;;
    *) die "$2 is not the checksum file of $sum_name" ;;
    esac
    sum_want=$(printf '%s' "$sum_want" | tr 'A-F' 'a-f')
    sum_got=$(sha256_of "$1")
    detail "SHA-256 $sum_got"
    if [ "$sum_got" != "$sum_want" ]; then
        die "$sum_name does not match its published SHA-256 checksum. Nothing was changed."
    fi
    say "Verified download"
}

# Lists, unpacks and checks the archive: one top folder, no absolute or .. names, no links, every file in SHA256SUMS.
unpack() {
    TOP=Coevon-$VERSION-$LABEL
    if ! tar -tzf "$ARCHIVE_FILE" >"$TMP/entries"; then
        die "could not read ${ARCHIVE_FILE##*/}"
    fi
    while IFS= read -r entry; do
        case $entry in
        "$TOP" | "$TOP"/ | "$TOP"/*) ;;
        *) die "unexpected file in the archive: $entry" ;;
        esac
        case /$entry/ in
        */../* | */./*) die "unsafe path in the archive: $entry" ;;
        esac
    done <"$TMP/entries"
    # The first column of a verbose listing is the entry type in GNU tar, bsdtar and busybox alike.
    if tar -tvzf "$ARCHIVE_FILE" | cut -c1 | grep -qv '^[-d]$'; then
        die "the archive holds links or special files; refusing it"
    fi
    mkdir "$TMP/x"
    if ! tar -xzf "$ARCHIVE_FILE" -C "$TMP/x"; then
        die "could not unpack ${ARCHIVE_FILE##*/}"
    fi
    odd=$(find "$TMP/x" ! -type d ! -type f -print | head -n 1)
    if [ -n "$odd" ]; then
        die "the archive holds links or special files; refusing it"
    fi
    PAYLOAD=$TMP/x/$TOP
    if [ ! -f "$PAYLOAD/SHA256SUMS" ]; then
        die "the archive has no SHA256SUMS"
    fi
    : >"$TMP/files"
    listed=0
    while IFS= read -r line; do
        want=${line%%  *}
        rel=${line#*  }
        if [ "$want" = "$line" ] || [ -z "$rel" ] || [ ${#want} -ne 64 ]; then
            die "SHA256SUMS in the archive is malformed"
        fi
        case $want in
        *[!0-9a-f]*) die "SHA256SUMS in the archive is malformed" ;;
        esac
        case /$rel/ in
        //* | */../* | */./*) die "unsafe path in SHA256SUMS: $rel" ;;
        esac
        if [ ! -f "$PAYLOAD/$rel" ]; then
            die "the archive is missing $rel"
        fi
        if [ "$(sha256_of "$PAYLOAD/$rel")" != "$want" ]; then
            die "$rel does not match SHA256SUMS. Nothing was changed."
        fi
        printf '%s\n' "$rel" >>"$TMP/files"
        listed=$((listed + 1))
    done <"$PAYLOAD/SHA256SUMS"
    present=$(cd "$PAYLOAD" && find . -type f ! -path ./SHA256SUMS | wc -l | tr -d ' ')
    if [ "$present" -ne "$listed" ]; then
        die "the archive holds files that SHA256SUMS does not list"
    fi
    if ! grep -qx coevon "$TMP/files"; then
        die "the archive has no coevon program"
    fi
    CBM_REL=$(grep -E '^tools/cbm-[0-9][0-9.]*/codebase-memory-mcp$' "$TMP/files" | head -n 1 || :)
    if [ -z "$CBM_REL" ]; then
        die "the archive has no code reader"
    fi
}

receipt_get() {
    sed -n "s/^$1=//p" "$RECEIPT" | head -n 1
}

already_installed() {
    if [ "$FORCE" = 1 ] || [ ! -f "$RECEIPT" ] || [ ! -f "$BIN_DIR/coevon" ]; then
        return 1
    fi
    if [ "$(receipt_get version)" != "$VERSION" ] || [ "$(receipt_get platform)" != "$LABEL" ]; then
        return 1
    fi
    if [ "$(sha256_of "$BIN_DIR/coevon")" != "$(receipt_get bin_sha256)" ]; then
        return 1
    fi
    installed_cbm=$(receipt_get cbm)
    case /$installed_cbm/ in
    //* | */../*) return 1 ;;
    esac
    if [ -z "$installed_cbm" ] || [ ! -f "$PREFIX/$installed_cbm" ]; then
        return 1
    fi
    # The libraries of the window came later than Coevon itself: it can have its place in the menu now.
    if [ "$OS" = linux ] && grep -qx 'file=bin/coevon-desktop' "$RECEIPT" && [ ! -f "$PREFIX/$ENTRY" ] &&
        [ -z "$(window_needs "$BIN_DIR/coevon-desktop")" ]; then
        return 1
    fi
    [ "$(sha256_of "$PREFIX/$installed_cbm")" = "$(receipt_get cbm_sha256)" ]
}

take_lock() {
    lock_path=$PREFIX/share/coevon.lock
    if mkdir "$lock_path" 2>/dev/null; then
        LOCK=$lock_path
    else
        die "another Coevon installer is running. If none is, remove $lock_path and try again."
    fi
}

# Copies a file next to its destination, then renames it over the old one: a running coevon or code reader keeps the
# file it started from, and nobody ever sees half a file.
put_file() {
    put_dir=$(dirname "$2")
    note_new_dirs "$put_dir"
    mkdir -p "$put_dir"
    CUR_TMP=$put_dir/.coevon-put.$$
    cp "$1" "$CUR_TMP"
    chmod "$3" "$CUR_TMP"
    mv -f "$CUR_TMP" "$2"
    CUR_TMP=
}

# The window's place in the menu of a Linux desktop, and its picture there.
ENTRY=share/applications/io.github.rockpunkgod.Coevon.desktop
ICON=share/icons/hicolor/256x256/apps/io.github.rockpunkgod.Coevon.png

# window_needs FILE: what this computer lacks to show the window, or nothing. The command line needs none of it.
window_needs() {
    if [ "$OS" != linux ] || [ ! -f "$1" ]; then
        return 0
    fi
    if ! command -v ldd >/dev/null 2>&1; then
        printf 'GTK 4\n'
        return 0
    fi
    if needs=$(ldd "$1" 2>&1); then
        printf '%s\n' "$needs" | sed -n 's/^[[:space:]]*\([^ ]*\) => not found.*/\1/p; s/.*version `\([^'"'"']*\)'"'"' not found.*/\1/p' | sort -u | tr '\n' ' '
    else
        printf 'the GNU C library\n'
    fi
}

# put_share REL SOURCE MODE [SHA256]: puts one file under the prefix and keeps what an undo needs: a new file is
# listed, a file it replaces is saved first. A file that already has the wanted bytes is left in place, so upgrades
# that keep the same code reader neither copy nor save it.
put_share() {
    share_dest=$PREFIX/$1
    if [ -f "$share_dest" ]; then
        if [ -n "${4:-}" ] && [ "$(sha256_of "$share_dest")" = "$4" ] && chmod "$3" "$share_dest" 2>/dev/null; then
            return 0
        fi
        mkdir -p "$TMP/saved.d"
        cp -p "$share_dest" "$TMP/saved.d/$((SAVED + 1))"
        SAVED=$((SAVED + 1))
        printf '%s\n' "$1" >>"$TMP/saved"
    else
        printf '%s\n' "$1" >>"$TMP/added"
    fi
    put_file "$2" "$share_dest" "$3"
}

# Tries the new coevon, then puts the shared files in place. Until commit_install renames the new coevon over the old
# one, any exit undoes all of this (see cleanup).
install_files() {
    UNDO=1
    note_new_dirs "$BIN_DIR"
    note_new_dirs "$SHARE_DIR"
    if ! mkdir -p "$BIN_DIR" "$SHARE_DIR" 2>/dev/null || [ ! -w "$BIN_DIR" ] || [ ! -w "$SHARE_DIR" ]; then
        die "cannot write to $PREFIX. Choose a folder you own with --prefix DIR (no sudo needed)."
    fi
    take_lock
    for own in coevon coevon-host coevon-desktop; do
        if [ -e "$BIN_DIR/$own" ] && [ "$FORCE" = 0 ] && ! grep -qxF "file=bin/$own" "$RECEIPT" 2>/dev/null; then
            die "$BIN_DIR/$own exists but was not installed by this script. Remove it, choose another --prefix, or use --force to replace it."
        fi
    done

    # Try the new coevon in the folder it will run from before anything else changes, so a build that cannot run
    # here (another platform, a home folder mounted noexec) leaves everything as it was. --version needs no reader.
    NEW_BIN=$BIN_DIR/.coevon-new.$$
    cp "$PAYLOAD/coevon" "$NEW_BIN"
    chmod 755 "$NEW_BIN"
    if [ "$OS" = macos ]; then
        xattr -d com.apple.quarantine "$NEW_BIN" 2>/dev/null || :
    fi
    started=$("$NEW_BIN" --version </dev/null 2>&1 || :)
    if [ "$started" != "coevon $VERSION" ]; then
        die "the new coevon does not run on this computer: $started. Nothing was changed."
    fi

    if [ -f "$RECEIPT" ]; then
        cp "$RECEIPT" "$TMP/old_receipt"
    fi
    : >"$TMP/installed"
    while IFS= read -r line; do
        rel=${line#*  }
        if [ "$rel" = coevon ]; then
            continue
        fi
        dest=share/coevon/$rel
        mode=644
        case $rel in
        coevon-host | coevon-desktop)
            dest=bin/$rel
            mode=755
            ;;
        "$CBM_REL" | Coevon.app/Contents/MacOS/*) mode=755 ;;
        esac
        put_share "$dest" "$PAYLOAD/$rel" "$mode" "${line%%  *}"
        printf 'file=%s\n' "$dest" >>"$TMP/installed"
    done <"$PAYLOAD/SHA256SUMS"
    printf 'file=bin/coevon\n' >>"$TMP/installed"
    install_window
    if [ "$OS" = macos ]; then
        # Only matters for an archive downloaded in a browser. The code reader is never re-signed: Coevon checks its bytes.
        xattr -dr com.apple.quarantine "$SHARE_DIR" 2>/dev/null || :
    fi
}

# Gives the window its place in the menu, where it can run. Without its libraries, everything else is installed all the same.
install_window() {
    if [ -d "$PAYLOAD/Coevon.app" ]; then
        WINDOW=app
        return 0
    fi
    if [ ! -f "$PAYLOAD/coevon-desktop" ]; then
        return 0
    fi
    WINDOW_NEEDS=$(window_needs "$PAYLOAD/coevon-desktop")
    if [ -n "$WINDOW_NEEDS" ]; then
        WINDOW=needs
        return 0
    fi
    WINDOW=entry
    # A quoted Exec takes any path; these four characters are escaped in it.
    entry_exec=$(printf '%s' "$BIN_DIR/coevon-desktop" | sed 's/[\\"`$]/\\\\&/g; s/%/%%/g')
    awk -v exec="$entry_exec" '/^Exec=/ { print "Exec=\"" exec "\" %f"; next } { print }' \
        "$PAYLOAD/desktop/io.github.rockpunkgod.Coevon.desktop" >"$TMP/entry"
    put_share "$ENTRY" "$TMP/entry" 644
    put_share "$ICON" "$PAYLOAD/desktop/io.github.rockpunkgod.Coevon.png" 644
    printf 'file=%s\nfile=%s\n' "$ENTRY" "$ICON" >>"$TMP/installed"
}

# On a Mac the window goes where the Finder and Spotlight look for programs, unless Coevon was put somewhere special.
pick_app_dir() {
    if [ "$WINDOW" != app ] || [ -z "${HOME:-}" ] || [ "$PREFIX" != "$HOME/.local" ]; then
        return 0
    fi
    APP_DIR=$HOME/Applications/Coevon.app
    if [ -e "$APP_DIR" ] && [ "$FORCE" = 0 ] && { [ ! -f "$RECEIPT" ] || [ "$(receipt_get app)" != "$APP_DIR" ]; }; then
        warn "kept the $APP_DIR that was already there; this one is $SHARE_DIR/Coevon.app"
        APP_DIR=
    fi
}
place_app() {
    if [ -z "$APP_DIR" ]; then
        return 0
    fi
    app_new=$HOME/Applications/.Coevon-new.$$.app
    app_old=$HOME/Applications/.Coevon-old.$$.app
    if mkdir -p "$HOME/Applications" && cp -R "$SHARE_DIR/Coevon.app" "$app_new" &&
        { [ ! -e "$APP_DIR" ] || mv "$APP_DIR" "$app_old"; } && mv "$app_new" "$APP_DIR"; then
        rm -rf "$app_old"
    else
        rm -rf "$app_new"
        if [ -e "$app_old" ] && [ ! -e "$APP_DIR" ]; then
            mv "$app_old" "$APP_DIR"
        fi
        warn "could not put the window in $HOME/Applications; open $SHARE_DIR/Coevon.app instead"
    fi
}

# The new coevon takes the old one's place in one rename, and from then on the install stands. Files the previous
# release had and this one does not are removed only after that.
commit_install() {
    if ! mv -f "$NEW_BIN" "$BIN_DIR/coevon"; then
        die "could not put the new coevon in $BIN_DIR. Nothing was changed."
    fi
    NEW_BIN=
    UNDO=0
    if [ -f "$TMP/old_receipt" ]; then
        grep '^file=' "$TMP/old_receipt" >"$TMP/old" || :
        while IFS= read -r old; do
            case /$old/ in
            */../*) continue ;;
            esac
            if ! grep -qxF "$old" "$TMP/installed"; then
                rm -f "$PREFIX/${old#file=}"
            fi
        done <"$TMP/old"
        (cd "$SHARE_DIR" && find . -depth -type d -exec rmdir {} \; 2>/dev/null) || :
    fi
}

# Adds the bin folder to PATH in the startup file of the user's shell, once, with a marked line.
ensure_path() {
    if [ -f "$RECEIPT" ]; then
        RC_FILE=$(receipt_get rc_file)
        RC_CREATED=$(receipt_get rc_created)
        if [ -n "$RC_FILE" ] && { [ ! -f "$RC_FILE" ] || ! grep -qF "$MARK" "$RC_FILE"; }; then
            RC_FILE=
        fi
        if [ -z "$RC_FILE" ] || [ "$RC_CREATED" != 1 ]; then
            RC_CREATED=0
        fi
    fi
    case ":${PATH:-}:" in
    *":$BIN_DIR:"*) return 0 ;;
    esac
    PATH_NOTE="export PATH=\"$BIN_DIR:\$PATH\""
    if [ "$MODIFY_PATH" = 0 ] || [ -z "${HOME:-}" ]; then
        return 0
    fi
    case $BIN_DIR in
    *[\"\$\`\\]*) return 0 ;;
    esac
    shown_dir=$BIN_DIR
    case $BIN_DIR in
    "$HOME"/*) shown_dir="\$HOME/${BIN_DIR#"$HOME"/}" ;;
    esac
    case ${SHELL:-} in
    */zsh)
        rc_target=${ZDOTDIR:-$HOME}/.zshrc
        rc_line="export PATH=\"$shown_dir:\$PATH\" $MARK"
        ;;
    */bash)
        if [ "$OS" = macos ]; then
            # Terminal starts login shells, and a bash login shell reads only the first of these files that exists;
            # creating ~/.bash_profile next to a ~/.profile would make bash skip the user's ~/.profile.
            rc_target=$HOME/.bash_profile
            for rc_try in "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.profile"; do
                if [ -f "$rc_try" ]; then
                    rc_target=$rc_try
                    break
                fi
            done
        else
            rc_target=$HOME/.bashrc
        fi
        rc_line="export PATH=\"$shown_dir:\$PATH\" $MARK"
        ;;
    */fish)
        rc_target=${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/coevon.fish
        rc_line="contains -- \"$shown_dir\" \$PATH; or set -gx PATH \"$shown_dir\" \$PATH $MARK"
        ;;
    *)
        rc_target=$HOME/.profile
        rc_line="export PATH=\"$shown_dir:\$PATH\" $MARK"
        ;;
    esac
    if [ -f "$rc_target" ] && grep -qxF "$rc_line" "$rc_target"; then
        if [ "$RC_FILE" != "$rc_target" ]; then
            RC_CREATED=0
        fi
        RC_FILE=$rc_target
        return 0
    fi
    rc_new=0
    if [ ! -e "$rc_target" ]; then
        rc_new=1
    fi
    note_new_dirs "$(dirname "$rc_target")"
    if ! mkdir -p "$(dirname "$rc_target")" 2>/dev/null || ! printf '\n%s\n' "$rc_line" >>"$rc_target" 2>/dev/null; then
        warn "could not update $rc_target"
        return 0
    fi
    # Recorded so that an undone install takes the line out again, and uninstall deletes a file it created.
    RC_FILE=$rc_target
    RC_LINE=$rc_line
    RC_ADDED=1
    RC_CREATED=$rc_new
    say "Added $BIN_DIR to PATH in $rc_target (the line marked '$MARK')."
}

# drop_path_line FILE CREATED [LINE]: removes LINE, or every line with the mark, and the blank line put before it,
# writing FILE back in place to keep links and modes. A file the installer created is deleted once nothing else is
# in it, so ~/.bash_profile does not stay behind to hide ~/.profile from bash.
drop_path_line() {
    case $1 in
    */fish/conf.d/coevon.fish)
        rm -f "$1"
        return 0
        ;;
    esac
    if awk -v mark="$MARK" -v line="${3:-}" '
        (line != "" && $0 == line) || (line == "" && index($0, mark) > 0) { held = 0; next }
        held { print ""; held = 0 }
        $0 == "" { held = 1; next }
        { print }
        END { if (held) print "" }' "$1" >"$TMP/rc"; then
        cat "$TMP/rc" >"$1"
    else
        warn "could not edit $1; remove the line marked '$MARK' yourself"
        return 0
    fi
    if [ "$2" = 1 ] && [ ! -s "$1" ]; then
        rm -f "$1"
    fi
}

write_receipt() {
    {
        printf '# Coevon installation. The uninstaller removes only the files listed here.\n'
        printf 'version=%s\n' "$VERSION"
        printf 'platform=%s\n' "$LABEL"
        printf 'prefix=%s\n' "$PREFIX"
        printf 'bin_sha256=%s\n' "$(sha256_of "$NEW_BIN")"
        printf 'cbm=share/coevon/%s\n' "$CBM_REL"
        printf 'cbm_sha256=%s\n' "$(sha256_of "$SHARE_DIR/$CBM_REL")"
        printf 'rc_file=%s\n' "$RC_FILE"
        printf 'rc_created=%s\n' "$RC_CREATED"
        printf 'app=%s\n' "$APP_DIR"
        cat "$TMP/installed"
    } >"$TMP/receipt"
    put_share share/coevon/receipt "$TMP/receipt" 644
}

check_environment() {
    if [ "$OS" = macos ]; then
        # /usr/bin/git without the Command Line Tools opens an install dialog, so it is never run here.
        git_path=$(command -v git 2>/dev/null || :)
        if [ -z "$git_path" ] || { [ "$git_path" = /usr/bin/git ] && ! xcode-select -p >/dev/null 2>&1; }; then
            warn "Git is not installed. Coevon maps plain folders without it but needs it for Git checkouts: xcode-select --install"
        fi
    elif ! command -v git >/dev/null 2>&1; then
        warn "Git is not installed. Coevon maps plain folders without it but needs it for Git checkouts."
    fi
    other=$(command -v coevon 2>/dev/null || :)
    if [ -n "$other" ] && [ "$other" != "$BIN_DIR/coevon" ] && [ -z "$PATH_NOTE" ]; then
        warn "another coevon comes first on your PATH: $other"
    fi
}

next_steps() {
    say ""
    say "Coevon $VERSION is installed: $BIN_DIR/coevon"
    if [ -n "$PATH_NOTE" ]; then
        if [ -n "$RC_FILE" ]; then
            say "Open a new terminal, or run this first:  $PATH_NOTE"
        else
            say "Add Coevon to your PATH:  $PATH_NOTE"
        fi
    fi
    say ""
    case $WINDOW in
    entry) say "Coevon is in your applications menu, or run:  coevon-desktop" ;;
    app) say "Open the window:  open \"${APP_DIR:-$SHARE_DIR/Coevon.app}\"" ;;
    needs)
        say "The window needs GTK 4.14 and libadwaita 1.5 or later (missing: $WINDOW_NEEDS). The command line works without them."
        say "  Ubuntu 24.04, Debian 13:  sudo apt install libgtk-4-1 libadwaita-1-0"
        say "  Fedora:                   sudo dnf install gtk4 libadwaita"
        say "Then run this installer again."
        ;;
    esac
    say ""
    say "  coevon map .        draw this folder's code and open the map in your browser"
    say "  coevon mcp-config   connect Claude Code, Codex and Cursor"
    say ""
    if [ "$PREFIX" = "${HOME:-}/.local" ]; then
        say "To uninstall:  curl -fsSL $SITE/install.sh | sh -s -- --uninstall"
    else
        say "To uninstall:  curl -fsSL $SITE/install.sh | sh -s -- --uninstall --prefix \"$PREFIX\""
    fi
}

# confirm QUESTION: yes with --yes, otherwise ask on the terminal (stdin is this script when piped from curl).
confirm() {
    if [ "$YES" = 1 ]; then
        return 0
    fi
    if (: </dev/tty) 2>/dev/null; then
        printf '%s [y/N] ' "$1" >/dev/tty
        answer=
        read -r answer </dev/tty || :
        case $answer in
        [Yy] | [Yy][Ee][Ss]) return 0 ;;
        esac
        return 1
    fi
    die "nobody can answer here; re-run with --yes to confirm"
}

# Folders that hold saved maps, settings and caches. They are not under the prefix and stay unless --purge.
data_dirs() {
    if [ -n "${COEVON_HOME:-}" ]; then
        printf '%s\n' "$COEVON_HOME"
        return 0
    fi
    if [ -z "${HOME:-}" ]; then
        return 0
    fi
    if [ "$OS" = macos ]; then
        printf '%s\n' "$HOME/Library/Application Support/Coevon" "$HOME/Library/Caches/Coevon"
        return 0
    fi
    state_home=${XDG_STATE_HOME:-}
    case $state_home in
    /*) ;;
    *) state_home=$HOME/.local/state ;;
    esac
    cache_home=${XDG_CACHE_HOME:-}
    case $cache_home in
    /*) ;;
    *) cache_home=$HOME/.cache ;;
    esac
    printf '%s\n' "$state_home/coevon" "$cache_home/coevon"
    if [ -z "${COEVON_MAPS:-}" ]; then
        printf '%s\n' "$HOME/Coevon/maps"
    fi
}

# A folder may be purged only if removing it cannot take the home folder, the prefix or the system with it.
purgeable() {
    case $1 in
    /?*) ;;
    *) return 1 ;;
    esac
    if [ -z "${HOME:-}" ]; then
        return 1
    fi
    case "$HOME/" in
    "$1"/*) return 1 ;;
    esac
    case "$PREFIX/" in
    "$1"/*) return 1 ;;
    esac
    if [ -n "${COEVON_HOME:-}" ] && [ "$1" = "$COEVON_HOME" ]; then
        case ${1##*/} in
        *[Cc][Oo][Ee][Vv][Oo][Nn]*) ;;
        *) return 1 ;;
        esac
    fi
    return 0
}

uninstall() {
    if [ ! -f "$RECEIPT" ]; then
        if [ -e "$BIN_DIR/coevon" ]; then
            die "$BIN_DIR/coevon was not installed by this script; remove it yourself."
        fi
        say "Coevon is not installed in $PREFIX."
        return 0
    fi
    RC_FILE=$(receipt_get rc_file)
    RC_CREATED=$(receipt_get rc_created)
    say "This removes Coevon from $PREFIX:"
    say "  $BIN_DIR/coevon"
    say "  $SHARE_DIR"
    if grep -qx 'file=bin/coevon-host' "$RECEIPT"; then
        say "  the window and its background service"
    fi
    APP_DIR=$(receipt_get app)
    if [ -n "$APP_DIR" ]; then
        say "  $APP_DIR"
    fi
    if [ -n "$RC_FILE" ]; then
        say "  the line marked '$MARK' in $RC_FILE"
    fi
    if [ "$PURGE" = 1 ]; then
        say "  and your saved maps, settings and caches"
    fi
    if ! confirm "Remove Coevon?"; then
        die "nothing was removed"
    fi
    TMP=$(mktemp -d "$TMP_BASE/coevon.XXXXXX")
    take_lock
    if [ -x "$BIN_DIR/coevon" ]; then
        # Agents would otherwise keep starting a program that is gone.
        if [ "$VERBOSE" = 1 ]; then
            "$BIN_DIR/coevon" mcp-config --remove --client all --yes </dev/null || :
        elif ! "$BIN_DIR/coevon" mcp-config --remove --client all --yes </dev/null 2>/dev/null; then
            warn "could not remove Coevon from your coding agents' settings; look for a 'coevon' entry there"
        fi
    fi
    if [ -f "$BIN_DIR/coevon" ]; then
        if [ "$FORCE" = 1 ] || [ "$(sha256_of "$BIN_DIR/coevon")" = "$(receipt_get bin_sha256)" ]; then
            rm -f "$BIN_DIR/coevon"
        else
            warn "kept $BIN_DIR/coevon: it changed after it was installed (use --force to remove it anyway)"
        fi
    fi
    # The app only from the one place the installer puts it, whatever the receipt says.
    if [ -n "$APP_DIR" ] && [ "$APP_DIR" = "${HOME:-}/Applications/Coevon.app" ]; then
        rm -rf "$APP_DIR"
    fi
    grep '^file=' "$RECEIPT" | grep -vx 'file=bin/coevon' >"$TMP/old" || :
    while IFS= read -r old; do
        case /$old/ in
        */../*) continue ;;
        esac
        rm -f "$PREFIX/${old#file=}"
    done <"$TMP/old"
    rm -f "$RECEIPT"
    (cd "$SHARE_DIR" && find . -depth -type d -exec rmdir {} \; 2>/dev/null) || :
    rmdir "$SHARE_DIR" 2>/dev/null || :
    rmdir "$LOCK" 2>/dev/null || :
    LOCK=
    if [ -n "$RC_FILE" ] && [ -f "$RC_FILE" ]; then
        drop_path_line "$RC_FILE" "$RC_CREATED"
    fi
    data_dirs >"$TMP/data"
    while IFS= read -r data; do
        if [ ! -e "$data" ]; then
            continue
        fi
        if [ "$PURGE" = 1 ] && purgeable "$data"; then
            rm -rf "$data"
        else
            say "Kept: $data"
        fi
    done <"$TMP/data"
    if [ "$PURGE" = 1 ] && [ "$OS" = linux ] && [ -n "${HOME:-}" ] && [ -z "${COEVON_HOME:-}" ] &&
        [ -z "${COEVON_MAPS:-}" ]; then
        rmdir "$HOME/Coevon" 2>/dev/null || :
    fi
    if [ -n "${COEVON_MAPS:-}" ] && [ -e "$COEVON_MAPS" ]; then
        say "Kept: $COEVON_MAPS"
    fi
    say "Coevon was removed."
}

main() {
    parse_args "$@"
    setup_prefix
    TMP_BASE=${TMPDIR:-/tmp}
    while [ "${TMP_BASE%/}" != "$TMP_BASE" ]; do
        TMP_BASE=${TMP_BASE%/}
    done
    TMP_BASE=${TMP_BASE:-/}
    trap cleanup EXIT
    trap 'cleanup; exit 129' HUP
    trap 'cleanup; exit 130' INT
    trap 'cleanup; exit 143' TERM
    detect_os
    pick_hasher
    if [ "$UNINSTALL" = 1 ]; then
        uninstall
        return 0
    fi
    detect_arch
    check_macos_version
    if [ -n "$ARCHIVE" ]; then
        archive_version
    else
        pick_downloader
        resolve_version
    fi
    detail "prefix $PREFIX"
    if already_installed; then
        say "Coevon $VERSION is already installed in $PREFIX."
        case ":${PATH:-}:" in
        *":$BIN_DIR:"*) ;;
        *) say "Add it to your PATH:  export PATH=\"$BIN_DIR:\$PATH\"" ;;
        esac
        return 0
    fi
    TMP=$(mktemp -d "$TMP_BASE/coevon.XXXXXX")
    detail "working in $TMP"
    if [ -z "$ARCHIVE" ]; then
        download_release
    fi
    check_archive "$ARCHIVE_FILE" "$SUM_FILE"
    unpack
    install_files
    ensure_path
    pick_app_dir
    write_receipt
    commit_install
    place_app
    check_environment
    next_steps
}

main "$@"
