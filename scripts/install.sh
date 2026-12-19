#!/bin/sh
# Installs Bifurc on macOS or Linux from the latest release on GitHub.
#
#   curl -fsSL https://github.com/Bifurc/bifurc/releases/latest/download/install.sh | sh
#
# Settings (environment variables):
#   BIFURC_VERSION=0.6.0      install this version instead of the latest
#   BIFURC_METHOD=tarball     Linux: install for this user only, without sudo, instead of the .deb
#   BIFURC_ELEVATE=pkexec     Linux: ask for root through the desktop's password dialog instead of sudo
#                             (how Bifurc updates itself, with no terminal to type a password in)
#
# macOS: Bifurc.app goes to /Applications (or ~/Applications) and the `bifurc` command is linked onto PATH.
# Debian and Ubuntu: the .deb, through apt. Other Linux: the app goes to ~/.local/lib/bifurc, the `bifurc`
# command to ~/.local/bin, and a menu entry to ~/.local/share/applications.
set -eu

REPO="Bifurc/bifurc"

say() { printf '%s\n' "$*"; }
fail() {
  printf 'bifurc install: %s\n' "$*" >&2
  exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

fetch() { # fetch <url> <file>
  if has curl; then
    curl -fL --progress-bar -o "$2" "$1"
  elif has wget; then
    wget -q --show-progress -O "$2" "$1"
  else
    fail "curl or wget is needed"
  fi
}

fetch_text() { # fetch_text <url>
  if has curl; then
    curl -fsSL "$1"
  else
    wget -qO- "$1"
  fi
}

latest_tag() {
  # The /releases/latest page redirects to /releases/tag/<tag>; no API call, so no rate limit.
  url=""
  if has curl; then
    url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") || true
  else
    url=$(wget -S --spider "https://github.com/$REPO/releases/latest" 2>&1 | sed -n 's/^ *[Ll]ocation: //p' | tail -n 1) || true
  fi
  tag=${url##*/tag/}
  [ -n "$url" ] && [ "$tag" != "$url" ] || fail "could not find the latest release of $REPO"
  printf '%s' "$tag" | tr -d '\r'
}

sha256() {
  if has sha256sum; then
    sha256sum "$1" | cut -d' ' -f1
  elif has shasum; then
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

verify() { # verify <file> <asset name>
  # GitHub records each release file's SHA-256; a file that does not match it is not installed.
  expected=$(fetch_text "https://api.github.com/repos/$REPO/releases/tags/$TAG" 2>/dev/null |
    awk -v name="\"$2\"" '
      index($0, "\"name\": " name) { found = 1 }
      found && /"digest": "sha256:/ { sub(/.*"sha256:/, ""); sub(/".*/, ""); print; exit }
    ') || true
  actual=$(sha256 "$1")
  if [ -z "$expected" ] || [ -z "$actual" ]; then
    say "  (could not check the checksum; continuing)"
  elif [ "$expected" != "$actual" ]; then
    fail "$2 does not match its published checksum (expected $expected, got $actual)"
  else
    say "  checksum ok"
  fi
}

download() { # download <asset name>; sets FILE
  FILE="$TMP/$1"
  say "Downloading $1"
  fetch "https://github.com/$REPO/releases/download/$TAG/$1" "$FILE" ||
    fail "$1 is not in release $TAG (https://github.com/$REPO/releases/tag/$TAG)"
  verify "$FILE" "$1"
}

as_root() {
  if [ "$(id -u)" -eq 0 ]; then
    "$@"
  elif [ "${BIFURC_ELEVATE:-}" = pkexec ] && has pkexec; then
    pkexec "$@"
  elif has sudo; then
    sudo "$@"
  else
    fail "this needs root and sudo is not installed; rerun as root, or with BIFURC_METHOD=tarball"
  fi
}

link_command() { # link_command <target>: puts `bifurc` on PATH
  for dir in /usr/local/bin "$HOME/.local/bin"; do
    if [ "$dir" = "$HOME/.local/bin" ]; then mkdir -p "$dir"; fi
    if [ -d "$dir" ] && [ -w "$dir" ]; then
      ln -sf "$1" "$dir/bifurc"
      say "Linked the bifurc command: $dir/bifurc"
      case ":$PATH:" in
        *":$dir:"*) ;;
        *) say "  $dir is not on your PATH; add it to use the bifurc command from a terminal." ;;
      esac
      return
    fi
  done
}

install_macos() {
  case "$(uname -m)" in
    arm64 | aarch64) arch=arm64 ;;
    x86_64)
      # Under Rosetta an Apple silicon Mac reports x86_64 too.
      if [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then arch=arm64; else fail "Bifurc needs a Mac with Apple silicon; Intel Macs are not supported"; fi
      ;;
    *) fail "unsupported Mac architecture: $(uname -m)" ;;
  esac
  download "Bifurc-$VERSION-mac-$arch.dmg"
  mount="$TMP/mount"
  mkdir -p "$mount"
  hdiutil attach -nobrowse -readonly -quiet -mountpoint "$mount" "$FILE" || fail "could not open the disk image"
  dest=/Applications
  [ -w "$dest" ] || {
    dest="$HOME/Applications"
    mkdir -p "$dest"
  }
  rm -rf "$dest/Bifurc.app"
  ditto "$mount/Bifurc.app" "$dest/Bifurc.app" || {
    hdiutil detach -quiet "$mount" || true
    fail "could not copy Bifurc.app to $dest"
  }
  hdiutil detach -quiet "$mount" || true
  say "Installed $dest/Bifurc.app"
  link_command "$dest/Bifurc.app/Contents/MacOS/bin/bifurc"
}

