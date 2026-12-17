# Building on Linux

Run from the project root using the Linux toolchain. Development targets x86-64. Ubuntu 24.04 is the CI target; local verification used Ubuntu 26.04.1 with WSLg. Use a graphical session for interactive testing.

## Ubuntu prerequisites

```sh
sudo apt update
sudo apt install build-essential curl wget file git pkg-config libssl-dev libwebkit2gtk-4.1-dev \
  libxdo-dev libayatana-appindicator3-dev librsvg2-dev patchelf rpm desktop-file-utils \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  python3-yaml python3-jsonschema xvfb xauth xdotool
```

Install [Rust stable](https://rustup.rs/) with `rustfmt` and `clippy`, and [Linux Node.js](https://nodejs.org/) 22.18 or newer with npm. CI uses Node 24. Check the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for other distributions. Do not share `node_modules` across operating systems.

```sh
command -v node npm cargo
node -v && npm -v && rustc -V && pkg-config --modversion webkit2gtk-4.1
rustup component add rustfmt clippy
npm ci --include=optional
cargo fetch --locked --manifest-path src-tauri/Cargo.toml --target x86_64-unknown-linux-gnu
npm run tauri -- dev
```

`npm ci` replaces the generated dependency tree. Preserve both lockfiles. Vite listens on loopback port 1420. Do not use a sensitive profile in a development build. Stop the development process before testing the bundled client.

## Checks and production build

```sh
/usr/bin/python3 -m unittest discover -s tests -v
npm run check && npm test && npm run build
cd src-tauri
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cd ..
xvfb-run -a cargo test --locked --manifest-path src-tauri/Cargo.toml --bin arena-desktop browser::tests::viewport_resizes -- --ignored --exact
xvfb-run -a python3 scripts/test-webkit.py
npm run package
scripts/verify.sh
xvfb-run -a scripts/smoke.sh src-tauri/target/release/arena-desktop
```

The two display-dependent tests are intentionally separate. On a working graphical desktop they can run without `xvfb-run -a`. Use a dedicated display for the smoke script: it focuses, resizes and quits test windows. These tests never log in to Arena. See [manual verification](TESTING.md).

`npm run package` uses the locked Cargo graph and remaps local paths in the release binary. Set `RELEASE_REPOSITORY=OWNER/arena-desktop` at build time **only** for a trusted, real repository. Otherwise the manual update source stays unavailable. Tauri may download bundling tools and the AppImage runtime on first use. For disconnected builds, prepopulate the Tauri tool cache and set `LDAI_RUNTIME_FILE` to a verified local x86-64 type-2 runtime. Set `APPIMAGE_EXTRACT_AND_RUN=1` if build tooling cannot mount AppImages.

The default input for `scripts/verify.sh` is `src-tauri/target/release/bundle`. Use a clean build with one package per format. The verifier extracts the project-built AppImage (which executes its runtime), checks metadata, names the three files consistently and writes `SHA256SUMS` to an empty `artifacts/` directory. Do not use this script on arbitrary downloads. To keep an earlier build, specify a new output directory: `scripts/verify.sh src-tauri/target/release/bundle artifacts/candidate-2`.

For the app only, `npm run tauri -- build --no-bundle` builds a release executable without installers. Regenerate the checked-in PNG icons from `public/mark.svg` with `python3 scripts/icons.py` using librsvg and Cairo. See the [release checklist](RELEASE.md) before distributing binaries.

## Arch Linux

The Arch target builds natively in two disposable x86-64 Arch Linux containers. From the Git checkout with Linux Node, npm, GNU tar, gzip, coreutils and a working Docker engine:

```sh
npm run package -- arch
cd artifacts/arch
sha256sum -c SHA256SUMS
```

Alternatively, use `CONTAINER_ENGINE=podman npm run package -- arch`. No Ubuntu Tauri SDK, host-side `pacman`, or host-side root installation is needed. The build needs registry access, sufficient space for both Cargo builds, and a container host that permits WebKit's sandbox. It fails rather than bypassing sandbox restrictions. The default output must be absent or empty. Specify a different location with `npm run package -- arch artifacts/arch-candidate-2`.

For a native Arch checkout, dependency lists, source archive preparation, and version/checksum maintenance, see [Arch packaging](../packaging/README.md#arch-linux). Do not try to bundle Arch with Tauri's `--bundles` flag.
