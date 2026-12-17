# Security policy

No stable release is supported yet. After publication, fixes will target the latest stable release. Report client issues privately via GitHub **Security → Report a vulnerability** when enabled. If no private channel is available, request one from the maintainer without disclosing details publicly. Do not include credentials, tokens, full URLs, cookies, private files, chats or raw browser traces. Report service-side issues to the service operator, not this repository.

Include the affected app version, package type, operating system, WebKitGTK or WebView2 version, impact and minimal steps using synthetic data. Keep the report private until a fix and disclosure plan are agreed. Never send a live profile. The [project acknowledgment](README.md#acknowledgments) describes the relationship with Arena.ai.

## Trust boundaries

- Local assets are the only intended Tauri IPC clients. The production shell is restricted to the local app origin, with no remote capability, frames or general-purpose shell/filesystem APIs. Only local development permits the loopback Vite origin. Never run an untrusted development server.

### Windows

- The bundled shell uses `http://tauri.localhost`. A separate WebView2 controller displays Arena with web messages, host objects, developer tools, password autosave and general autofill disabled. There is no remote Tauri bridge, cookie transfer or script injection.
- Top-level requests are restricted to the same HTTPS site hosts as Linux. Internal user-initiated popups reuse the current view. Only a confirmed user link can open another HTTPS site externally. The full link stays native. Unsupported schemes and site permission requests are denied.
- The controller allows downloads from HTTPS or an Arena-origin blob while the site is visible. WebView2 owns the UI and file destination. The app does not open downloaded files. System or provider restrictions still apply.
- Separate `site` and `shell` profile folders under `%LOCALAPPDATA%\app.arenadesktop.client` belong to the Windows user and may contain sensitive information. Do not submit these folders for diagnostics. Normal uninstall is intended to retain them. Explicitly selecting NSIS application-data removal can erase them. Sign out first.

### Linux

- The remote site uses a separate WebKitGTK widget, data manager and context, not a Tauri webview, iframe or proxy. It gets no custom JavaScript, native IPC object or Tauri capabilities. The service supplies its own CSP. Navigation and popup policy are not network filters: the site may still load third-party resources.
- Main-document navigation is restricted to exact HTTPS hosts, including at response time. WebKit-identified HTTPS subframes can load without authorizing the same destination as a top-level document. If WebKit omits frame metadata, a non-gesture HTTPS GET initiated by a loaded Arena document can reach the network before response policy can distinguish the frame. This exception excludes explicit document requests, form submissions, redirects and popups. Untrusted main responses cannot be displayed. External links require confirmation before handoff to the system browser.
- Desktop controls receive an allowlisted hostname and loading/history flags, not full URLs. `ARENA_DIAGNOSTICS=1` prints origins (including external hosts) and resource types locally. In debug builds only, `ARENA_INSPECT=1` enables the site view's native Web Inspector. Use a disposable profile for inspection, never export raw traces, and restart without either flag before signing in.
- WebKit handles login and uploads. The application has no independent account, passwords, analytics or secrets. WebKit manages persistent cookies and site storage. **They are sensitive and not guaranteed to be encrypted on disk.** Protect the OS account and use disk encryption. No credential import/export is supported.
- The site data directory is `$XDG_DATA_HOME/app.arenadesktop.client/site` (default `~/.local/share/app.arenadesktop.client/site`); the cache is `$XDG_CACHE_HOME/app.arenadesktop.client/site` (default `~/.cache/app.arenadesktop.client/site`). The app requests mode `0700` for both. Removing the application may leave these profiles in place. Sign out and close the app before resetting them. Keep them out of shared backups.
- Downloads require a local destination. The application requests no overwrite and does not launch downloaded content. Updates are manual and use a compile-time repository identifier, not caller-supplied URLs. Checksums alone do not prove publisher authenticity.

Treat these as design constraints pending the release tests. Keep WebKitGTK and application packages updated. AppImages may contain their own browser libraries; replacing the AppImage may be necessary even after OS updates. Never disable TLS validation or the browser sandbox to resolve compatibility problems.
