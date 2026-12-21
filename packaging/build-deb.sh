#!/bin/bash
# Build a Debian package for Alacritty Enhanced.
# Modified for Alacritty Enhanced.
set -euo pipefail

version=${1:?version}
arch=${2:?architecture}
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT

install -d "$root/DEBIAN" \
  "$root/usr/bin" \
  "$root/usr/share/applications" \
  "$root/usr/share/man/man1" \
  "$root/usr/share/man/man5" \
  "$root/usr/share/man/man7" \
  "$root/usr/share/icons/hicolor/scalable/apps" \
  "$root/usr/share/alacritty-enhanced"

install -m 755 target/release/alacritty "$root/usr/bin/alacritty-enhanced"
install -m 644 extra/linux/Alacritty.desktop "$root/usr/share/applications/Alacritty-Enhanced.desktop"
install -m 644 extra/logo/alacritty-term.svg "$root/usr/share/icons/hicolor/scalable/apps/Alacritty-Enhanced.svg"
tic -xe alacritty,alacritty-direct -o "$root/usr/share/alacritty-enhanced" extra/alacritty.info

scdoc < extra/man/alacritty.1.scd | gzip -c > "$root/usr/share/man/man1/alacritty-enhanced.1.gz"
scdoc < extra/man/alacritty-msg.1.scd | gzip -c > "$root/usr/share/man/man1/alacritty-enhanced-msg.1.gz"
scdoc < extra/man/alacritty.5.scd | gzip -c > "$root/usr/share/man/man5/alacritty-enhanced.5.gz"
scdoc < extra/man/alacritty-bindings.5.scd | gzip -c > "$root/usr/share/man/man5/alacritty-enhanced-bindings.5.gz"
scdoc < extra/man/alacritty-escapes.7.scd | gzip -c > "$root/usr/share/man/man7/alacritty-enhanced-escapes.7.gz"

cat > "$root/DEBIAN/control" <<EOF
Package: alacritty-enhanced
Version: $version
Section: x11
Priority: optional
Architecture: $arch
Maintainer: cngeeks <cngeeks@gmail.com>
Depends: libc6, libfontconfig1, libfreetype6, libgcc-s1, libgl1, libxcb1, libxkbcommon0
Description: Alacritty Enhanced terminal emulator
 Modified fork of Alacritty with OS and host-specific configuration imports.
EOF

out="alacritty-enhanced_${version}_${arch}.deb"
dpkg-deb --build --root-owner-group "$root" "$out"
echo "$out"
