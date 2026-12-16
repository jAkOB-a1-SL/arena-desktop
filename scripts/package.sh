#!/usr/bin/env bash
set -euo pipefail
separator=$'\x1f'
flags=${CARGO_ENCODED_RUSTFLAGS:-${RUSTFLAGS:-}}
if [[ -z ${CARGO_ENCODED_RUSTFLAGS:-} ]]; then
  flags=${flags// /$separator}
fi
flags+="${flags:+$separator}--remap-path-prefix=$HOME=/build/home"
export CARGO_ENCODED_RUSTFLAGS="${flags}${separator}--remap-path-prefix=$PWD=/build/arena-desktop"
tauri build --ci --bundles appimage,deb,rpm -- --locked
