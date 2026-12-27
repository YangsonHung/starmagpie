#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=14.0
cargo build --locked --release --target-dir target

version="$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)"
output="$PWD/dist/$version"
name="StarMagpie"
stage="$(mktemp -d "$PWD/target/release/package.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT
app="$stage/disk/$name.app"
resources="$app/Contents/Resources"
plist="$app/Contents/Info.plist"

mkdir -p "$resources" "$app/Contents/MacOS" "$output"
install -m 755 target/release/starmagpie "$app/Contents/MacOS/StarMagpie"
iconutil -c icns macos/AppIcon.iconset -o "$resources/AppIcon.icns"
plutil -convert xml1 -o "$plist" macos/Info.plist
plutil -insert CFBundleShortVersionString -string "${version%%-*}" "$plist"
plutil -lint "$plist"

# Local ad-hoc signature, with no Developer ID or notarization credentials.
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"
if [[ "$(lipo -archs "$app/Contents/MacOS/$name")" != "$(uname -m)" ]]; then
    echo "The app architecture does not match this Mac." >&2
    exit 1
fi
ditto "$app" "$output/$name.app"
ln -s /Applications "$stage/disk/Applications"
archive="StarMagpie-unsigned"
COPYFILE_DISABLE=1 ditto -c -k --norsrc --keepParent "$app" "$output/$archive.zip"
hdiutil create -volname "$name" -srcfolder "$stage/disk" -ov -format UDZO "$output/$archive.dmg" >/dev/null
cd "$output"
hdiutil verify "$archive.dmg"
unzip -tq "$archive.zip"
for file in "$archive.zip" "$archive.dmg"; do
    shasum -a 256 "$file" > "$file.sha256"
done
shasum -a 256 -c "$archive.dmg.sha256" "$archive.zip.sha256"
printf 'Built %s/%s.app\n' "$output" "$name"
