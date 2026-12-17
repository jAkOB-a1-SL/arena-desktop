# Changelog

## Unreleased — 0.1.0 candidate

### Added

- Shared Tauri and React shell with separate browser contexts: WebKitGTK on Linux and WebView2 on Windows.
- Windows x64 backend, MSI and NSIS configuration, installer CI and optional Windows draft assets. Native Windows validation is pending.
- Native menus, navigation controls, desktop themes, window state and update-check UI.
- AppImage, DEB and RPM builds, isolated WebKit tests and a manual release-draft workflow.
- Graphite and violet desktop controls, light mode, grouped display and application settings, and updated icon colors.
- Arch source PKGBUILD, containerized build and package lifecycle checks, and a separate Arch workflow artifact. The Gentoo template remains experimental.

### Verification

Earlier WSLg smoke checks predate the redesign. Current visual review, native Arch build and install, hosted CI and account-dependent functionality still require [release testing](docs/TESTING.md). Nothing has been published.
