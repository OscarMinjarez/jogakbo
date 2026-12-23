#!/bin/sh
# Installs the dock on this very device (any Linux). As root:
#   sh install-local.sh [user that will send data]      sh install-local.sh --remove
set -e
[ "$(id -u)" = 0 ] || { echo "Run this as root (sudo)." >&2; exit 1; }
cd "$(dirname "$0")"
if [ "$1" = --remove ]; then
  if [ -d /run/systemd/system ]; then systemctl disable --now dock 2>/dev/null || true
  elif command -v rc-service >/dev/null; then rc-service dock stop || true; rc-update -q del dock default || true; fi
  rm -f /etc/systemd/system/dock.service /etc/init.d/dock
  [ ! -L /usr/bin/dock ] || rm -f /usr/bin/dock
  rm -rf /opt/dock; echo "Dock removed. /etc/dock.conf is kept."; exit 0
fi
D=${DESTDIR:-}; p=${ARCH:-$(uname -m)}
case $p in aarch64|arm64) p=aarch64;; armv7*|armv8l) p=armv7;; x86_64|amd64) p=x86_64;; esac
b=; for i in "bin/dock-$p" "../bin/dock-$p"; do [ ! -f "$i" ] || { b=$i; break; }; done
[ -n "$b" ] || { echo "There is no executable for $p. Create it with build.sh" >&2; exit 1; }
o=$D/opt/dock; mkdir -p "$o" "$D/etc" "$D/usr/bin"
cp "$b" "$o/dock.new"; chmod 755 "$o/dock.new"; mv "$o/dock.new" "$o/dock"      # works while it is running
ln -sfn dock "$o/dock-in"; ln -sfn dock "$o/feed-in"
cp configure.sh "$o/"; chmod 755 "$o" "$o/configure.sh"; chown -Rh 0:0 "$o"
rm -rf "$o/dock.py" "$o/letras" "$o/__pycache__" "$o/musica-in" "$o/configurar.sh"      # from older versions
[ -e "$D/etc/dock.conf" ] || { cp dock.conf "$D/etc/dock.conf"; chmod 644 "$D/etc/dock.conf"; }
[ -e "$D/usr/bin/dock" ] && [ ! -L "$D/usr/bin/dock" ] || ln -sfn /opt/dock/dock "$D/usr/bin/dock"
if [ -n "$D" ] || [ -d /run/systemd/system ]; then
  u=${UNIT_DIR:-/etc/systemd/system}; mkdir -p "$D$u"; cp dock.service "$D$u/"; chmod 644 "$D$u/dock.service"
elif command -v rc-service >/dev/null; then cp dock.openrc /etc/init.d/dock; chmod 755 /etc/init.d/dock; fi
[ -n "$D" ] || exec sh /opt/dock/configure.sh "$1"
