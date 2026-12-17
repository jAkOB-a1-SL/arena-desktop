# Distribution packaging

## Arch Linux

The [PKGBUILD](arch/PKGBUILD) compiles the checked-out Rust and Vite sources, not the DEB. The recipe targets x86-64 and makes no AUR or official distro claim. A successful clean build and installation have not yet been confirmed. Do not distribute an unverified candidate.

Run `npm run package -- arch` from the Git checkout. The [wrapper](../scripts/package-arch.sh) verifies a deterministic source snapshot, pulls the official `archlinux:base` image once and uses its image ID for both containers. Only the build inputs and output folders are mounted. Set `ARCH_IMAGE` to a reviewed `docker.io/library/archlinux@sha256:…` digest for a pinned base. The default `SOURCE_DATE_EPOCH` is the current Git commit time. Locked Rust and npm inputs and a stable filename do not guarantee byte-identical packages across rolling repository updates. Record the image ID and retain `.BUILDINFO` from the package.

1. The first container updates Arch, installs `base-devel`, `namcap` and the dependencies from `makepkg --printsrcinfo`. A normal user runs `makepkg --verifysource` and `makepkg --cleanbuild --check`. `prepare()` fetches the locked dependencies. `build()` embeds Vite assets using Tauri's custom protocol. `check()` runs frontend and Rust tests and validates the launcher and metadata. `package()` installs only into `$pkgdir`. The archive and declared dependencies are checked before installation.
2. A second clean container checks SHA-256 and installs with `pacman -U`. It checks installed files and linked libraries before adding Xvfb and screenshot tools. An unprivileged user launches the installed app twice in a disposable profile, resizes the window and exits. `pacman -R` must remove the package and its owned files. The host package database is not touched.
3. Only after both steps succeed, expect `artifacts/arch/arena-desktop-0.1.0-1-x86_64.pkg.tar.zst`, `SHA256SUMS` and `screenshots/`. Review both window sizes. The smoke test does not visit Arena.

### Native build without containers

On a clean, fully updated Arch system with `base-devel`, Git, Node.js, npm and `namcap`, run as an ordinary user. `--syncdeps` may request permission to install build dependencies; do not run `makepkg` as root.

```sh
npm run package -- arch-source target/arch-source
cd target/arch-source
makepkg --verifysource
makepkg --cleanbuild --syncdeps --check
namcap PKGBUILD ./*.pkg.tar.zst
bash ../../packaging/arch/verify.sh archive ./*.pkg.tar.zst
```

Use a fresh directory each time. The source archive is local, so the PKGBUILD alone is not a remote-source AUR submission. The separate [install guide](../docs/INSTALL.md) explains package inspection, installation and removal.

### Updating inputs

- Keep `pkgver` equal to the project version. Reset `pkgrel` to `1` at a new version and increment it for new distributions of an unchanged version. Synchronize the npm, Cargo and Tauri versions and lockfiles.
- The source command uses the working-tree contents of Git-tracked build inputs, sorted filenames, normalized ownership, mode and timestamp, and `gzip -n`. Add new source files to Git before assembling a release. Untracked files, repository credentials, build outputs, caches and the recipe itself are not inputs.
- After changes, run `npm run package -- arch-source target/review-arch`. A checksum mismatch intentionally fails **after** writing the inputs. Inspect `tar -tzf target/review-arch/*.tar.gz` and compare changes against the reviewed source. Run `sha256sum target/review-arch/{*.tar.gz,*.desktop,*.metainfo.xml}`. Update the three literal digests in the maintained PKGBUILD in `source` order, then rerun with a fresh directory. Never bypass the check.

## Gentoo

This [experimental ebuild](gentoo/arena-desktop-bin.ebuild.in) still uses the x86-64 DEB. It is not a published overlay. Obtain a reviewed DEB, verify its digest and substitute the repository owner, version and checksum. Place the result at `www-client/arena-desktop-bin/arena-desktop-bin-VERSION.ebuild` in a test overlay. Confirm the WebKit slot, multilib paths and resource locations, generate the manifest with `ebuild` and run `pkgcheck scan`. Test installation, upgrades, rendering and removal before distribution.

Review the [release requirements](../docs/RELEASE.md) before submitting any package.
