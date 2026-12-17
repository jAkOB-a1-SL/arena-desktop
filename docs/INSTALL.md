# Installing Arena Desktop

**Unreleased:** these steps describe a verified candidate or a future release. No public download, AUR package, Gentoo overlay or distribution repository is available yet. See [building from source](BUILD.md) and [test results](TESTING.md).

## Windows 10 and 11 x64

**Pending native validation.** Only use a verified candidate or a published release. Choose one installer, not both:

- `Arena-Desktop-0.1.0-x64.exe` — per-user NSIS installer under `%LOCALAPPDATA%\Arena Desktop`. Recommended for an ordinary Windows account. The interactive finish page offers a desktop shortcut.
- `Arena-Desktop-0.1.0-x64.msi` — WiX Windows Installer under `%ProgramFiles%\Arena Desktop`, intended for machine-wide deployment. May require administrator approval.

Download `SHA256SUMS` from the same release. In PowerShell run `Get-FileHash .\Arena-Desktop-0.1.0-x64.exe -Algorithm SHA256` (substitute the actual file) and compare the entire digest with the corresponding entry. This is not publisher authentication. No signing certificate is configured; do not override Windows security policy.

Run the trusted installer, then start **Arena Desktop** from Start. Use the current [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). The configured minimum is major version 120, not a recommendation to use an old runtime. The installers embed Microsoft's **bootstrapper**, not the entire runtime. Internet access may be needed to install or update it. In an offline deployment provision Evergreen separately before installation.

Close the app before updating and use the same installer format. Remove via Windows Settings → Apps. Normal installation, updates and uninstallation are designed to retain site and desktop data under `%LOCALAPPDATA%\app.arenadesktop.client` and window state under `%APPDATA%\app.arenadesktop.client`. **Delete the application data** in NSIS, if explicitly selected, can erase this data. Do not select it to preserve preferences or sign-in. Sign out on a shared machine first. Removing a local profile does not revoke a server session or remove downloaded files.

## Linux: choose and verify a package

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
