#!/bin/bash
# From the PC: installs or updates the dock on the device of tablet.txt (logs in over SSH as root)
set -e
cd "$(dirname "$0")"; read -r t < tablet.txt || true; t=${t%$'\r'}; u=${t%@*}; h=root@${t#*@}
case $u in *[!a-zA-Z0-9._-]*|'') echo "tablet.txt must contain user@ip" >&2; exit 1;; esac
[ -d ../bin ] || { echo "Nothing built yet: sh build.sh (on Linux or WSL)" >&2; exit 1; }
tar cf - jogakbo.conf jogakbo.service jogakbo.openrc configure.sh install-local.sh -C .. bin |
  ssh "$h" "set -e; d=\$(mktemp -d); trap 'rm -rf \$d' EXIT; tar xof - -C \$d; sh \$d/install-local.sh $u"
