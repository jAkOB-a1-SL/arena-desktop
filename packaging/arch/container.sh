#!/usr/bin/env bash
set -euo pipefail
[[ -f /etc/arch-release && -d /input && -d /packages && $EUID == 0 ]] || exit 2
export LC_ALL=C.UTF-8
pacman -Syu --needed --noconfirm
useradd --create-home --user-group builder
cd /home/builder
as_builder=(runuser -u builder -- env HOME=/home/builder SOURCE_DATE_EPOCH="$SOURCE_DATE_EPOCH" PKGEXT=.pkg.tar.zst)

case ${1:-} in
  build)
    pacman -S --needed --noconfirm base-devel namcap
    cp /input/{PKGBUILD,*.tar.gz,*.desktop,*.metainfo.xml} .
    "${as_builder[@]}" makepkg --printsrcinfo > .SRCINFO
    mapfile -t dependencies < <(awk '$1 ~ /^(depends|makedepends|checkdepends)$/ {sub(/[<>=].*/, "", $3); print $3}' .SRCINFO)
    pacman -S --needed --noconfirm "${dependencies[@]}"
    "${as_builder[@]}" makepkg --verifysource
    "${as_builder[@]}" env CARGO_PROFILE_TEST_DEBUG=0 makepkg --cleanbuild --check --noconfirm
    packages=(arena-desktop-*-x86_64.pkg.tar.zst)
    [[ ${#packages[@]} == 1 && -s ${packages[0]} ]]
    "${as_builder[@]}" namcap PKGBUILD "${packages[0]}" | tee namcap.log
    if grep -F ' E: ' namcap.log; then exit 1; fi
    "${as_builder[@]}" bash /input/verify.sh archive "${packages[0]}"
    install -m644 "${packages[0]}" /packages/
    sha256sum "${packages[0]}" > /packages/SHA256SUMS
    ;;
  validate)
    (cd /packages && sha256sum --check SHA256SUMS)
    package=(/packages/*.pkg.tar.zst)
    [[ ${#package[@]} == 1 && -s ${package[0]} ]]
    pacman -U --noconfirm "${package[0]}"
    pacman -Qkk arena-desktop
    "${as_builder[@]}" ldd /usr/bin/arena-desktop | tee linked.txt
    if grep -F 'not found' linked.txt; then exit 1; fi
    pacman -S --needed --noconfirm xorg-server-xvfb xorg-xauth xdotool ttf-dejavu mesa imagemagick
    "${as_builder[@]}" mkdir -m700 runtime
    "${as_builder[@]}" env XDG_RUNTIME_DIR=/home/builder/runtime SCREENSHOT_DIR=/home/builder dbus-run-session -- \
      xvfb-run -a -s '-screen 0 1440x1000x24' bash /input/smoke.sh /usr/bin/arena-desktop
    install -m644 preferences-*.png /evidence/
    pacman -Qql arena-desktop | grep -v '/$' > installed-files
    pacman -R --noconfirm arena-desktop
    if pacman -Q arena-desktop 2>/dev/null; then exit 1; fi
    while IFS= read -r path; do
      if [[ -e $path || -L $path ]]; then echo "Not removed: $path" >&2; exit 1; fi
    done < installed-files
    ;;
  *) exit 2 ;;
esac
