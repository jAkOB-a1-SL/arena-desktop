# Community packaging drafts

These are **unpublished, experimental templates**, not AUR entries or a Gentoo overlay. Both repackage the x86-64 DEB, including its launcher, icons and license. Do not submit either until redistribution is cleared and the exact binary passes native testing. Check the archive contents, dynamic dependencies, glibc baseline and resource paths each release.

1. Obtain a reviewed `arena-desktop_VERSION_amd64.deb` and verify its digest against the release. Replace `@OWNER@` with the approved repository owner. Do not commit local paths or use a checksum bypass.
2. **Arch:** copy `arch/PKGBUILD.in` to a clean `PKGBUILD`, substitute `@VERSION@` (no `v`) and `@DEB_SHA256@`, add the consenting maintainer's contact, then run `makepkg --verifysource`, `makepkg --cleanbuild --syncdeps`, `namcap PKGBUILD` and `makepkg --printsrcinfo > .SRCINFO`. Check the build in a clean chroot before considering an AUR submission.
3. **Gentoo:** copy `gentoo/arena-desktop-bin.ebuild.in` to `www-client/arena-desktop-bin/arena-desktop-bin-VERSION.ebuild` in a test overlay. Add appropriate overlay metadata. Confirm the WebKit slot, `lib` layout and any multilib adjustments, run `ebuild arena-desktop-bin-VERSION.ebuild manifest`, compare the fetched DEB to the reviewed digest, then run `pkgcheck scan` and test the merge in a disposable system.
4. Test launcher integration, sandboxed rendering, upgrades and uninstall on each distro. Record actual results in the release notes. Do not claim distro endorsement.
