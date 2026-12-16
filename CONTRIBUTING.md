# Contributing

Read [the code of conduct](CODE_OF_CONDUCT.md), [the security policy](SECURITY.md) and [the project acknowledgment](README.md#acknowledgments) first. Keep changes focused, testable and compatible with the MIT license. This repository handles client issues, not Arena account questions.

1. Follow the [development instructions](docs/BUILD.md) on Linux. Use a branch for your change. Do not include profiles, `.env` files, account data or generated packages. Set a public-safe Git identity before committing.
2. Keep React presentation in `src/`, platform integration in `src-tauri/src/browser.rs` and `transfers.rs`, and origin decisions in `policy.rs`. Changes to native permissions or external hosts require justification and tests.
3. Add offline tests. Never automate the live service, change the browser identity to bypass a restriction, intercept credentials, or inject scripts into the website.
4. Run the [checks](docs/BUILD.md#checks-and-production-build), `cargo fmt --manifest-path src-tauri/Cargo.toml` and `git diff --check`. Include dependency lock changes when applicable. Describe untested behavior explicitly.
5. Use descriptive commits and a focused pull request. Include the distro, display server, WebKitGTK version and redacted reproduction steps. Only use actual client screenshots free of personal or restricted content.

See [testing](docs/TESTING.md) for the manual matrix. Release approval is separate from merging changes.
