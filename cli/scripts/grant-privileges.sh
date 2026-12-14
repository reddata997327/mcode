#!/usr/bin/env bash
# One shot: root access (setuid helper) + kernel-level access (file capabilities on the server).
#
#   bash scripts/grant-privileges.sh
#   mcode service restart
#
# Both grants are re-applied on upgrade by scripts/install-local.sh when the marker files exist.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
bash "$here/grant-root-access.sh"
bash "$here/grant-kernel-access.sh"
echo
echo "now: mcode service restart && roma sync"
