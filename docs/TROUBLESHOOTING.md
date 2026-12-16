# Troubleshooting

## The application does not start

- Start `arena-desktop` in a terminal, or run the verified AppImage from its folder. If FUSE mounting fails, try `./*.AppImage --appimage-extract-and-run` or the distro package. Never launch as root.
- Confirm a working Linux graphical session. On WSL2, check WSLg and whether a simple GTK application opens. Display variables alone do not prove access. For automated tests install Xvfb, `xauth`, `x11-xkb-utils` and `xdotool` on the test host.
- If your package manager cannot satisfy GTK/WebKit or glibc dependencies, do not force installation. Try a build for your distribution. Window position restoration may be limited by the Wayland compositor.

## The page is blank or fails to load

Check connectivity, DNS, system time, trusted certificates, WebKitGTK updates and your proxy. Use Retry or Alt+Home. Keep TLS validation, WebKit sandboxing and site restrictions enabled. A successful HTTP response alone does not demonstrate that the page rendered.

For development, run `ARENA_DIAGNOSTICS=1 npm run tauri -- dev` with a disposable profile and choose **Open arena.ai** manually if permitted. Check that the mapped site area fills the window below the toolbar. [Diagnostic details](TESTING.md#reading-the-navigation-trace) explain the trace. It can reveal visited origins; never post a raw log.

## Sign-in, files or media do not work

Only `arena.ai`, `www.arena.ai` and `auth.arena.ai` are allowed as main documents. Third-party sign-in, verification challenges, popups and redirects may be incompatible. An external browser has a separate profile. Never copy authentication data or work around a provider refusal. Check [local storage permissions](../SECURITY.md#trust-boundaries) if a persistent login expires unexpectedly.

Choose a new filename when saving. The client refuses overwrites and does not auto-open files. Camera, microphone and other website permission requests are denied. Features requiring those permissions are unavailable.

## Build or update issues

If Vite or Tauri reports a missing native binding, check that `command -v node` and `command -v npm` point to Linux programs. Activate the Linux toolchain, then run `npm ci --include=optional`. Do not discard the lockfiles. For Rust dependency errors check registry access and rerun the [locked build](BUILD.md).

“No release source in this build” is normal for a local build. Update checks are opt-in and depend on the configured public repository and GitHub API availability. Do not install files from unrelated projects.
