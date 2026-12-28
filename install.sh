#!/bin/sh
# Installs or updates Jogakbo on Linux and macOS.
#
#   In your terminal:
#     curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sh
#   On the whole screen of a Linux device:
#     curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sudo sh -s -- --screen USER
#
# USER is the one the PC will log in as to send data.
# JOGAKBO_DIR: folder for the program. JOGAKBO_URL: another repository.
set -eu

url=${JOGAKBO_URL:-https://github.com/OscarMinjarez/jogakbo}

fail() {
  echo "jogakbo: $*" >&2
  exit 1
}

# download URL FILE
download() {
  if command -v curl >/dev/null; then
    curl -fsSL --proto-redir =https -o "$2" "$1" || fail "cannot download $1"
  elif command -v wget >/dev/null; then
    wget -q -O "$2" "$1" || fail "cannot download $1"
  else
    fail "curl or wget is needed"
  fi
}

# Downloads a file of the release and compares it with its published sum.
get() {
  download "$url/releases/download/v$version/$1" "$folder/$1"
  expected=$(awk -v name="$1" '$2 == name { print $1 }' "$folder/SHA256SUMS")
  if command -v sha256sum >/dev/null; then
    actual=$(sha256sum "$folder/$1")
  else
    actual=$(shasum -a 256 "$folder/$1")
  fi
  [ -n "$expected" ] && [ "${actual%% *}" = "$expected" ] || fail "$1 arrived damaged"
}

# The list of GitHub knows the latest version at once; the link can take some minutes, but it has no
# limit of questions.
find_version() {
  version=
  case $url in
    https://github.com/*)
      list=https://api.github.com/repos/${url#https://github.com/}/releases/latest
      if (download "$list" "$folder/list") 2>/dev/null; then
        version=$(sed -n 's/.*"tag_name": *"v\([0-9.]*\)".*/\1/p' "$folder/list" | head -n 1)
      fi
      ;;
  esac
  if [ -z "$version" ]; then
    download "$url/releases/latest/download/version.txt" "$folder/version.txt"
    version=$(cat "$folder/version.txt")
  fi
  case $version in
    '' | *[!0-9.]*) fail "unknown version" ;;
  esac
  download "$url/releases/download/v$version/SHA256SUMS" "$folder/SHA256SUMS"
}

find_platform() {
  case $(uname -s) in
    Linux) system=linux ;;
    Darwin) system=macos ;;
    *) fail "there is no version for $(uname -s)" ;;
  esac
  case $(uname -m) in
    aarch64 | arm64) processor=aarch64 ;;
    armv7* | armv8l) processor=armv7 ;;
    x86_64 | amd64) processor=x86_64 ;;
    *) fail "there is no version for $(uname -m)" ;;
  esac
}

install_for_terminal() {
  target=${JOGAKBO_DIR:-$HOME/.local/bin}
  file=jogakbo-$system-$processor
  get "$file"
  mkdir -p "$target"
  # it is replaced at once, so it works while the program is running
  cp "$folder/$file" "$target/jogakbo.new"
  chmod 755 "$target/jogakbo.new"
  mv -f "$target/jogakbo.new" "$target/jogakbo"
  echo "Jogakbo $version is in $target/jogakbo"
  case ":$PATH:" in
    *":$target:"*) ;;
    *) echo "To open it by its name, add this folder to your PATH: $target" ;;
  esac
}

# If it came from a .deb, it is updated with another one.
install_for_screen() {
  [ "$system" = linux ] || fail "the whole screen is only for Linux"
  [ "$(id -u)" = 0 ] || fail "root is needed: use sudo"
  if command -v dpkg-query >/dev/null && dpkg-query -W jogakbo >/dev/null 2>&1; then
    package=jogakbo_${version}_$(dpkg --print-architecture).deb
    get "$package"
    dpkg --force-confold -i "$folder/$package"
  else
    get "jogakbo-$version.tar.gz"
    tar xzf "$folder/jogakbo-$version.tar.gz" -C "$folder"
    sh "$folder/jogakbo-$version/install-local.sh" "$user"
  fi
}

main() {
  screen=
  user=
  if [ "${1:-}" = --screen ]; then
    screen=1
    user=${2:-}
  elif [ "${JOGAKBO_DIR:-}" = /opt/jogakbo ]; then
    screen=1
  fi
  folder=$(mktemp -d)
  trap 'rm -rf "$folder"' EXIT
  find_platform
  find_version
  if [ -n "$screen" ]; then
    install_for_screen
  else
    install_for_terminal
  fi
}

main "$@"
