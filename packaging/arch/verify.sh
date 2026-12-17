#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
source ./PKGBUILD
expected="$pkgname-$pkgver-$pkgrel-x86_64"
case ${1:-} in
  archive)
    [[ ${2##*/} == "$expected.pkg.tar.zst" ]]
    zstd --test --quiet "$2"
    [[ $(pacman -Qp "$2") == "$pkgname $pkgver-$pkgrel" ]]
    root=$(mktemp -d)
    trap 'rm -rf -- "$root"' EXIT
    bsdtar -xf "$2" -C "$root"
    if [[ -n $(find "$root" -mindepth 1 -maxdepth 1 ! -name usr ! -name .PKGINFO \
        ! -name .BUILDINFO ! -name .MTREE -print -quit) ]]; then
      echo 'Unexpected top-level Arch package entry.' >&2
      exit 1
    fi
    grep -Fxq 'arch = x86_64' "$root/.PKGINFO"
    grep -Fxq 'license = MIT' "$root/.PKGINFO"
    for dependency in "${depends[@]}"; do
      grep -Fxq "depend = $dependency" "$root/.PKGINFO"
    done
    test -s "$root/.BUILDINFO"
    test -s "$root/.MTREE"
    ;;
  tree) root=${2:?Expected a staging directory} ;;
  *) exit 2 ;;
esac
src="src/$pkgname-$pkgver"
binary="$root/usr/bin/$pkgname"
share="$root/usr/share"
icons="$share/icons/hicolor"
test -x "$binary"
readelf -h "$binary" | grep -F 'Advanced Micro Devices X86-64'
cmp "$_id.desktop" "$share/applications/$_id.desktop"
cmp "$_id.metainfo.xml" "$share/metainfo/$_id.metainfo.xml"
desktop-file-validate "$share/applications/$_id.desktop"
appstreamcli validate --no-net "$share/metainfo/$_id.metainfo.xml"
cmp "$src/public/mark.svg" "$icons/scalable/apps/$pkgname.svg"
cmp "$src/src-tauri/icons/32x32.png" "$icons/32x32/apps/$pkgname.png"
cmp "$src/src-tauri/icons/128x128.png" "$icons/128x128/apps/$pkgname.png"
cmp "$src/src-tauri/icons/128x128@2x.png" "$icons/256x256/apps/$pkgname.png"
cmp "$src/src-tauri/icons/icon.png" "$icons/512x512/apps/$pkgname.png"
cmp "$src/LICENSE" "$share/licenses/$pkgname/LICENSE"
cmp "$src/LICENSE" "$root/usr/lib/Arena Desktop/LICENSE"
cmp "$src/node_modules/react/LICENSE" "$root/usr/lib/Arena Desktop/licenses/react-react-dom-scheduler.txt"
cmp "$src/node_modules/@tauri-apps/api/LICENSE-MIT" "$root/usr/lib/Arena Desktop/licenses/tauri-api.txt"
if [[ $(find "$root/usr" \( -type f -o -type l \) | wc -l) -ne 12 ]]; then
  echo 'Unexpected package payload' >&2
  exit 1
fi
