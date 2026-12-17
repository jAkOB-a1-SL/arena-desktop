# Installing Arena Desktop on Linux

**Unreleased:** these steps describe a verified candidate or a future release. No public download, AUR package, Gentoo overlay or distribution repository is available yet. See [building from source](BUILD.md) and [test results](TESTING.md).

## Choose and verify a package

Use an x86-64 Linux desktop with X11 or Wayland. After publication, open this project's **Releases**, expand **Assets** and download **one** package and `SHA256SUMS` from the same release. Avoid unrelated similarly named projects. Put both files in an otherwise empty folder, open a terminal there and run:

```sh
sha256sum --ignore-missing --check SHA256SUMS
```

Continue only if the exact package filename is marked `OK`. A checksum detects corruption; it does not authenticate the publisher. Do not run a package if its origin is uncertain. No developer tools or API tokens are required to use a packaged build.

## Install or launch

| Desktop | File | Steps from the download folder |
| --- | --- | --- |
| Ubuntu / Debian | `.deb` | Open in your software installer, or run `sudo apt install ./*.deb`. |
| Fedora (experimental) | `.rpm` | Open in Software, or run `sudo dnf install ./*.rpm`. Respect local signature policy. |
| Arch Linux (pending native validation) | `.pkg.tar.zst` | Inspect with `pacman -Qip ./*.pkg.tar.zst` and `pacman -Qlp ./*.pkg.tar.zst`. On a fully updated system, install the one verified file using `sudo pacman -U ./arena-desktop-0.1.0-1-x86_64.pkg.tar.zst`. |
| Compatible Linux desktop | `.AppImage` | Enable execution under file properties, then double-click. Alternatively run `chmod +x ./*.AppImage` then `./*.AppImage`. Do not use sudo. |

Search the applications menu for **Arena Desktop** after installation, or start `arena-desktop` as your normal desktop user. Choose **Open arena.ai**. The website handles login. [Troubleshooting](TROUBLESHOOTING.md) covers sign-in, FUSE and display failures.

DEB/RPM builds rely on glibc, GTK 3, WebKitGTK 4.1 (libsoup 3), TLS certificates and desktop services. Let the package manager resolve libraries. The DEB declares `libwebkit2gtk-4.1-0` and `libgtk-3-0`; Fedora must provide `libwebkit2gtk-4.1.so.0` and `libgtk-3.so.0`. AppImage bundles libraries but still needs a compatible base system, graphics stack and a working sandbox. FUSE may be necessary. No minimum distro version has been certified.

## Update or uninstall

When a release source is configured, **Check now** requests the latest stable version from GitHub. Download and verify updates manually. Install a newer package in the same format or replace the AppImage after closing the app.

Sign out first. Use `sudo apt remove arena-desktop`, `sudo dnf remove arena-desktop` or `sudo pacman -R arena-desktop`, or move the AppImage to Trash. Uninstalling may leave the local profile behind. Consult [profile storage](../SECURITY.md#trust-boundaries) before moving it. Removing local data does not delete an Arena account.
