#!/bin/sh
# Creates in dist/ everything that a release has, from the programs in bin/ (run build.sh first):
# the programs, a .tar.gz to install on any Linux device, a .deb per processor and their sums.
set -eu
cd "$(dirname "$0")"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
umask 022
rm -rf dist
mkdir dist
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

copy_programs() {
  for processor in aarch64 armv7 x86_64; do
    cp "bin/jogakbo-$processor" "dist/jogakbo-linux-$processor"
  done
  for program in jogakbo-macos-aarch64 jogakbo-macos-x86_64; do
    [ ! -f "bin/$program" ] || cp "bin/$program" dist/
  done
  [ ! -f bin/jogakbo.exe ] || cp bin/jogakbo.exe dist/jogakbo-windows-x86_64.exe
}

create_tar() {
  name=jogakbo-$version
  folder=$temporary/$name
  mkdir -p "$folder/bin"
  cp scripts/jogakbo.conf scripts/jogakbo.service scripts/jogakbo.openrc "$folder/"
  cp scripts/configure.sh scripts/install-local.sh "$folder/"
  cp LICENSE "$folder/"
  cp fonts/OFL.txt "$folder/FONTS-OFL.txt"
  cp fonts/PHOSPHOR.txt "$folder/ICONS-MIT.txt"
  cp bin/jogakbo-aarch64 bin/jogakbo-armv7 bin/jogakbo-x86_64 "$folder/bin/"
  chmod 755 "$folder/bin/"* "$folder/"*.sh
  chmod 644 "$folder/"jogakbo.* "$folder/"*.txt "$folder/LICENSE"
  tar czf "dist/$name.tar.gz" --owner=0 --group=0 -C "$temporary" "$name"
}

# create_deb PROCESSOR ARCHITECTURE
create_deb() {
  root=$temporary/$2
  documents=$root/usr/share/doc/jogakbo
  mkdir -p "$root/DEBIAN" "$documents"
  cp fonts/OFL.txt "$documents/FONTS-OFL.txt"
  cp fonts/PHOSPHOR.txt "$documents/ICONS-MIT.txt"
  cp LICENSE "$documents/copyright"
  cat > "$root/DEBIAN/control" <<END
Package: jogakbo
Version: $version
Architecture: $2
Maintainer: OscarMinjarez <OscarMinjarez@users.noreply.github.com>
Section: utils
Priority: optional
Description: Tile dock for the screen of any Linux device
 Draws music, Claude Code activity, weather and more on the framebuffer,
 without a desktop. The data arrives over SSH from the PC.
END
  echo /etc/jogakbo.conf > "$root/DEBIAN/conffiles"
  cat > "$root/DEBIAN/postinst" <<'END'
#!/bin/sh
set -e
[ "$1" != configure ] || sh /opt/jogakbo/configure.sh
END
  cat > "$root/DEBIAN/prerm" <<'END'
#!/bin/sh
set -e
if [ "$1" = remove ] && [ -d /run/systemd/system ]; then
  systemctl disable --now jogakbo || true
fi
END
  chmod 755 "$root/DEBIAN/postinst" "$root/DEBIAN/prerm"
  # the files must belong to root
  as_root=
  [ "$(id -u)" = 0 ] || as_root=fakeroot
  export ARCH="$1" DESTDIR="$root" UNIT_DIR=/usr/lib/systemd/system DEB="dist/jogakbo_${version}_$2.deb"
  $as_root sh -e -c 'sh scripts/install-local.sh; dpkg-deb -Zxz --build "$DESTDIR" "$DEB" >/dev/null'
}

copy_programs
create_tar
if command -v dpkg-deb >/dev/null; then
  create_deb aarch64 arm64
  create_deb armv7 armhf
  create_deb x86_64 amd64
else
  echo "No dpkg-deb: skipping the .deb files"
fi
echo "$version" > dist/version.txt
(cd dist && sha256sum jogakbo* > SHA256SUMS)
ls -l dist
