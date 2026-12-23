#!/bin/sh
# The stand-in commands and the test helpers are called through "$@" and from the sourced installer, which ShellCheck
# cannot follow.
# shellcheck disable=SC2317,SC2329
#
# Tests for install.sh that need no network and no real release: platform detection, version and argument checks,
# the latest-release lookup, archive checks, install, re-install, upgrade, undoing a failed install, PATH lines on
# Linux and macOS, and uninstall, all against fake releases in a temporary folder. uname, sysctl, curl and wget are
# replaced by shell functions.
#   sh packaging/install/test_install.sh      (CI also runs it with dash, bash and busybox sh)
# PYTHON names a Python 3 for the archive cases that need odd tar entries (default python3; skipped without one).
set -u
unset COEVON_VERSION COEVON_PREFIX COEVON_HOME COEVON_MAPS COEVON_NO_MODIFY_PATH COEVON_DOWNLOAD_BASE
# The startup-file and data folder choices follow these; CI runners set some of them.
unset ZDOTDIR XDG_CONFIG_HOME XDG_STATE_HOME XDG_CACHE_HOME

here=$(cd "$(dirname "$0")" && pwd)
script=$here/install.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/coevon-test.XXXXXX")
trap 'rm -rf "$work"' EXIT
failures=0
checks=0
out=

pass() {
    checks=$((checks + 1))
    printf 'ok    %s\n' "$1"
}
fail() {
    checks=$((checks + 1))
    failures=$((failures + 1))
    printf 'FAIL  %s\n' "$1"
    if [ -n "${2:-}" ]; then
        printf '%s\n' "$2" | sed 's/^/      /'
    fi
}
# expect NAME COMMAND...: COMMAND must succeed. $out is shown when it does not.
expect() {
    expect_name=$1
    shift
    if "$@"; then
        pass "$expect_name"
    else
        fail "$expect_name" "$out"
    fi
}
# refused NAME TEXT COMMAND...: COMMAND must fail and say TEXT.
refused() {
    refused_name=$1
    refused_text=$2
    shift 2
    if out=$("$@" 2>&1); then
        fail "$refused_name" "$out"
    elif contains "$out" "$refused_text"; then
        pass "$refused_name"
    else
        fail "$refused_name" "$out"
    fi
}
contains() {
    case $1 in
    *"$2"*) return 0 ;;
    esac
    return 1
}
absent() {
    for absent_path in "$@"; do
        if [ -e "$absent_path" ]; then
            return 1
        fi
    done
}
same_file() {
    [ "$(hash_of "$1")" = "$(hash_of "$2")" ]
}
# snapshot DIR: every path under DIR, with the SHA-256 of each file, to show that a failed install changed nothing.
snapshot() {
    (cd "$1" && find . | LC_ALL=C sort | while IFS= read -r snap_path; do
        if [ -f "$snap_path" ]; then
            printf '%s %s\n' "$(hash_of "$snap_path")" "$snap_path"
        else
            printf 'folder %s\n' "$snap_path"
        fi
    done)
}

if [ "$(tail -n 1 "$script")" != 'main "$@"' ]; then
    echo 'install.sh must end with: main "$@"'
    exit 1
fi
# Everything but the call to main, so the tests can call single functions.
sed '$d' "$script" >"$work/lib.sh"

if command -v sha256sum >/dev/null 2>&1; then
    hash_of() { sha256sum <"$1" | cut -d' ' -f1; }
else
    hash_of() { shasum -a 256 <"$1" | cut -d' ' -f1; }
fi

# run OS ARCH TRANSLATED COMMAND...: runs COMMAND in a subshell that loaded install.sh with a pretend computer.
run() {
    (
        fake_os=$1
        fake_arch=$2
        fake_translated=$3
        shift 3
        uname() {
            case $1 in
            -s) printf '%s\n' "$fake_os" ;;
            -m) printf '%s\n' "$fake_arch" ;;
            esac
        }
        sysctl() { printf '%s\n' "$fake_translated"; }
        sw_vers() { printf '14.5\n'; }
        xattr() { :; }
        # shellcheck disable=SC1091
        . "$work/lib.sh"
        "$@"
    )
}
label_of() {
    detect_os
    detect_arch
    printf '%s\n' "$LABEL"
}

