#!/bin/sh
set -eu
here=$(CDPATH='' cd "$(dirname "$0")" && pwd -P)
# Use the system interpreter for GTK bindings and the host shipped in this archive.
exec /usr/bin/python3 -I -B "$here/libexec/coevon_desktop.py" "$@" --host "$here/libexec/coevon-host"
