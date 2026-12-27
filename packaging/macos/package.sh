#!/bin/bash
set -euo pipefail

if [[ $# -gt 1 || ($# -eq 1 && $1 != --install) ]]; then
    echo "Usage: $0 [--install]" >&2
    exit 2
fi

cd "$(dirname "$0")/../.."
source_dir=packaging/macos
release="$PWD/target/release"
name="Retirement Planner.app"
plist="$source_dir/Info.plist"
plutil -lint "$plist"
identifier=$(plutil -extract CFBundleIdentifier raw "$plist")

check_destination() {
    local path=$1 existing
    if [[ ! -e "$path" && ! -L "$path" ]]; then
        return
    fi
    existing=$(plutil -extract CFBundleIdentifier raw "$path/Contents/Info.plist" 2>/dev/null || true)
    if [[ -L "$path" || "$existing" != "$identifier" ]]; then
        echo "Refusing to replace $path" >&2
        exit 1
    fi
}

check_destination "$release/$name"
if [[ $# -eq 1 ]]; then
    applications="${HOME:?}/Applications"
    check_destination "$applications/$name"
fi

CARGO_TARGET_DIR="$PWD/target" cargo build --release --locked -p retirement-app
stage=$(mktemp -d "$release/.bundle.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
contents="$stage/$name/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources" "$stage/AppIcon.iconset"
cp "$plist" "$contents/Info.plist"
install -m 755 "$release/retirement-app" "$contents/MacOS/retirement-app"
swift "$source_dir/Icon.swift" "$stage/AppIcon.iconset"
iconutil -c icns "$stage/AppIcon.iconset" -o "$contents/Resources/AppIcon.icns"
codesign --force --sign - "$stage/$name"

publish() {
    local candidate=$1 destination=$2 mode=create
    codesign --verify --strict "$candidate"
    if [[ -e "$destination" ]]; then
        check_destination "$destination"
        mode=replace
    fi
    swift - "$candidate" "$destination" "$mode" <<'SWIFT'
import Darwin
let source = CommandLine.arguments[1]
let target = CommandLine.arguments[2]
let mode = CommandLine.arguments[3] == "replace" ? RENAME_SWAP : RENAME_EXCL
if renamex_np(source, target, UInt32(mode)) != 0 {
    perror("Cannot publish bundle")
    exit(1)
}
SWIFT
    echo "$destination"
}

publish "$stage/$name" "$release/$name"
if [[ $# -eq 1 ]]; then
    mkdir -p "$applications"
    copy=$(mktemp -d "$applications/.bundle.XXXXXXXX")
    trap 'rm -rf "$stage" "$copy"' EXIT
    ditto "$release/$name" "$copy/$name"
    publish "$copy/$name" "$applications/$name"
fi
