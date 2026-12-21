# Alacritty Enhanced

This repository is a modified fork of Alacritty. It is not the official
Alacritty project.

## Changes

- Configuration imports expand `${ALACRITTY_OS}` and `${HOST_NAME}`.
- The application name is Alacritty Enhanced.
- The default window title is `Alacritty Enhanced`.
- The default window class and Wayland app_id are `Alacritty-Enhanced`, so the
  desktop icon stays separate from official Alacritty.
- The command installed by the packages is `alacritty-enhanced`.
- The configuration directory stays `alacritty`, so existing
  `~/.config/alacritty/alacritty.toml` files keep working.
- IPC sockets use a separate prefix, so this build does not attach to an
  official Alacritty process.

`${ALACRITTY_OS}` is `macos`, `linux`, `windows`, or `bsd`.

`${HOST_NAME}` is a lowercase machine label. The lookup order is
`ALACRITTY_HOST_NAME`, `HOST_NAME`, then the platform host name. IP addresses,
numeric labels, and `localhost` are skipped. If no usable label exists, that
one import is skipped.

Example:

```toml
[general]
import = [
  "common.toml",
  "${ALACRITTY_OS}.toml",
  "hosts/${HOST_NAME}.toml",
]
```

## Sync upstream

```sh
git remote add upstream https://github.com/alacritty/alacritty.git
git fetch upstream --tags
git checkout enhanced
git merge upstream/master
```

Resolve conflicts, then push `enhanced`. Release tags use the form
`v0.18.0-enhanced.<n>`.

## Install

macOS, after trusting the tap:

```sh
brew install --cask cngeeks/tap/alacritty-enhanced
```

The macOS build is not signed or notarized. Homebrew marks the downloaded
app with the quarantine attribute, and macOS then blocks the app and the
`alacritty-enhanced` command. After installation, clear those attributes:

```sh
xattr -cr /Applications/Alacritty-Enhanced.app
```

`xattr -c` removes the extended attributes, and `-r` applies that to the
whole app bundle. This removes the quarantine flag, so the security check
no longer blocks launch. It does not sign or notarize the app. Run the
same command again after a reinstall or upgrade, because Homebrew marks
the new copy again.

Debian and Ubuntu:

```sh
curl -fsSL https://raw.githubusercontent.com/cngeeks/alacritty-enhanced/gh-pages/alacritty-enhanced.asc \
  | sudo gpg --dearmor -o /usr/share/keyrings/alacritty-enhanced.gpg
echo "deb [signed-by=/usr/share/keyrings/alacritty-enhanced.gpg] https://raw.githubusercontent.com/cngeeks/alacritty-enhanced/gh-pages stable main" \
  | sudo tee /etc/apt/sources.list.d/alacritty-enhanced.list
sudo apt update
sudo apt install alacritty-enhanced
```

Windows:

```sh
scoop bucket add cngeeks https://github.com/cngeeks/scoop-bucket
scoop install alacritty-enhanced
```
