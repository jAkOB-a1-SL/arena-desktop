# Verification record and test plan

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

Record commit, package hash, distro, GTK/WebKit versions, display server, date and pass/fail for each candidate. Test on real Ubuntu, Debian and Fedora desktops. Do not use someone else's account or include credentials, web storage or private content in reports. Obtain the necessary permissions before live testing.

- [ ] Install the DEB using apt and the RPM using dnf in clean VMs without development tools. Inspect package dependencies, menu entries and icons. Launch the verified AppImage with and without FUSE. Confirm minimum glibc/runtime versions.
- [ ] Launch offline: local preferences render without a site request. Click Open while offline, verify the error, restore networking and retry. Confirm the real website loads as a top-level document without altering its content.
- [ ] Check direct website login with your own permitted account. Quit, restart and check persistence within the session lifetime. Log out, quit and verify logout persists. Record unsupported providers rather than working around restrictions.
- [ ] Navigate two pages, go back/forward, reload, stop and use Home. Confirm external HTTPS prompts show the right host; cancel then accept a benign link. Verify unsupported redirects and popups do not open silently.
- [ ] Use an innocuous file with the site picker if supported. Check download cancel, new-file save and existing-file refusal. Confirm files never auto-open.
- [ ] Compare toolbar hostname with the destination. Check native menus, all shortcuts, fullscreen, focus, theme, manual resize, position, maximization and restoration. Test X11 and Wayland. Check the site has no desktop controls or injected credentials.
- [ ] Confirm network interruptions, TLS errors and expired sessions do not weaken browser policy. Check update availability, offline feedback and the fixed GitHub destination in a release-configured build.
- [ ] Quit by menu, shortcut and native close button. Confirm no lingering app processes, then uninstall cleanly. Capture a screenshot of the actual local preferences without personal data for the README.

Repeat before each release and monthly when permitted, or after reports of website changes. Review the public terms and upstream browser support manually; do not scrape or schedule automated probes against the service.