# --- platform detection -------------------------------------------------------------------------------------------
for case_line in "Linux x86_64 0 linux-x86_64" "Linux amd64 0 linux-x86_64" "Linux aarch64 0 linux-arm64" \
    "Darwin arm64 0 macos-arm64" "Darwin x86_64 1 macos-arm64" "Darwin x86_64 0 macos-x86_64"; do
    # shellcheck disable=SC2086
    set -- $case_line
    out=$(run "$1" "$2" "$3" label_of 2>&1)
    expect "detect $1 $2 (translated=$3) as $4" [ "$out" = "$4" ]
done
refused "riscv64 is refused" "x86_64 and arm64" run Linux riscv64 0 label_of
refused "FreeBSD is refused" "no build for FreeBSD" run FreeBSD amd64 0 label_of
refused "Windows shells are sent to install.ps1" "install.ps1" run MINGW64_NT-10.0 x86_64 0 label_of

# --- versions and arguments ---------------------------------------------------------------------------------------
for good in 1.2.0 10.20.30 1.2.0-ci 1.2.0-rc.1; do
    expect "version $good is valid" run Linux x86_64 0 valid_version "$good"
done
nl='
'
for bad in v1.2.0 1.2 1.2.0. "1.2.0;rm" "1.2.0${nl}1.2.0" "" "1.2.0/../x" "1.2.0 " "-1.2.0"; do
    shown=$(printf '%s' "$bad" | tr '\n' '|')
    if run Linux x86_64 0 valid_version "$bad"; then
        fail "version '$shown' is refused"
    else
        pass "version '$shown' is refused"
    fi
