#!/bin/sh
# Creates in dist/ a .tar.gz for any distribution and a .deb per processor (run build.sh first)
set -e
cd "$(dirname "$0")"; v=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
umask 022; rm -rf dist; mkdir dist; t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
mkdir "$t/jogakbo-$v" "$t/jogakbo-$v/bin"; cp scripts/jogakbo.conf scripts/jogakbo.service scripts/jogakbo.openrc scripts/configure.sh scripts/install-local.sh "$t/jogakbo-$v/"
cp fonts/OFL.txt "$t/jogakbo-$v/FONTS-OFL.txt"; cp bin/jogakbo-aarch64 bin/jogakbo-armv7 bin/jogakbo-x86_64 "$t/jogakbo-$v/bin/"
chmod 755 "$t/jogakbo-$v/bin/"* "$t/jogakbo-$v/"*.sh; chmod 644 "$t/jogakbo-$v/"jogakbo.* "$t/jogakbo-$v/"*.txt
tar czf "dist/jogakbo-$v.tar.gz" --owner=0 --group=0 -C "$t" "jogakbo-$v"; echo "dist/jogakbo-$v.tar.gz"
command -v dpkg-deb >/dev/null || { echo "No dpkg-deb: skipping the .deb files"; exit 0; }
export v
for pair in aarch64:arm64 armv7:armhf x86_64:amd64; do
  export ARCH=${pair%:*} a=${pair#*:} r="$t/${pair#*:}"; mkdir -p "$r/DEBIAN" "$r/usr/share/doc/jogakbo"
  cp fonts/OFL.txt "$r/usr/share/doc/jogakbo/FONTS-OFL.txt"
  cat > "$r/DEBIAN/control" <<F
Package: jogakbo
Version: $v
Architecture: $a
Maintainer: OscarMinjarez <OscarMinjarez@users.noreply.github.com>
Section: utils
Priority: optional
Description: Tile dock for the screen of any Linux device
 Draws music, Claude Code activity, weather and more on the framebuffer,
 without a desktop. The data arrives over SSH from the PC.
F
  echo /etc/jogakbo.conf > "$r/DEBIAN/conffiles"
  printf '#!/bin/sh\nset -e\n[ "$1" != configure ] || sh /opt/jogakbo/configure.sh\n' > "$r/DEBIAN/postinst"
  printf '#!/bin/sh\nset -e\nif [ "$1" = remove ] && [ -d /run/systemd/system ]; then systemctl disable --now jogakbo || true; fi\n' > "$r/DEBIAN/prerm"
  chmod 755 "$r/DEBIAN/postinst" "$r/DEBIAN/prerm"
  fakeroot sh -e -c 'DESTDIR=$r UNIT_DIR=/usr/lib/systemd/system sh scripts/install-local.sh; dpkg-deb -Zxz --build "$r" "dist/jogakbo_${v}_$a.deb" >/dev/null'
  echo "dist/jogakbo_${v}_$a.deb"
done
