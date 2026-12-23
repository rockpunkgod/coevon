#!/bin/sh
set -eu
# Resolve the bundled entry point without looking up a utility on PATH.
case "$0" in
    /*) parent=${0%/*} ;;
    */*) parent=./${0%/*} ;;
    *) parent=. ;;
esac
here=$(CDPATH='' cd "${parent:-/}" && pwd -P)
exec /usr/bin/python3 -I -B "$here/libexec/coevon_desktop.py" "$@" \
    --cli "$here/libexec/coevon" --host "$here/libexec/coevon-host"