done
refused "--version needs a value" "needs a value" run Linux x86_64 0 parse_args --version
refused "unknown options are refused" "unknown option" run Linux x86_64 0 parse_args --bogus
refused "--purge needs --uninstall" "--purge only" run Linux x86_64 0 parse_args --purge
prefix_of() {
    parse_args "$@"
    setup_prefix
    printf '%s\n' "$BIN_DIR"
}
refused "a relative prefix is refused" "absolute" run Linux x86_64 0 prefix_of --prefix relative/dir
out=$(run Linux x86_64 0 prefix_of --prefix=/opt/coevon/// 2>&1)
expect "trailing slashes are dropped from the prefix" [ "$out" = /opt/coevon/bin ]
out=$(HOME=/home/someone run Linux x86_64 0 prefix_of 2>&1)
expect "the default prefix is ~/.local" [ "$out" = /home/someone/.local/bin ]
out=$(run Linux x86_64 0 parse_args --help 2>&1)
expect "--help explains --archive" contains "$out" "--archive FILE"

# --- latest release lookup through the redirect ---------------------------------------------------------------------
latest_with_curl() {
    curl() { printf '%s' "$fake_final"; }
    DOWNLOADER=curl resolve_version
    printf '%s\n' "$VERSION"
}
latest_with_wget() {
    wget() {
        printf '  HTTP/1.1 302 Found\r\n  Location: %s [following]\r\n  HTTP/1.1 200 OK\r\n' "$fake_final" >&2
    }
    DOWNLOADER=wget resolve_version
    printf '%s\n' "$VERSION"
}
fake_final=https://github.com/rockpunkgod/coevon/releases/tag/v1.4.2
out=$(run Linux x86_64 0 latest_with_curl 2>&1)
expect "latest comes from the curl redirect" [ "$out" = 1.4.2 ]
fake_final=https://github.com/rockpunkgod/coevon/releases/tag/v1.4.3
out=$(run Linux x86_64 0 latest_with_wget 2>&1)
expect "latest comes from the wget Location header" [ "$out" = 1.4.3 ]
fake_final='https://github.com/rockpunkgod/coevon/releases/tag/v1.4.2;touch'
refused "an odd tag is refused" "unexpected name" run Linux x86_64 0 latest_with_curl
fake_final=https://github.com/rockpunkgod/coevon/releases
refused "a missing tag is refused" "--version" run Linux x86_64 0 latest_with_curl
out=$(COEVON_VERSION=v2.0.1 run Linux x86_64 0 latest_with_curl 2>&1)
expect "COEVON_VERSION picks the version without a lookup" [ "$out" = 2.0.1 ]

# --- checksums ----------------------------------------------------------------------------------------------------
printf 'abc' >"$work/abc"
abc=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
hash_with() {
    HASHER=$1 sha256_of "$2"
}
for tool in sha256sum shasum openssl; do
    if command -v "$tool" >/dev/null 2>&1; then
        out=$(run Linux x86_64 0 hash_with "$tool" "$work/abc" 2>&1)
        expect "sha256 with $tool" [ "$out" = "$abc" ]
    fi
done

# --- fake releases ------------------------------------------------------------------------------------------------
# make_release DIR VERSION LABEL [CBM_FOLDER [REPORTED_VERSION]]: a release laid out like packaging/unix/package.py
# makes it. Its coevon reports REPORTED_VERSION (default VERSION); another value stands for a build that cannot run.
make_release() {
    mr_top=Coevon-$2-$3
    mr_root=$1/src-$2-$3
    mr_dir=$mr_root/$mr_top
    mr_cbm=${4:-cbm-0.9.0}
    mr_reports=${5:-$2}
    rm -rf "$mr_root"
    mkdir -p "$mr_dir/tools/$mr_cbm" "$mr_dir/third-party/texts"
    # The stand-in coevon answers --version and logs mcp-config calls.
    # shellcheck disable=SC2016
    printf '%s\n' '#!/bin/sh' 'case ${1:-} in' "--version) echo \"coevon $mr_reports\" ;;" \
        'mcp-config) echo "$*" >>"${COEVON_TEST_LOG:-/dev/null}" ;;' 'esac' >"$mr_dir/coevon"
    printf 'reader %s\n' "$2" >"$mr_dir/tools/$mr_cbm/codebase-memory-mcp"
    printf 'MIT\n' >"$mr_dir/tools/$mr_cbm/LICENSE"
    printf 'Apache-2.0\n' >"$mr_dir/LICENSE"
    printf 'notice\n' >"$mr_dir/NOTICE"
    printf 'text %s\n' "$2" >"$mr_dir/third-party/texts/$2.txt"
    printf '[]\n' >"$mr_dir/third-party/dependencies.json"
    (cd "$mr_dir" && find . -type f | sed 's#^\./##' | LC_ALL=C sort) >"$mr_root/list"
    while IFS= read -r f; do
        printf '%s  %s\n' "$(hash_of "$mr_dir/$f")" "$f"
    done <"$mr_root/list" >"$mr_root/sums"
    mv "$mr_root/sums" "$mr_dir/SHA256SUMS"
    seal_release "$1" "$2" "$3"
}
# seal_release DIR VERSION LABEL: tar the release folder and write its .sha256 file. COPYFILE_DISABLE keeps macOS tar
# from adding ._ files for extended attributes.
seal_release() {
    (cd "$1/src-$2-$3" && COPYFILE_DISABLE=1 tar -czf "../Coevon-$2-$3.tar.gz" "Coevon-$2-$3")
    printf '%s  %s\n' "$(hash_of "$1/Coevon-$2-$3.tar.gz")" "Coevon-$2-$3.tar.gz" >"$1/Coevon-$2-$3.tar.gz.sha256"
}

rel=$work/releases
mkdir -p "$rel"
make_release "$rel" 9.9.9 linux-x86_64
make_release "$rel" 9.9.10 linux-x86_64 cbm-0.9.1

home=$work/home
mkdir -p "$home"
printf '# my settings\nalias ll="ls -l"\n' >"$home/.bashrc"
prefix=$home/.local
# Keep the simulated home, login shell and command log local to each installation.
run_install() {
    (
        export HOME="$1" SHELL="$2" COEVON_TEST_LOG="$work/log"
        shift 2
        run "$@" </dev/null
    )
}
# install_with ENTRY ARGS...: run main or a test stand-in on Linux x86_64.
install_with() {
    run_install "$home" /bin/bash Linux x86_64 0 "$@"
}
# install_as ARGS...: runs install.sh like install_with main.
install_as() {
    install_with main "$@"
}

out=$(install_as --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz" 2>&1)
status=$?
expect "install from a local archive" [ "$status" -eq 0 ]
expect "install says the download was verified" contains "$out" "Verified download"
expect "install prints the next steps" contains "$out" "coevon mcp-config"
expect "the binary is in ~/.local/bin" [ -f "$prefix/bin/coevon" ]
expect "the code reader is in ~/.local/share/coevon/tools" [ -f "$prefix/share/coevon/tools/cbm-0.9.0/codebase-memory-mcp" ]
expect "the receipt names the version" grep -qx 'version=9.9.9' "$prefix/share/coevon/receipt"
expect "the receipt lists the binary" grep -qx 'file=bin/coevon' "$prefix/share/coevon/receipt"
# shellcheck disable=SC2016
expect "no checksums in normal output" sh -c '! printf "%s" "$1" | grep -Eq "[0-9a-f]{64}"' sh "$out"
# shellcheck disable=SC2016
expect "the PATH line in ~/.bashrc uses \$HOME" \
    grep -qxF 'export PATH="$HOME/.local/bin:$PATH" # added by Coevon installer' "$home/.bashrc"
bin_hash=$(hash_of "$prefix/bin/coevon")

out=$(install_as --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz" 2>&1)
expect "a second run says it is already installed" contains "$out" "already installed"
expect "a second run leaves the binary alone" [ "$(hash_of "$prefix/bin/coevon")" = "$bin_hash" ]

out=$(install_as --force --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz" 2>&1)
expect "--force reinstalls" contains "$out" "is installed"
expect "the PATH line is added only once" [ "$(grep -c 'added by Coevon installer' "$home/.bashrc")" -eq 1 ]

out=$(install_as --archive "$rel/Coevon-9.9.10-linux-x86_64.tar.gz" 2>&1)
expect "upgrade to a newer release" contains "$out" "Coevon 9.9.10 is installed"
expect "the upgrade removes files the old release had" absent "$prefix/share/coevon/third-party/texts/9.9.9.txt"
expect "the upgrade removes the old code reader folder" absent "$prefix/share/coevon/tools/cbm-0.9.0"
expect "the upgrade adds the new code reader" [ -f "$prefix/share/coevon/tools/cbm-0.9.1/codebase-memory-mcp" ]
bin_hash=$(hash_of "$prefix/bin/coevon")

# Damaged and foreign archives change nothing.
bad=$work/bad
mkdir -p "$bad"
make_release "$bad" 9.9.11 linux-x86_64
printf 'changed\n' >>"$bad/src-9.9.11-linux-x86_64/Coevon-9.9.11-linux-x86_64/NOTICE"
seal_release "$bad" 9.9.11 linux-x86_64
refused "a file that differs from SHA256SUMS is refused" "does not match SHA256SUMS" \
    install_as --archive "$bad/Coevon-9.9.11-linux-x86_64.tar.gz"

make_release "$bad" 9.9.12 linux-x86_64
printf 'extra\n' >"$bad/src-9.9.12-linux-x86_64/Coevon-9.9.12-linux-x86_64/extra.txt"
seal_release "$bad" 9.9.12 linux-x86_64
refused "a file missing from SHA256SUMS is refused" "does not list" \
    install_as --archive "$bad/Coevon-9.9.12-linux-x86_64.tar.gz"

make_release "$bad" 9.9.13 linux-x86_64
printf '%s  %s\n' "$abc" Coevon-9.9.13-linux-x86_64.tar.gz >"$bad/Coevon-9.9.13-linux-x86_64.tar.gz.sha256"
refused "a wrong archive checksum is refused" "does not match its published" \
    install_as --archive "$bad/Coevon-9.9.13-linux-x86_64.tar.gz"

make_release "$bad" 9.9.14 linux-x86_64
sed 's/Coevon-9.9.14/Coevon-9.9.15/' "$bad/Coevon-9.9.14-linux-x86_64.tar.gz.sha256" >"$bad/sum"
mv "$bad/sum" "$bad/Coevon-9.9.14-linux-x86_64.tar.gz.sha256"
refused "a checksum file for another archive is refused" "not the checksum file" \
    install_as --archive "$bad/Coevon-9.9.14-linux-x86_64.tar.gz"

make_release "$bad" 9.9.16 linux-arm64
refused "another platform's archive is refused" "not the linux-x86_64 build" \
    install_as --archive "$bad/Coevon-9.9.16-linux-arm64.tar.gz"

make_release "$bad" 9.9.17 linux-x86_64
rm "$bad/Coevon-9.9.17-linux-x86_64.tar.gz.sha256"
refused "an archive without its .sha256 is refused" ".sha256 is missing" \
    install_as --archive "$bad/Coevon-9.9.17-linux-x86_64.tar.gz"

python=${PYTHON:-python3}
if "$python" -c 'import tarfile' >/dev/null 2>&1; then
    # Entries that would land outside the folder, and links, are made with Python's tarfile.
    for evil in dotdot link; do
        "$python" - "$bad" "$evil" <<'EOF'
import io, sys, tarfile
folder, kind = sys.argv[1], sys.argv[2]
top = "Coevon-9.9.18-linux-x86_64"
with tarfile.open(f"{folder}/{top}.tar.gz", "w:gz") as tar:
    item = tarfile.TarInfo(top + ("/../escaped" if kind == "dotdot" else "/coevon"))
    if kind == "link":
        item.type, item.linkname = tarfile.SYMTYPE, "/bin/sh"
        tar.addfile(item)
    else:
        item.size = 1
        tar.addfile(item, io.BytesIO(b"x"))
EOF
        printf '%s  %s\n' "$(hash_of "$bad/Coevon-9.9.18-linux-x86_64.tar.gz")" Coevon-9.9.18-linux-x86_64.tar.gz \
            >"$bad/Coevon-9.9.18-linux-x86_64.tar.gz.sha256"
        if [ "$evil" = dotdot ]; then
            refused "an archive with a .. entry is refused" "unsafe path" \
                install_as --archive "$bad/Coevon-9.9.18-linux-x86_64.tar.gz"
        else
            refused "an archive with a link is refused" "links or special files" \
                install_as --archive "$bad/Coevon-9.9.18-linux-x86_64.tar.gz"
        fi
    done
    expect "nothing escaped the extraction folder" absent "$work/escaped" "${TMPDIR:-/tmp}/escaped"
else
    printf 'skip  odd tar entries (no Python 3)\n'
fi

# A release whose coevon does not run here changes nothing: not the installation that is there, not a new prefix.
make_release "$bad" 9.9.19 linux-x86_64 cbm-0.9.2 9.9.0
before=$(snapshot "$home")
refused "a coevon that does not run here is refused" "does not run on this computer" \
    install_as --archive "$bad/Coevon-9.9.19-linux-x86_64.tar.gz"
expect "the refused upgrade left every installed file as it was" [ "$(snapshot "$home")" = "$before" ]
mkdir -p "$work/fresh"
refused "a coevon that does not run here is refused in an empty prefix" "does not run on this computer" \
    install_as --prefix "$work/fresh" --archive "$bad/Coevon-9.9.19-linux-x86_64.tar.gz"
expect "the refused install left the empty prefix empty" [ -z "$(ls -A "$work/fresh")" ]
refused "a coevon that does not run here is refused in a new prefix" "does not run on this computer" \
    install_as --prefix "$work/fresh2/deeper" --archive "$bad/Coevon-9.9.19-linux-x86_64.tar.gz"
expect "the refused install created no folders" absent "$work/fresh2"

# A failure after the shared files were put (here the final rename of coevon) puts everything back as it was.
swap_fails() {
    mv() {
        if [ "${3:-}" = "$BIN_DIR/coevon" ]; then
            printf 'mv: no space left on device\n' >&2
            return 1
        fi
        command mv "$@"
    }
    main "$@"
}
# Same code reader folder as the installed 9.9.10 but other bytes, so the undo has a replaced file to put back.
make_release "$bad" 9.9.20 linux-x86_64 cbm-0.9.1
before=$(snapshot "$home")
refused "a failure at the last step is reported" "could not put the new coevon" \
    install_with swap_fails --archive "$bad/Coevon-9.9.20-linux-x86_64.tar.gz"
expect "the undone upgrade put back every replaced file and removed every new one" [ "$(snapshot "$home")" = "$before" ]
cp "$home/.bashrc" "$work/bashrc.before"
refused "a failure at the last step is reported for a new prefix" "could not put the new coevon" \
    install_with swap_fails --prefix "$work/fresh3" --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz"
expect "the undone install had written a PATH line" contains "$out" "to PATH in"
expect "the undone install took its PATH line out again" same_file "$home/.bashrc" "$work/bashrc.before"
expect "the undone install left no folders" absent "$work/fresh3"
expect "failed installs left the installation alone" [ "$(hash_of "$prefix/bin/coevon")" = "$bin_hash" ]

# A coevon this script did not install is not overwritten.
other=$work/other
mkdir -p "$other/bin"
printf 'mine\n' >"$other/bin/coevon"
refused "someone else's coevon is not replaced" "not installed by this script" \
    install_as --prefix "$other" --no-modify-path --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz"
expect "someone else's coevon is unchanged" grep -qx mine "$other/bin/coevon"

# --- uninstall ----------------------------------------------------------------------------------------------------
# install.sh asks on /dev/tty whenever it can open it, so this case only means something without a terminal.
if (: </dev/tty) 2>/dev/null; then
    printf 'skip  uninstall without a terminal (this run has one)\n'
else
    refused "uninstall without a terminal needs --yes" "--yes" install_as --uninstall
    expect "the refused uninstall removed nothing" [ -f "$prefix/bin/coevon" ]
fi
rm -f "$work/log"
out=$(install_as --uninstall --yes 2>&1)
status=$?
expect "uninstall succeeds" [ "$status" -eq 0 ]
expect "uninstall removes the agents' entries first" grep -qx 'mcp-config --remove --client all --yes' "$work/log"
expect "uninstall removes the binary and share/coevon" absent "$prefix/bin/coevon" "$prefix/share/coevon"
# shellcheck disable=SC2016
expect "uninstall removes the PATH line" sh -c '! grep -q "added by Coevon" "$1"' sh "$home/.bashrc"
expect "uninstall keeps the rest of ~/.bashrc as it was" \
    [ "$(cat "$home/.bashrc")" = "$(printf '# my settings\nalias ll="ls -l"')" ]
out=$(install_as --uninstall --yes 2>&1)
expect "uninstall again says it is not installed" contains "$out" "not installed"

# --- the window ---------------------------------------------------------------------------------------------------
# add_window VERSION LABEL: puts a stand-in window and service into a release.
add_window() {
    aw_dir=$rel/src-$1-$2/Coevon-$1-$2
    printf 'service %s\n' "$1" >"$aw_dir/coevon-host"
    case $2 in
    macos-*)
        mkdir -p "$aw_dir/Coevon.app/Contents/MacOS"
        printf 'window %s\n' "$1" >"$aw_dir/Coevon.app/Contents/MacOS/coevon-desktop"
        printf 'plist\n' >"$aw_dir/Coevon.app/Contents/Info.plist"
        ;;
    *)
        mkdir -p "$aw_dir/desktop"
        printf 'window %s\n' "$1" >"$aw_dir/coevon-desktop"
        cp "$here/../unix/desktop/io.github.rockpunkgod.Coevon.desktop" "$here/../unix/desktop/io.github.rockpunkgod.Coevon.png" "$aw_dir/desktop/"
        ;;
    esac
    (cd "$aw_dir" && find . -type f ! -name SHA256SUMS | sed 's#^\./##' | LC_ALL=C sort) >"$rel/src-$1-$2/list"
    while IFS= read -r f; do
        printf '%s  %s\n' "$(hash_of "$aw_dir/$f")" "$f"
    done <"$rel/src-$1-$2/list" >"$aw_dir/SHA256SUMS"
    seal_release "$rel" "$1" "$2"
}
# main with a pretend loader: the libraries are there, or GTK is not.
main_with_gtk() {
    ldd() { printf '\tlibgtk-4.so.1 => /usr/lib/libgtk-4.so.1 (0x1)\n'; }
    main "$@"
}
main_without_gtk() {
    ldd() { printf '\tlibgtk-4.so.1 => not found\n\tlibc.so.6 => /usr/lib/libc.so.6 (0x1)\n'; }
    main "$@"
}
make_release "$rel" 9.8.0 linux-x86_64
add_window 9.8.0 linux-x86_64
entry=$prefix/share/applications/io.github.rockpunkgod.Coevon.desktop
out=$(install_with main_without_gtk --no-modify-path --archive "$rel/Coevon-9.8.0-linux-x86_64.tar.gz" 2>&1)
expect "without GTK the command line is installed all the same" [ -x "$prefix/bin/coevon" ]
expect "without GTK it says what the window lacks" contains "$out" "missing: libgtk-4.so.1"
expect "without GTK there is nothing in the menu" absent "$entry"
out=$(install_with main_without_gtk --no-modify-path --archive "$rel/Coevon-9.8.0-linux-x86_64.tar.gz" 2>&1)
expect "still without GTK it is already installed" contains "$out" "already installed"
out=$(install_with main_with_gtk --no-modify-path --archive "$rel/Coevon-9.8.0-linux-x86_64.tar.gz" 2>&1)
expect "once GTK is there, running it again puts the window in the menu" grep -qxF "Exec=\"$prefix/bin/coevon-desktop\" %f" "$entry"
expect "the window has its picture" [ -f "$prefix/share/icons/hicolor/256x256/apps/io.github.rockpunkgod.Coevon.png" ]
expect "the window and the service can be started" [ -x "$prefix/bin/coevon-desktop" ]
expect "the service can be started" [ -x "$prefix/bin/coevon-host" ]
out=$(install_with main_with_gtk --no-modify-path --archive "$rel/Coevon-9.8.0-linux-x86_64.tar.gz" 2>&1)
expect "after that it is already installed" contains "$out" "already installed"
out=$(install_as --no-modify-path --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz" 2>&1)
expect "a release without a window takes the old one away" absent "$entry" "$prefix/bin/coevon-desktop" "$prefix/bin/coevon-host"
(install_with main_with_gtk --no-modify-path --archive "$rel/Coevon-9.8.0-linux-x86_64.tar.gz" >/dev/null 2>&1)
out=$(install_as --uninstall --yes 2>&1)
expect "uninstall takes the window along" absent "$entry" "$prefix/bin/coevon-desktop" "$prefix/bin/coevon-host" "$prefix/share/coevon" \
    "$prefix/share/icons/hicolor/256x256/apps/io.github.rockpunkgod.Coevon.png"
printf 'theirs\n' >"$prefix/bin/coevon-desktop"
refused "another program of that name is not replaced" "was not installed by this script" \
    install_with main_with_gtk --no-modify-path --archive "$rel/Coevon-9.8.0-linux-x86_64.tar.gz"
expect "and stays as it was" [ "$(cat "$prefix/bin/coevon-desktop")" = theirs ]
rm -f "$prefix/bin/coevon-desktop"

make_release "$rel" 9.8.0 macos-arm64
add_window 9.8.0 macos-arm64
make_release "$rel" 9.8.1 macos-arm64
add_window 9.8.1 macos-arm64
machome=$work/machome
mkdir -p "$machome"
app=$machome/Applications/Coevon.app
on_mac() {
    run_install "$machome" /bin/zsh Darwin arm64 0 main --no-modify-path "$@"
}
out=$(on_mac --archive "$rel/Coevon-9.8.0-macos-arm64.tar.gz" 2>&1)
expect "on a Mac the window is in ~/Applications" [ -x "$app/Contents/MacOS/coevon-desktop" ]
expect "and the installer says how to open it" contains "$out" "$app"
out=$(on_mac --archive "$rel/Coevon-9.8.1-macos-arm64.tar.gz" 2>&1)
expect "an upgrade replaces it" [ "$(cat "$app/Contents/MacOS/coevon-desktop")" = 'window 9.8.1' ]
expect "and leaves nothing beside it" [ "$(find "$machome/Applications" -mindepth 1 -maxdepth 1 | wc -l | tr -d ' ')" -eq 1 ]
out=$(on_mac --uninstall --yes 2>&1)
expect "uninstall takes it away" absent "$app" "$machome/.local/bin/coevon-host" "$machome/.local/share/coevon"
mkdir -p "$app"
printf 'theirs\n' >"$app/note"
out=$(on_mac --archive "$rel/Coevon-9.8.0-macos-arm64.tar.gz" 2>&1)
expect "a Coevon.app of their own is kept" [ -f "$app/note" ]
expect "and the installer says so" contains "$out" "kept the"
(on_mac --uninstall --yes >/dev/null 2>&1)
expect "even by uninstall" [ -f "$app/note" ]

# --purge removes only folders that are clearly Coevon's.
mkdir -p "$home/.local/state/coevon" "$home/.cache/coevon" "$home/Coevon/maps/x"
(install_as --no-modify-path --archive "$rel/Coevon-9.9.9-linux-x86_64.tar.gz" >/dev/null 2>&1)
out=$(install_as --uninstall --purge --yes 2>&1)
expect "--purge removes the state, cache and maps folders" \
    absent "$home/.local/state/coevon" "$home/.cache/coevon" "$home/Coevon"
expect "--purge keeps the home folder's other files" [ -f "$home/.bashrc" ]
purge_check() {
    PREFIX=$prefix purgeable "$1"
}
for unsafe in / "$home" "$home/.local" "$work"; do
    if HOME=$home run Linux x86_64 0 purge_check "$unsafe"; then
        fail "--purge never removes $unsafe"
    else
        pass "--purge never removes $unsafe"
    fi
done
if HOME=$home COEVON_HOME=$work/data run Linux x86_64 0 purge_check "$work/data"; then
    fail "--purge keeps a COEVON_HOME folder whose name is not Coevon's"
else
    pass "--purge keeps a COEVON_HOME folder whose name is not Coevon's"
fi

# --- PATH lines on macOS ------------------------------------------------------------------------------------------
make_release "$rel" 9.9.9 macos-arm64
mac_archive=$rel/Coevon-9.9.9-macos-arm64.tar.gz
# mac_install HOME SHELL ARGS...: runs install.sh on a pretend Apple silicon Mac whose login shell is SHELL.
mac_install() {
    mac_home=$1
    mac_shell=$2
    shift 2
    run_install "$mac_home" "$mac_shell" Darwin arm64 0 main "$@"
}
# shellcheck disable=SC2016
sh_line='export PATH="$HOME/.local/bin:$PATH" # added by Coevon installer'
# shellcheck disable=SC2016
fish_line='contains -- "$HOME/.local/bin" $PATH; or set -gx PATH "$HOME/.local/bin" $PATH # added by Coevon installer'

# A bash login shell reads only the first of ~/.bash_profile, ~/.bash_login and ~/.profile that exists.
mac=$work/mac-profile
mkdir -p "$mac"
printf 'export EDITOR=vi\n' >"$mac/.profile"
cp "$mac/.profile" "$work/profile.before"
out=$(mac_install "$mac" /bin/bash --archive "$mac_archive" 2>&1)
expect "macOS bash: the PATH line goes into the ~/.profile bash reads" grep -qxF "$sh_line" "$mac/.profile"
expect "macOS bash: no ~/.bash_profile appears to hide ~/.profile" absent "$mac/.bash_profile"
out=$(mac_install "$mac" /bin/bash --uninstall --yes 2>&1)
expect "macOS bash: uninstall gives ~/.profile back as it was" same_file "$mac/.profile" "$work/profile.before"

mac=$work/mac-login
mkdir -p "$mac"
: >"$mac/.bash_login"
printf 'export EDITOR=vi\n' >"$mac/.profile"
out=$(mac_install "$mac" /bin/bash --archive "$mac_archive" 2>&1)
expect "macOS bash: ~/.bash_login comes before ~/.profile" grep -qxF "$sh_line" "$mac/.bash_login"
expect "macOS bash: ~/.profile is left alone then" same_file "$mac/.profile" "$work/profile.before"
expect "macOS bash: still no ~/.bash_profile" absent "$mac/.bash_profile"
out=$(mac_install "$mac" /bin/bash --uninstall --yes 2>&1)
expect "macOS bash: uninstall keeps the user's own empty ~/.bash_login" [ -f "$mac/.bash_login" ]

mac=$work/mac-bash
mkdir -p "$mac"
out=$(mac_install "$mac" /bin/bash --archive "$mac_archive" 2>&1)
expect "macOS bash: ~/.bash_profile is created when bash has no startup file" grep -qxF "$sh_line" "$mac/.bash_profile"
expect "macOS bash: the receipt notes that the installer created it" \
    grep -qx 'rc_created=1' "$mac/.local/share/coevon/receipt"
out=$(mac_install "$mac" /bin/bash --archive "$mac_archive" --force 2>&1)
expect "macOS bash: a reinstall keeps that note" grep -qx 'rc_created=1' "$mac/.local/share/coevon/receipt"
out=$(mac_install "$mac" /bin/bash --uninstall --yes 2>&1)
expect "macOS bash: uninstall deletes the ~/.bash_profile it created" absent "$mac/.bash_profile"

mac=$work/mac-zsh
mkdir -p "$mac"
out=$(mac_install "$mac" /bin/zsh --archive "$mac_archive" 2>&1)
expect "macOS zsh: the PATH line goes into ~/.zshrc" grep -qxF "$sh_line" "$mac/.zshrc"
out=$(mac_install "$mac" /bin/zsh --uninstall --yes 2>&1)
expect "macOS zsh: uninstall deletes the ~/.zshrc it created" absent "$mac/.zshrc"
out=$(
    export ZDOTDIR="$mac/zdot"
    mac_install "$mac" /bin/zsh --archive "$mac_archive" 2>&1
)
expect "macOS zsh: with ZDOTDIR the PATH line goes into \$ZDOTDIR/.zshrc" grep -qxF "$sh_line" "$mac/zdot/.zshrc"
expect "macOS zsh: with ZDOTDIR ~/.zshrc stays untouched" absent "$mac/.zshrc"
out=$(mac_install "$mac" /bin/zsh --uninstall --yes 2>&1)
expect "macOS zsh: uninstall deletes \$ZDOTDIR/.zshrc it created" absent "$mac/zdot/.zshrc"

mac=$work/mac-fish
mkdir -p "$mac"
out=$(mac_install "$mac" /opt/homebrew/bin/fish --archive "$mac_archive" 2>&1)
expect "macOS fish: the PATH line goes into conf.d/coevon.fish" \
    grep -qxF "$fish_line" "$mac/.config/fish/conf.d/coevon.fish"
out=$(mac_install "$mac" /opt/homebrew/bin/fish --uninstall --yes 2>&1)
expect "macOS fish: uninstall deletes conf.d/coevon.fish" absent "$mac/.config/fish/conf.d/coevon.fish"

printf '\n%s checks, %s failed\n' "$checks" "$failures"
[ "$failures" -eq 0 ]
