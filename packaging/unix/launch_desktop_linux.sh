#!/bin/sh
set -eu
# The launcher itself needs no utilities on PATH. Keep relative paths safe
# even if the extracted directory has spaces or begins with a dash.
case "$0" in
    /*) parent=${0%/*} ;;
    */*) parent=./${0%/*} ;;
    *) parent=. ;;
esac
here=$(CDPATH='' cd "${parent:-/}" && pwd -P)
# Use the system interpreter for GTK bindings and the host shipped in this archive.
if [ ! -x /usr/bin/python3 ]; then
    printf '%s\n' 'Coevon Desktop requires the distribution Python 3 at /usr/bin/python3, PyGObject and GTK 3.' >&2
    exit 127
fi
exec /usr/bin/python3 -I -B "$here/libexec/coevon_desktop.py" "$@" --host "$here/libexec/coevon-host"
