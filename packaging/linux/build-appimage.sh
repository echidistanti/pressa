#!/usr/bin/env bash
# Packs a release build of Pressa as an AppImage: pressa-<version>-linux-x86_64.AppImage.
#
#   packaging/linux/build-appimage.sh <version> [binary] [output folder]
#
# The binary is target/release/pressa and the output folder is dist/ unless said otherwise. Nothing is bundled
# but the program and the license texts: the codecs are linked into it, and the window, the graphics and D-Bus
# are found on the system when it starts.
#
# The AppImage carries its update information, so Gear Lever, AppImageUpdate and the like can tell that a newer
# release exists and fetch only what changed: "gh-releases-zsync" names the GitHub releases of this repository and
# the file that holds the checksums of the blocks, pressa-<version>-linux-x86_64.AppImage.zsync. That file is written
# next to the AppImage and has to be attached to the release together with it. It needs zsyncmake (package zsync);
# NO_UPDATE_INFO=1 packs an AppImage without any of this.
#
# appimagetool is taken from $APPIMAGETOOL when that is set, and downloaded otherwise.
set -euo pipefail

version=${1:?usage: build-appimage.sh <version> [binary] [output folder]}
binary=${2:-target/release/pressa}
out=${3:-dist}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
binary=$(cd "$(dirname "$binary")" && pwd)/$(basename "$binary")

icon=$root/crates/pressa/assets/icon-256.png
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
appdir=$work/Pressa.AppDir

# The folders as a Linux desktop expects them, and the same files at the top for the AppImage itself.
install -Dm755 "$binary" "$appdir/usr/bin/pressa"
install -Dm644 "$icon" "$appdir/usr/share/icons/hicolor/256x256/apps/pressa.png"
sed "s/^Type=Application$/Type=Application\nX-AppImage-Version=$version/" "$here/pressa.desktop" >"$work/pressa.desktop"
install -Dm644 "$work/pressa.desktop" "$appdir/usr/share/applications/pressa.desktop"
install -m644 "$work/pressa.desktop" "$appdir/pressa.desktop"
install -m644 "$icon" "$appdir/pressa.png"
ln -s pressa.png "$appdir/.DirIcon"
ln -s usr/bin/pressa "$appdir/AppRun"
doc=$appdir/usr/share/doc/pressa
install -Dm644 "$root/LICENSE" "$doc/LICENSE"
install -m644 "$root/THIRDPARTY_LICENSES.md" "$doc/THIRDPARTY_LICENSES.md"
cp -r "$root/third_party" "$doc/third_party"

tool=${APPIMAGETOOL:-}
if [ -z "$tool" ]; then
  tool=$work/appimagetool
  curl -fsSL --retry 3 -o "$tool" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$tool"
fi

update=()
if [ -z "${NO_UPDATE_INFO:-}" ]; then
  command -v zsyncmake >/dev/null || { echo "zsyncmake is missing (package zsync); install it, or set NO_UPDATE_INFO=1" >&2; exit 1; }
  update=(-u "gh-releases-zsync|echidistanti|pressa|latest|pressa-*-linux-x86_64.AppImage.zsync")
fi

# Runs appimagetool without FUSE, which a build machine or a container may not have. It writes the .zsync into the
# folder it runs in, so it runs in the output folder.
(cd "$out" && ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --no-appstream "${update[@]}" "$appdir" "pressa-$version-linux-x86_64.AppImage")
echo "$out/pressa-$version-linux-x86_64.AppImage"
if [ ${#update[@]} -gt 0 ]; then
  test -f "$out/pressa-$version-linux-x86_64.AppImage.zsync" || { echo "no .zsync was written next to the AppImage" >&2; exit 1; }
  echo "$out/pressa-$version-linux-x86_64.AppImage.zsync"
fi
