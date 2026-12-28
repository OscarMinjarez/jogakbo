#!/bin/sh
# Installs the dock on this very device (any Linux). As root:
#   sh install-local.sh [user that will send data]      sh install-local.sh --remove
set -e
[ "$(id -u)" = 0 ] || { echo "Run this as root (sudo)." >&2; exit 1; }
cd "$(dirname "$0")"
if [ "$1" = --remove ]; then
  if [ -d /run/systemd/system ]; then systemctl disable --now jogakbo 2>/dev/null || true
  elif command -v rc-service >/dev/null; then rc-service jogakbo stop || true; rc-update -q del jogakbo default || true; fi
  rm -f /etc/systemd/system/jogakbo.service /etc/init.d/jogakbo
  [ ! -L /usr/bin/jogakbo ] || rm -f /usr/bin/jogakbo
  rm -rf /opt/jogakbo /etc/nftables.d/50_jogakbo.nft; echo "Dock removed. /etc/jogakbo.conf is kept."; exit 0
fi
D=${DESTDIR:-}; p=${ARCH:-$(uname -m)}
case $p in aarch64|arm64) p=aarch64;; armv7*|armv8l) p=armv7;; x86_64|amd64) p=x86_64;; esac
b=; for i in "bin/jogakbo-$p" "../bin/jogakbo-$p"; do [ ! -f "$i" ] || { b=$i; break; }; done
[ -n "$b" ] || { echo "There is no executable for $p. Create it with build.sh" >&2; exit 1; }
o=$D/opt/jogakbo; mkdir -p "$o" "$D/etc" "$D/usr/bin"
cp "$b" "$o/jogakbo.new"; chmod 755 "$o/jogakbo.new"; mv "$o/jogakbo.new" "$o/jogakbo"      # works while it is running
ln -sfn jogakbo "$o/claude-in"; ln -sfn jogakbo "$o/feed-in"
cp configure.sh install-local.sh "$o/"; chmod 755 "$o" "$o/"*.sh; chown -Rh 0:0 "$o"
[ -e "$D/etc/jogakbo.conf" ] || { cp jogakbo.conf "$D/etc/jogakbo.conf"; chmod 644 "$D/etc/jogakbo.conf"; }
[ -e "$D/usr/bin/jogakbo" ] && [ ! -L "$D/usr/bin/jogakbo" ] || ln -sfn /opt/jogakbo/jogakbo "$D/usr/bin/jogakbo"
if [ -n "$D" ] || [ -d /run/systemd/system ]; then
  u=${UNIT_DIR:-/etc/systemd/system}; mkdir -p "$D$u"; cp jogakbo.service "$D$u/"; chmod 644 "$D$u/jogakbo.service"
elif command -v rc-service >/dev/null; then cp jogakbo.openrc /etc/init.d/jogakbo; chmod 755 /etc/init.d/jogakbo; fi
[ -n "$D" ] || exec sh /opt/jogakbo/configure.sh "$1"
