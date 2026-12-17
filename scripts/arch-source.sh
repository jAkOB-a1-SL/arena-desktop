#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C
version=$(node -p 'require("./package.json").version')
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1
name=arena-desktop-$version
out=${1:-target/arch-source}
mkdir -p "$out"
if [[ -n $(find "$out" -mindepth 1 -print -quit) ]]; then
  echo "Use a new directory for the Arch sources: $out" >&2
  exit 1
fi
git ls-files -z -- LICENSE index.html package.json package-lock.json tsconfig.json tsconfig.test.json \
  public src src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/build.rs src-tauri/tauri.conf.json \
  src-tauri/capabilities src-tauri/icons src-tauri/src 'tests/*.test.mjs' \
  ':(exclude)src-tauri/src/windows/**' ':(exclude)src-tauri/icons/icon.ico' \
  | sort -z | tar --no-recursion --format=gnu --mtime=@0 --owner=0 --group=0 \
      --numeric-owner --mode=0644 --transform="s,^,$name/," -cf - --null --files-from=- \
  | gzip -n > "$out/$name.tar.gz"
cp packaging/arch/{PKGBUILD,*.desktop,*.metainfo.xml} "$out/"
cd "$out"
source ./PKGBUILD
[[ $pkgname-$pkgver == "$name" && ${#source[@]} == "${#sha256sums[@]}" ]] || {
  echo 'Arch version or checksum count mismatch.' >&2
  exit 1
}
for index in "${!source[@]}"; do
  printf '%s  %s\n' "${sha256sums[index]}" "${source[index]}"
done | sha256sum -c -
