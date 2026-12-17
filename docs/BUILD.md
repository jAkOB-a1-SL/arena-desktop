# Building Arena Desktop

## Windows 10 and 11 x64

Use an x64 Windows checkout on a local Windows filesystem, not WSL or a shared `node_modules` directory. Install Node.js 24 with npm, Rust via rustup, Visual Studio Build Tools with **Desktop development with C++**, MSVC x64, Windows SDK, and the [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and [Windows installer tooling](https://v2.tauri.app/distribute/windows-installer/). WiX may require the Windows VBSCRIPT optional feature. Allow access to the dependency registries and Tauri's WiX, NSIS and WebView2 bootstrapper downloads.

Run in PowerShell from the repository root:

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal --component rustfmt
rustup default stable-x86_64-pc-windows-msvc
npm ci --include=optional
npm test
npm run build
cargo check --manifest-path src-tauri/Cargo.toml --locked --all-targets
cargo test --manifest-path src-tauri/Cargo.toml --locked --all-targets
npm run tauri -- dev
```

Close the development app. Use a disposable account for development. For installation candidates:

```powershell
npm run package:windows
./scripts/windows/artifacts.ps1
```

Tauri merges `src-tauri/tauri.windows.conf.json` with the base config on Windows. It uses the same identifier, version, frontend, local capabilities and license resources. The MSI UpgradeCode must remain stable across upgrades. The Windows-specific Rust modules under `src-tauri/src/windows/` use WebView2 directly on Tauri's UI thread. GTK dependencies and the Unix filesystem helpers are Linux-only. Regenerate the multi-resolution Windows icon together with the existing PNGs using `python3 scripts/icons.py` on Linux.

The native bundles go to `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/msi/` and `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. The PowerShell script expects a single candidate per format and a fresh `artifacts/windows/` directory. It normalizes names and creates `SHA256SUMS`. No signing identity is configured. **Windows x64** CI builds on `windows-latest`, uploads `windows-x64`, then tests installation and removal independently for each installer. Do not treat the upload alone as validation.

## Linux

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
