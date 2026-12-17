# Verification record and test plan

## Shared Windows and Linux checkout — December 17, 2026

**Windows is not certified.** The Windows implementation has not yet been compiled or exercised on a Windows machine. The results below supersede earlier build claims for this revision.

| Check | Evidence in the WSL sandbox |
| --- | --- |
| Shared frontend | TypeScript, Vite production bundling and 12 Node tests passed, including external confirmation and browser-process failure recovery. |
| Linux | Cargo check, Clippy, formatting, 13 Rust unit tests and a debug Tauri build containing the Vite assets passed. The two display tests were attempted separately. The application and viewport test failed to initialize GTK; the session fixture was denied a loopback socket. |
| Windows logic | Three standalone Rust tests passed on Linux: runtime minimum, DPI/client-area calculations and stale/aborted navigation. These do not compile the COM bindings. |
| Project | 13 Python checks passed, including merged Windows configuration, ICO frames, release gating and repeatable Arch source inputs. The Linux source archive omits Windows-only modules and ICO resources. |
| Windows build and installers | The Windows target is absent and locked Windows dependencies are not cached. Offline Cargo checks stopped at dependency fetching. Windows interop and GitHub network access are blocked. No PowerShell, native build, installation, GUI or uninstallation test has run. No MSI/NSIS packages were produced here. |

### Native Windows verification

The [Windows workflow](../.github/workflows/windows.yml) uses MSVC. On two independent hosted machines, `scripts/windows/smoke.ps1` checks each checksum, installs silently, verifies app metadata and Start Menu registration, waits for the local React shell to acknowledge WebView2 controller initialization, resizes and restarts the application, uninstalls and checks a synthetic profile marker. This is not evidence of pixels, Arena connectivity, cookie persistence or end-user login. Run this script only on disposable hosted machines. The workflow does not automate Arena.

Before calling Windows stable, test the **actual installers** in clean Windows 10 and Windows 11 x64 environments. Record commit, SHA-256, installer type, OS build, WebView2 version, display scales, steps and observed outcomes. Use a permitted test account, non-sensitive files and a clean profile. Keep personal information out of evidence.

- [ ] Verify Start Menu and desktop shortcut behavior, icon and installer permissions. Cover missing/outdated Evergreen and a normal current runtime. Verify actionable errors when provisioning is unavailable.
- [ ] Launch from Start. Check visible preferences, light and dark modes, Alt+Home, Ctrl+, and keyboard focus. Confirm the live Arena page is visible, interactive and fills the area beneath the toolbar.
- [ ] Exercise back, forward, reload, stop, retry after disconnect, external confirmation/cancel and popup restrictions. Test in-page history changes and failure recovery without closing Preferences.
- [ ] Complete normal Arena sign-in, exit fully, restart and verify the expected persistent session. Verify logout persists. Report provider refusals as limitations, never bypass them.
- [ ] Choose and cancel an upload, then submit a permitted test file. Download a benign file, verify contents, check cancellation and ensure no automatic execution.
- [ ] Resize, maximize, minimize and restore. Move across monitors at 100%, 125%, 150% and 200%. Check toolbar hit targets, viewport visibility and saved window size/position after restart.
- [ ] Test close during initialization, clean exits, same-format upgrade over a previous candidate and normal removal with user data retained. Confirm no orphaned shortcuts or processes.

Do not check off an item based solely on CI or the Linux build. Only opt into Windows release assets after completing this review.

## Preferences and Arch changes — December 17, 2026

Ubuntu 26.04.1 LTS under WSL2, in the restricted development sandbox. This is not an Arch test environment.

| Check | Result |
| --- | --- |
| UI and project tests | TypeScript, production Vite, 10 Node tests and 12 Python checks passed. These include deterministic source archives, CI coverage, desktop metadata and text contrast. For the dark theme, main text/background measured 16.06:1, secondary text/card 7.39:1 and primary button text/fill 7.91:1. These are color calculations, not visual verification. |
| Native code | Rust formatting, check, Clippy, 12 unit tests and optimized Tauri build passed. No changes to the remote webview, cookies, browser policy or downloads. |
| Existing formats | Rebuilt AppImage, DEB and RPM using cached tools and the previous local AppImage runtime. All three passed package verification and SHA-256 checks. APT accepted the DEB in a simulated install. These are local test builds, not release assets. |
| Arch inputs | Two source preparations produced identical archives. All three SHA-256 entries matched. Ran `prepare()`, `build()`, `check()` and `package()` offline from the archive on **Ubuntu**, not through Arch `makepkg`. The executable contains the new Vite assets; `ldd` found no missing Ubuntu libraries. Staging checks covered the executable, launcher, AppStream metadata, five icons, notices and resource link. AppStream reported a non-fatal missing content rating. |
| Arch lifecycle | `npm run package -- arch` stopped before container creation. Docker, Podman and native Arch package tools are unavailable. No `.pkg.tar.zst` was produced, installed or removed. The hosted workflow could not be reached here. |
| Live checks | WSLg socket access was denied. Launching the new release binary and explicitly running `viewport_resizes` failed at GTK initialization. The session harness was denied a loopback socket before running. Preferences, the live website, sign-in, uploads and downloads still need verification on this build. |

