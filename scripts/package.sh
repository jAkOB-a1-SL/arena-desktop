#!/usr/bin/env bash
set -euo pipefail
case ${1:-linux} in
  linux) ;;
  arch) shift; exec bash scripts/package-arch.sh "$@" ;;
  arch-source) shift; exec bash scripts/arch-source.sh "$@" ;;
  *) echo 'Usage: npm run package -- [linux|arch|arch-source] [output-directory]' >&2; exit 2 ;;
esac
separator=$'\x1f'
flags=${CARGO_ENCODED_RUSTFLAGS:-${RUSTFLAGS:-}}
if [[ -z ${CARGO_ENCODED_RUSTFLAGS:-} ]]; then
  flags=${flags// /$separator}
fi
flags+="${flags:+$separator}--remap-path-prefix=$HOME=/build/home"
export CARGO_ENCODED_RUSTFLAGS="${flags}${separator}--remap-path-prefix=$PWD=/build/arena-desktop"
tauri build --ci --bundles appimage,deb,rpm -- --locked
