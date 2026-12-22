#!/bin/sh
set -eu
if [ "$(uname -s)" != Darwin ]; then
    printf '%s\n' 'The AppKit client requires macOS and Xcode Command Line Tools.' >&2
    exit 2
fi
if [ "$#" -ne 2 ] || [ ! -x "$1" ]; then
    printf '%s\n' 'usage: build.sh /path/to/coevon-host /path/to/new/Coevon.app' >&2
    exit 2
fi
case $2 in *.app) ;; *) exit 2 ;; esac
machine=$(uname -m)
case $machine in
    arm64|x86_64) ;;
    *) printf '%s\n' 'Expected Apple Silicon or Intel macOS.' >&2; exit 2 ;;
esac
# Native preview CI and the pinned Intel reader require macOS 15, not the CLI floor.
minimum_macos=15.0
here=$(cd "$(dirname "$0")" && pwd)
# Finder uses a numeric marketing version; the archive keeps any prerelease suffix.
short_version=$(python3 -I -B "$here/../../packaging/unix/desktop_version.py")
# Never replace an existing installed app.
bundle=$2
mkdir "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Helpers"
install -m 755 "$1" "$bundle/Contents/Helpers/coevon-host"
xcrun --sdk macosx swiftc -target "$machine-apple-macosx$minimum_macos" \
    -parse-as-library -O -framework AppKit "$here/DispatchQueueSheet.swift" "$here/main.swift" \
    -o "$bundle/Contents/MacOS/Coevon"
cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIdentifier</key><string>io.github.rockpunkgod.Coevon</string>
<key>CFBundleName</key><string>Coevon</string>
<key>CFBundleExecutable</key><string>Coevon</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>$short_version</string>
<key>LSMinimumSystemVersion</key><string>$minimum_macos</string>
</dict></plist>
PLIST
plutil -lint "$bundle/Contents/Info.plist"