Review the real `arch-preferences` images after the first successful clean build. In both themes, tab through Open, theme selection, all sizes, update controls and About. Verify visible focus, selected state, readable text, scrolling at 640 × 480, saved theme on restart, and Return to Arena without reloading. The earlier screenshot and WSLg results below predate these changes.

## Local candidate — December 16, 2026

Ubuntu 26.04.1 LTS x86-64 on WSL2 with WSLg, GTK 3.24.52, WebKitGTK 2.52.6, Rust 1.100.1, Linux Node 22.24.0, npm 10.9.9 and TypeScript 5.9.3. This is a local 0.1.0 build, not a published or signed release.

| Check | Result |
| --- | --- |
| Node | Type check, 7 browser-state tests, 3 update tests with mocked responses and Vite production build passed. |
| Rust | Formatting, Clippy with warnings denied, 12 unit tests and optimized Tauri build passed. |
| Repository | Nine Python checks passed, including Tauri schema, version parity, desktop capabilities, documentation, license files and workflow permissions. The staged checkout also passed a clean offline npm install, frontend checks and production Vite build. |
| GTK and WebKit | Both separately invoked display tests passed on WSLg. The viewport filled the area below the toolbar on resize. A loopback fixture passed back/forward and restored a synthetic cookie and local storage in another process. |
| Desktop shell | Observed the real preferences screen. The release binary and each package payload passed two launches, resize to 912 × 648, restoration and clean Ctrl+Q exits under X11 on WSLg. |
| Packages | Generated x86-64 AppImage, DEB and RPM. Verified package metadata, desktop entries, payloads and SHA-256 checksums. APT simulated installation successfully. No system-wide installs performed. |
| Live service | The maintainer reports seeing the real Arena website and using the controls. Not independently repeated during this audit; no automated live traffic. No claim of successful Arena authentication, uploads, downloads or real-account persistence. |
| Hosted CI | Workflow structure checked locally only. No GitHub Actions run, advisory database refresh, remote repository or release was part of the audit. |

The standalone Xvfb experiment lacked a system `xkbcomp`; native display tests used WSLg instead. Mesa reported GPU access warnings but the viewport assertions passed. Smoke checks ran against extracted DEB and RPM executables, not native package-manager installs. The AppImage was launched directly and with `APPIMAGE_EXTRACT_AND_RUN=1`. Enabling media bundling fixed an `appsink` warning in the AppImage. Actual media playback remains untested. A focused keyboard shortcut was required for the shutdown test.

AppImage tooling initially requested an external runtime. The local rebuild used `LDAI_RUNTIME_FILE` from a pre-existing local AppImage for testing only. Rebuild on a controlled release runner with reviewed tooling before distribution; do **not** upload these local candidates. See [build steps](BUILD.md) and [release gates](RELEASE.md).

### Viewport regression

From the project root on WSLg, run the following without a live account or any connection to Arena. The CI workflow also runs this under Xvfb.

```sh
ARENA_DIAGNOSTICS=1 cargo test --locked --manifest-path src-tauri/Cargo.toml --bin arena-desktop browser::tests::viewport_resizes -- --ignored --exact --nocapture
```

The test mounts two WebKit views using the production GTK layout beneath a menu row. A local test document reports `innerWidth` and `innerHeight` through its title. The test checks both native and document sizes initially, after growing and shrinking the window, and after hiding and restoring the site with a changed toolbar inset. It does not inject code into Arena or test its content.

### Reading the navigation trace

Start `ARENA_DIAGNOSTICS=1 npm run tauri -- dev` from a normal WSL terminal and select **Open arena.ai**. The flag adds a nonblocking system DNS check of `arena.ai` on Home, separate from WebKit's proxy and network process. It does not change the destination, trust store, user agent or sandbox.

