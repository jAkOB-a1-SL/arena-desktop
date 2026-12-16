#!/usr/bin/env bash
set -euo pipefail
shopt -s nullglob
base=${1:-src-tauri/target/release/bundle}
deb=("$base"/deb/*.deb)
rpm=("$base"/rpm/*.rpm)
image=("$base"/appimage/*.AppImage)
if (( ${#deb[@]} != 1 || ${#rpm[@]} != 1 || ${#image[@]} != 1 )); then
  echo 'Expected one package of each type (DEB, RPM, AppImage).' >&2
  exit 1
fi
version=$(node -p 'require("./package.json").version')
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
rpm_query=(rpm --dbpath "$temp/rpmdb")
[[ $(dpkg-deb -f "$deb" Package) == arena-desktop ]]
[[ $(dpkg-deb -f "$deb" Version) == "$version" ]]
[[ $(dpkg-deb -f "$deb" Architecture) == amd64 ]]
[[ $("${rpm_query[@]}" -qp --qf '%{NAME}:%{VERSION}:%{ARCH}' "$rpm") == "arena-desktop:$version:x86_64" ]]
"${rpm_query[@]}" -K --nosignature "$rpm"
"${rpm_query[@]}" -qpl "$rpm" | grep -Fx /usr/bin/arena-desktop
"${rpm_query[@]}" -qpl "$rpm" | grep -Fx '/usr/lib/Arena Desktop/LICENSE'
dpkg-deb -x "$deb" "$temp/deb"
appimage=$(realpath "$image")
test -x "$appimage"
[[ ${appimage##*/} == *"_${version}_amd64.AppImage" ]]
(cd "$temp" && env -u APPIMAGE_EXTRACT_AND_RUN "$appimage" --appimage-extract >/dev/null)
test -x "$temp/squashfs-root/AppRun"
test -s "$temp/squashfs-root/usr/lib/gstreamer-1.0/libgstapp.so"
for root in "$temp/deb" "$temp/squashfs-root"; do
  test -x "$root/usr/bin/arena-desktop"
  cmp LICENSE "$root/usr/lib/Arena Desktop/LICENSE"
  cmp node_modules/react/LICENSE "$root/usr/lib/Arena Desktop/licenses/react-react-dom-scheduler.txt"
  cmp node_modules/@tauri-apps/api/LICENSE-MIT "$root/usr/lib/Arena Desktop/licenses/tauri-api.txt"
  desktop-file-validate "$root"/usr/share/applications/*.desktop
  if LC_ALL=C grep -aFq "$HOME/" "$root/usr/bin/arena-desktop"; then
    echo 'Executable contains local home paths. Rebuild with npm run package.' >&2
    exit 1
  fi
done
out=${2:-artifacts}
mkdir -p "$out"
if [[ -n $(find "$out" -mindepth 1 -print -quit) ]]; then
  echo 'Use an empty destination to avoid mixing release artifacts.' >&2
  exit 1
fi
install -m644 "$deb" "$out/arena-desktop_${version}_amd64.deb"
install -m644 "$rpm" "$out/arena-desktop-${version}-1.x86_64.rpm"
install -m755 "$image" "$out/arena-desktop-${version}-x86_64.AppImage"
(cd "$out" && sha256sum -- *.AppImage *.deb *.rpm > SHA256SUMS && sha256sum -c SHA256SUMS)
