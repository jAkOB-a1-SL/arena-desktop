# Maintainer release checklist

No remote or public release is required to build locally. The following publication steps are for the repository owner only, after review and explicit approval. Never upload local audit artifacts as a substitute for reviewed release builds.

## Before any public use

- Review [Arena's terms](https://help.arena.ai/articles/5629909088-terms-of-use), particularly branding, framing, redistribution and automation restrictions. Obtain written clearance for the application name, client distribution and any third-party screenshots or reconsider the name and scope before going public. The [promotional acknowledgment](../README.md#acknowledgments) is not trademark authorization or an endorsement. Confirm the campaign wording and amount against the maintainer's records. Do not publish redemption codes or private correspondence.
- The MIT license applies to original work. Verify third-party redistribution obligations separately. Packages include the project license, the common React/React DOM/Scheduler notice and the Tauri JS API notice. Review the Rust dependency graph and actual AppImage contents, including GTK/WebKit, GStreamer, deployment tools and runtime. Preserve required notices, source offers and license texts. Do not publish if those obligations remain unresolved.
- Check both lockfiles, local [builds](BUILD.md), [test evidence](TESTING.md), and the entire proposed Git tree. Confirm public author name and GitHub no-reply email. Check `git diff --cached --stat`, `git diff --cached --check`, then `git diff --cached` privately. Do not include profiles, private identifiers or generated packages.

## First repository setup

After approval, from the reviewed checkout with the desired public author identity:

```sh
git commit -m 'feat: introduce Arena Desktop for Linux with isolated WebKitGTK browsing'
gh auth status
owner=$(gh api user --jq .login)
gh repo create "$owner/arena-desktop" --public --description 'An unofficial, open-source Linux desktop client for Arena AI.'
git remote add origin "https://github.com/$owner/arena-desktop.git"
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push -u origin main
```

Use a repository owner or organization authorized to publish. Confirm the GitHub credential can push workflow files without granting unrelated permissions. Recommended topics: `linux`, `desktop-client`, `tauri`, `rust`, `webkitgtk`, `react`, `typescript`, `appimage`, `deb`, `rpm`. Enable private vulnerability reporting and review bot permissions. Protect `main` and release tags, configure the `production` environment to require review and permit only protected version tags. Avoid personal tokens in workflows. Review and pin action revisions before the first production run.

## Version and release process

For Windows, run **Windows x64** on the proposed commit and review both installer jobs, not just the `windows-x64` upload. Complete the [Windows checklist](TESTING.md#native-windows-verification) and signing review. Windows inclusion is opt-in and defaults to false, so a Linux-only draft does not require a Windows job. Once approved, use `gh workflow run release.yml --ref v0.1.0 -f include_windows=true` with the actual tag. The draft waits for both workflows, checks the additional MSI and EXE digests, and appends them to the manifest. Retest the exact draft assets before any publication. Do not publish untested or modified artifacts.

Follow semantic versioning `MAJOR.MINOR.PATCH`; tags must match `vMAJOR.MINOR.PATCH`. Before 1.0, bump minor for breaking changes or new capabilities, patch for compatible fixes. At 1.0 and later bump major for breaking changes. Keep the npm manifest/lock, Cargo manifest/lock and Tauri version synchronized. Update the changelog and commit these changes before tagging. Do not move published tags.

1. Confirm **Linux checks** succeeded on the intended commit, including the [Arch source checksums](../packaging/README.md#updating-inputs). Manually dispatch **Linux packages** from `main` with `gh workflow run linux.yml --ref main`. The `linux-x86_64` artifact contains the three Tauri bundles. The separate `arch-linux-x86_64` artifact requires a successful build, archive inspection, clean install, launch, resize, restart and removal. Review the `arch-preferences` screenshots separately. The draft workflow checks each manifest before combining the four package hashes. A workflow artifact is not a release. Download and test the actual files on clean native systems. Review the actual GStreamer plugins shipped in the AppImage and ensure that all bundled libraries have appropriate notices.
2. With approval, tag the tested commit and explicitly dispatch the draft workflow **on the tag**. Pushing a tag alone does not create or publish a release.

   ```sh
   git tag -a v0.1.0 -m 'Arena Desktop 0.1.0'
   git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin v0.1.0
   gh workflow run release.yml --ref v0.1.0
   gh run list --workflow release.yml --limit 5
   ```

3. The release workflow checks tag syntax and version parity, calls the package workflow, then waits for configured environment approvals. Only the draft job requests `contents: write`. Review the exact tag artifacts before approval. A failed test or empty package set must block drafting. If an upload fails, check for an incomplete draft; never publish it.
4. Review generated notes and fill in the release-note structure below. Compare all assets and hashes against the CI output. Repeat the manual checks on the actual release packages. After a separate explicit approval, publish the complete draft:

   ```sh
   gh release view v0.1.0 --json isDraft,assets,body
   gh release edit v0.1.0 --draft=false
   ```

5. Verify the public asset downloads and checksums before adding a release link and changing the support status in the README. Record the tested distro versions and known issues. Checksums are not publisher signatures.

## Release-note structure

- **Highlights:** user-visible features, fixes and breaking changes.
- **Downloads:** list only tested assets, architecture, dependencies and checksum verification. Link to `docs/INSTALL.md` at the tag.
- **Tested environments:** distributions, desktops, WebKitGTK versions, package install/upgrade results and limitations.
- **Privacy and compatibility:** sign-in and permission caveats, profile changes and any migration steps.
- **Acknowledgments and licenses:** include the approved README statement, third-party notices and applicable source information.
- **Changes and contributors:** review the generated notes and remove private or misleading information.