- No `load_uri https://arena.ai/`: check for a profile or layout error, or a desktop-control error in the toolbar. Home is user-initiated.
- `layout content=… toolbar=… site=…` reports GTK allocations. The content area excludes the native menu and window decorations. The site should fill that width, and its height plus the toolbar should equal the content height. Verify this visually while resizing and after returning from preferences. The first Home request waits for a mapped viewport larger than one pixel in both dimensions.
- `policy=site` permits an Arena document. `policy=frame` permits an identified frame. `policy=check-response` defers ambiguous automatic GETs from Arena until WebKit identifies the main response. The main document must still come from an allowed Arena host. `policy=confirm` is an external handoff, not an embedded login. A denied popup is not proof of a failed main request.
- `resource=html`, `script`, `stylesheet` and `json` report response types, origins and statuses, not response bodies. A JSON response alone does not establish the purpose of a request. Inspect the rendered site and check interactive content, not just the status.
- `system DNS failed`: compare `getent ahosts arena.ai` in that terminal. A proxy may resolve names independently. `TLS certificate rejected` includes certificate flags; verify the system time and CA configuration. Never skip validation.
- `main response` shows the HTTP status, including server refusals. `load=Committed` means a document committed. `load=Finished` alone does not prove success: WebKit also finishes failed loads. If the page is blank after a successful response, check `mapped`, `size`, resource failures and process termination messages. Verify the actual page visually.
- If permitted, compare with `/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/MiniBrowser https://arena.ai/` on the same Ubuntu system. A failure there too points beyond the desktop toolbar. Do not sign in for this comparison.

With diagnostics enabled, `target=` shows the origin and a small set of public path names. Userinfo, query strings, fragments and other paths are omitted. Review domains before sharing. For exact URL inspection on a disposable profile, set `ARENA_INSPECT=1` in a debug build, right-click inside the site, choose **Inspect Element**, open Network and reload. Requests rejected before network dispatch may not appear. Keep full URLs and inspector logs private. Close the inspector and restart without the flags before testing normal login.

## Automated checks to run on a connected host

Follow the README. Rust tests exercise destination handling and filenames. `xvfb-run -a python3 scripts/test-webkit.py` runs two separate GTK test processes against a loopback-only fixture, using the production profile builder with temporary directories. The first checks display mapping, absence of the desktop bridge, loading, back and forward. The second checks whether a synthetic preference cookie and local storage survived. It does not exercise production URL routing, React integration or Arena authentication. The Node tests cover browser state and a mock release response. CI must not query Arena, vote, submit prompts or sign in automatically.

`scripts/smoke.sh` expects a dedicated Xvfb display, xdotool and a build with bundled frontend assets. It waits for React to register events and set the title, resizes the window to 912 × 648, sends the native Quit shortcut, then launches again in the same temporary XDG profile and checks size restoration and clean shutdown. It does not open Arena. Example: `xvfb-run -a scripts/smoke.sh /usr/bin/arena-desktop`.

## Manual release acceptance — pending on the exact release assets

Record commit, package hash, distro, GTK/WebKit versions, display server, date and pass/fail for each candidate. Test on real Ubuntu, Debian, Fedora and Arch desktops. Do not use someone else's account or include credentials, web storage or private content in reports. Obtain the necessary permissions before live testing.

- [ ] Install the DEB using apt and the RPM using dnf in clean VMs without development tools. Inspect package dependencies, menu entries and icons. Launch the verified AppImage with and without FUSE. Confirm minimum glibc/runtime versions.
- [ ] On a clean Arch desktop, inspect the file list and dependencies, install with `pacman -U`, verify `pacman -Qkk arena-desktop`, start from the desktop menu, and uninstall with `pacman -R` after the checks. Confirm the package is gone and unrelated files remain untouched.
- [ ] Launch offline: local preferences render without a site request. Click Open while offline, verify the error, restore networking and retry. Confirm the real website loads as a top-level document without altering its content.
- [ ] Check direct website login with your own permitted account. Quit, restart and check persistence within the session lifetime. Log out, quit and verify logout persists. Record unsupported providers rather than working around restrictions.
- [ ] Navigate two pages, go back/forward, reload, stop and use Home. Confirm external HTTPS prompts show the right host; cancel then accept a benign link. Verify unsupported redirects and popups do not open silently.
- [ ] Use an innocuous file with the site picker if supported. Check download cancel, new-file save and existing-file refusal. Confirm files never auto-open.
- [ ] Compare toolbar hostname with the destination. Check native menus, all shortcuts, fullscreen, focus, theme, manual resize, position, maximization and restoration. Test X11 and Wayland. Check the site has no desktop controls or injected credentials.
- [ ] Confirm network interruptions, TLS errors and expired sessions do not weaken browser policy. Check update availability, offline feedback and the fixed GitHub destination in a release-configured build.
- [ ] Quit by menu, shortcut and native close button. Confirm no lingering app processes, then uninstall cleanly. Capture a screenshot of the actual local preferences without personal data for the README.

Repeat before each release and monthly when permitted, or after reports of website changes. Review the public terms and upstream browser support manually; do not scrape or schedule automated probes against the service.