install_linux_deb() {
  download "bifurc_${VERSION}_$1.deb"
  chmod 644 "$FILE"
  say "Installing with apt (this asks for your password)"
  as_root env DEBIAN_FRONTEND=noninteractive apt-get install -y "$FILE"
  say "Installed Bifurc $VERSION. Open it from your app menu, or run: bifurc-ui"
}

install_linux_tarball() {
  download "Bifurc-$VERSION-linux-$1.tar.gz"
  lib="$HOME/.local/lib/bifurc"
  rm -rf "$lib"
  mkdir -p "$lib"
  tar -xzf "$FILE" -C "$lib" --strip-components=1
  apps="$HOME/.local/share/applications"
  icons="$HOME/.local/share/icons/hicolor/512x512/apps"
  mkdir -p "$apps" "$icons"
  sed "s|^Exec=.*|Exec=$lib/bifurc-ui|" "$lib/bifurc.desktop" >"$apps/bifurc.desktop"
  rm -f "$lib/bifurc.desktop"
  cp "$lib/resources/icon.png" "$icons/bifurc.png" 2>/dev/null || true
  has update-desktop-database && update-desktop-database -q "$apps" 2>/dev/null || true
  say "Installed $lib"
  link_command "$lib/bin/bifurc"
  say "Open Bifurc from your app menu, or run: $lib/bifurc-ui"
  say "  To let the proxy use port 80: sudo setcap cap_net_bind_service=+ep $lib/bifurc-engine"
}

install_linux() {
  case "$(uname -m)" in
    x86_64 | amd64) arch=x86_64 deb=amd64 ;;
    aarch64 | arm64) arch=aarch64 deb=arm64 ;;
    *) fail "unsupported architecture: $(uname -m)" ;;
  esac
  method=${BIFURC_METHOD:-}
  if [ -z "$method" ]; then
    if has apt-get && has dpkg; then method=deb; else method=tarball; fi
  fi
  case "$method" in
    deb) install_linux_deb "$deb" ;;
    tarball) install_linux_tarball "$arch" ;;
    *) fail "BIFURC_METHOD must be deb or tarball, not \"$method\"" ;;
  esac
}

main() {
  os=$(uname -s)
  case "$os" in
    Darwin | Linux) ;;
    MINGW* | MSYS* | CYGWIN*) fail "on Windows, run: winget install Bifurc" ;;
    *) fail "unsupported operating system: $os" ;;
  esac
  if [ -n "${BIFURC_VERSION:-}" ]; then
    TAG="v${BIFURC_VERSION#v}"
  else
    TAG=$(latest_tag)
  fi
  VERSION=${TAG#v}
  say "Installing Bifurc $VERSION"
  TMP=$(mktemp -d)
  trap 'rm -rf "$TMP"' EXIT
  trap 'exit 130' INT TERM
  if [ "$os" = Darwin ]; then install_macos; else install_linux; fi
  say "Done."
}

main "$@"
