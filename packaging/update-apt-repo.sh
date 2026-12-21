#!/bin/bash
# Rebuild the signed apt repository from Debian packages in ./debs.
# Modified for Alacritty Enhanced.
set -euo pipefail

repo_dir=${1:?repository directory}
deb_dir=${2:?deb directory}

rm -rf "$repo_dir/dists" "$repo_dir/pool"
mkdir -p "$repo_dir/pool/main/a/alacritty-enhanced" \
  "$repo_dir/dists/stable/main/binary-amd64" \
  "$repo_dir/dists/stable/main/binary-arm64"

cp "$deb_dir"/*.deb "$repo_dir/pool/main/a/alacritty-enhanced/"

(
  cd "$repo_dir"
  dpkg-scanpackages --arch amd64 pool /dev/null > dists/stable/main/binary-amd64/Packages
  dpkg-scanpackages --arch arm64 pool /dev/null > dists/stable/main/binary-arm64/Packages
  gzip -kf dists/stable/main/binary-amd64/Packages
  gzip -kf dists/stable/main/binary-arm64/Packages
  apt-ftparchive \
    -o APT::FTPArchive::Release::Origin="Alacritty Enhanced" \
    -o APT::FTPArchive::Release::Label="Alacritty Enhanced" \
    -o APT::FTPArchive::Release::Suite=stable \
    -o APT::FTPArchive::Release::Codename=stable \
    -o APT::FTPArchive::Release::Architectures="amd64 arm64" \
    -o APT::FTPArchive::Release::Components=main \
    release dists/stable > dists/stable/Release
)

gpg --batch --yes --pinentry-mode loopback \
  --passphrase "${APT_GPG_PASSPHRASE}" \
  --detach-sign --armor \
  --output "$repo_dir/dists/stable/Release.gpg" \
  "$repo_dir/dists/stable/Release"
gpg --batch --yes --pinentry-mode loopback \
  --passphrase "${APT_GPG_PASSPHRASE}" \
  --clearsign \
  --output "$repo_dir/dists/stable/InRelease" \
  "$repo_dir/dists/stable/Release"
