#!/usr/bin/env bash
# Packs a release build of Torchio as a Mac app in a zip: torchio-<version>-macos-arm64.zip, with Torchio.app inside.
#
#   packaging/macos/build-app.sh <version> [binary] [output folder]
#
# The binary is target/release/torchio and the output folder is dist/ unless said otherwise. Runs on macOS: sips and
# iconutil make the icon, codesign gives the app an ad-hoc signature (there is no developer certificate, so Gatekeeper
# asks once before the first start), ditto writes the zip so that the signature survives it. The codecs are linked
# into the program; the license texts go in the app's Resources. A program that still loads a library from Homebrew,
# or dav1d as a separate library, is refused: it would start only on the Mac that built it.
set -euo pipefail

version=${1:?usage: build-app.sh <version> [binary] [output folder]}
binary=${2:-target/release/torchio}
out=${3:-dist}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$out"

if otool -L "$binary" | grep -Eiq '/opt/homebrew/|/usr/local/(Cellar|opt|lib)/|libdav1d[^[:space:]]*\.dylib'; then
    otool -L "$binary"
    echo "the program still depends on a library outside macOS" >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/Torchio.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/torchio"
sed "s/@VERSION@/$version/g" "$here/Info.plist" >"$app/Contents/Info.plist"
cp "$root/LICENSE" "$root/THIRDPARTY_LICENSES.md" "$app/Contents/Resources/"
cp -R "$root/third_party" "$app/Contents/Resources/third_party"

# Every size macOS asks for, from the 1024 px drawing that already has Apple's margins around the tile.
icon="$root/crates/torchio/assets/icon-macos-1024.png"
iconset="$work/torchio.iconset"
mkdir "$iconset"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" "$icon" --out "$iconset/icon_${s}x${s}.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) "$icon" --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/torchio.icns"

codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$out/torchio-$version-macos-arm64.zip"
echo "$out/torchio-$version-macos-arm64.zip"
