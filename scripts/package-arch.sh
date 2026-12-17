#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-artifacts/arch}
if [[ -e $out && ( ! -d $out || -n $(find "$out" -mindepth 1 -print -quit) ) ]]; then
  echo "Use an empty destination for Arch artifacts: $out" >&2
  exit 1
fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
scripts/arch-source.sh "$work/input"
cp scripts/smoke.sh packaging/arch/{container,verify}.sh "$work/input/"
mkdir "$work/packages" "$work/evidence"
engine=${CONTAINER_ENGINE:-docker}
image=${ARCH_IMAGE:-docker.io/library/archlinux:base}
if ! command -v "$engine" >/dev/null; then
  echo "Clean Arch build requires $engine. Set CONTAINER_ENGINE=podman to use Podman." >&2
  exit 1
fi
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}
[[ $SOURCE_DATE_EPOCH =~ ^[0-9]+$ ]]
"$engine" pull --platform linux/amd64 "$image"
image_id=$("$engine" image inspect --format '{{.Id}}' "$image")
echo "Arch image: $image_id; SOURCE_DATE_EPOCH=$SOURCE_DATE_EPOCH"
run=("$engine" run --rm --platform linux/amd64 --env SOURCE_DATE_EPOCH
     --mount "type=bind,src=$work/input,dst=/input,readonly")
"${run[@]}" --mount "type=bind,src=$work/packages,dst=/packages" \
  "$image_id" bash /input/container.sh build
"${run[@]}" --mount "type=bind,src=$work/packages,dst=/packages,readonly" \
  --mount "type=bind,src=$work/evidence,dst=/evidence" \
  "$image_id" bash /input/container.sh validate
mkdir -p "$out"
install -m644 "$work/packages/"*.pkg.tar.zst "$work/packages/SHA256SUMS" "$out/"
install -Dm644 "$work/evidence/"*.png -t "$out/screenshots"
(cd "$out" && sha256sum --check SHA256SUMS)
