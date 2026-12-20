#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
exec /usr/bin/python3 -I -B "$here/libexec/coevon_desktop.py" "$@" \
    --cli "$here/libexec/coevon" --host "$here/libexec/coevon-host"
