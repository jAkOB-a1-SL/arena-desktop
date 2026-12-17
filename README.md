# Arena Desktop

<img src="public/mark.svg" width="76" alt="Arena Desktop icon">

An unofficial, open-source **desktop client for [Arena](https://arena.ai/)**. The same Tauri application and React controls host the real website in WebKitGTK on Linux or Microsoft Edge WebView2 on Windows. The site uses an application-specific browser profile. There is no replacement AI backend, API key setup or desktop account.

**0.1.0 · Unreleased.** Linux builds exist. Windows 10 and 11 x64 are implementation targets, not yet verified supported releases. No native Windows build, installer or live GUI test has been confirmed. See the [verification record](docs/TESTING.md) for what was tested.

[Installation](docs/INSTALL.md) · [Build from source](docs/BUILD.md) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)

## Screenshots

The [previous Preferences screenshot](docs/preferences.png) predates the graphite and violet redesign. Current screenshots are pending visual review. The Arch packaging job captures the installed application with a fresh profile, not account content.

## Using Arena Desktop

1. Launch **Arena Desktop**. Choose the theme and window size for your desktop controls.
2. Select **Open arena.ai**. Arena handles sign-in and determines which features your account can use. Only use the service if eligible under its [terms](https://arena.ai/terms-of-use).
3. Use the toolbar to navigate, reload or stop. Open **Preferences** without closing the site, then choose **Return to Arena**. Confirm external links before opening them in the default browser.

The browser keeps persistent cookies and local storage in its own profile. Sessions can expire. Some third-party login flows, downloads and media features may not work in embedded browsers. Linux prompts for a new file destination. Windows uses WebView2's download interface and file picker. The desktop client never runs downloads. Theme choices do not change Arena's content.

| Shortcut | Action |
| --- | --- |
| Alt+Left / Alt+Right | Back / forward |
| Alt+Home / Ctrl+R | Open Arena / reload |
| Ctrl+, | Preferences |
| F11 / Ctrl+Q | Toggle fullscreen / quit |

## Platforms and installation

Linux requires glibc, GTK 3, WebKitGTK 4.1 and a graphical desktop. Windows requires x64 and the current Microsoft Edge WebView2 Evergreen Runtime. All platforms require trusted certificates and internet access. Packaged builds do not require Rust or Node.js.

| Target | Format | Status |
| --- | --- | --- |
| Windows 10 / 11 x64 | NSIS `.exe` (per user), WiX `.msi` (machine) | [Windows workflow](.github/workflows/windows.yml) implemented; native validation pending |
| Ubuntu / Debian | DEB | Local build; clean-system installation pending |
| Compatible Linux desktops | AppImage | Local build; distribution compatibility pending |
| Fedora | RPM | Experimental local build; Fedora installation pending |
| Arch Linux | `.pkg.tar.zst` | [Source PKGBUILD](packaging/README.md#arch-linux) and clean build workflow; native validation pending, not an AUR listing |
| Gentoo | ebuild | [Experimental template](packaging/README.md#gentoo) only; not submitted |

After publication, download one package and `SHA256SUMS` from this repository's **Releases** page. [Verify the file before installing](docs/INSTALL.md). The optional version check in configured builds only runs on request. It does not install software.

## Development

Install the [platform build prerequisites](docs/BUILD.md), including stable Rust and native Node.js with npm. Use separate Windows and Linux checkouts. From the checkout:

```sh
npm ci --include=optional
npm run tauri -- dev
```

For Windows installers use `npm run package:windows` on native Windows. For AppImage, DEB and RPM, use `npm run package` and `scripts/verify.sh`. For a clean Arch build and install test, use `npm run package -- arch` with Docker or Podman. See [build and test instructions](docs/BUILD.md) for the full checks. If the page is blank, start with [display, network and login troubleshooting](docs/TROUBLESHOOTING.md). Never disable TLS or the browser sandbox.

## Contributing and support

Read [Contributing](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Report reproducible desktop issues without personal data. Use [private reporting](SECURITY.md) for security concerns. Arena account and service support are outside the scope of this client.

## Acknowledgments

This project was made possible with the help of Arena.ai and their promotional campaign offering $50 worth of API tokens, which supported its AI-assisted development. However, Arena Desktop is an independent, community-developed project and is not officially supported, sponsored, maintained or endorsed by Arena.ai.

Thanks to the Tauri, Rust, React, GTK and WebKitGTK communities. The promotional credit supported development; it is not a credit or entitlement for users of this client.

## License

The original client code and project icon are distributed under the [MIT License](LICENSE). Third-party software retains its own licenses. Arena's trademarks, service, website and content belong to their respective owners and are not licensed under this project's MIT license.
