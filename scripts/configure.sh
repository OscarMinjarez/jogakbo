#!/bin/sh
# Sets up the dock already copied to /opt/jogakbo: group, permissions and service.
# Usage (as root): configure.sh [user that will receive the data over SSH]
set -e
u=${1:-$SUDO_USER}
if ! grep -q '^jogakbo:' /etc/group; then
  if command -v groupadd >/dev/null; then groupadd -r jogakbo; else addgroup -S jogakbo; fi
fi
if [ -n "$u" ] && [ "$u" != root ]; then
  id "$u" >/dev/null
  if command -v usermod >/dev/null; then usermod -aG jogakbo "$u"; else addgroup "$u" jogakbo; fi
  echo "$u can send data to the dock"
elif ! grep -q '^jogakbo:.*:.*:.' /etc/group; then echo "Choose who sends data: sudo sh /opt/jogakbo/configure.sh USER"; fi
# where only what is listed can come in, such as postmarketOS: the PCs that look for this dock
f=/etc/nftables.d/50_jogakbo.nft
if [ -d /etc/nftables.d ] && [ ! -e $f ] && command -v nft >/dev/null; then
  printf 'table inet filter {\n\tchain input {\n\t\tudp dport 48651 accept comment "jogakbo: PCs that look for the dock"\n\t}\n}\n' > $f
  if nft list chain inet filter input >/dev/null 2>&1; then nft -f $f || true; fi
fi
# console already rotated by the Huawei service: keep that rotation
if ls /etc/systemd/system/multi-user.target.wants/ 2>/dev/null | grep -qxE '(rotate-console|girar-consola)\.service'; then sed -i 's/^rotation = auto$/rotation = 1/' /etc/jogakbo.conf; fi
[ -d /run/systemd/system ] && sd=1 || sd=
if [ -n "$sd" ] && systemctl -q is-active display-manager 2>/dev/null; then
  systemctl daemon-reload
  echo "A desktop is running: the dock is installed but off, so it does not cover it."
  echo "To use the dock instead: systemctl disable --now display-manager && systemctl enable --now jogakbo"
elif [ ! -e /dev/fb0 ] && ! grep -q '^screen *= */' /etc/jogakbo.conf; then
  if [ -n "$sd" ]; then systemctl daemon-reload; fi
  echo "There is no /dev/fb0: the dock is installed but off (this device has no framebuffer)."
elif [ -n "$sd" ]; then
  systemctl daemon-reload; systemctl enable jogakbo 2>/dev/null; systemctl restart jogakbo; sleep 1
  echo "jogakbo: $(systemctl is-active jogakbo || true)"
elif command -v rc-service >/dev/null; then
  rc-update -q add jogakbo default; rc-service jogakbo restart
else echo "No systemd or OpenRC. Start it by hand, as root: mkdir -p /run/jogakbo; /opt/jogakbo/jogakbo service"; fi
