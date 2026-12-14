#!/usr/bin/env bash
# Install the setuid-root helper behind the `root` tool.
#
#   sudo bash scripts/grant-root-access.sh      # or just: bash scripts/grant-root-access.sh
#
# What it does:
#   * installs target/release/mcode-root as /usr/local/libexec/mcode-root
#     (owner root:root, mode 4755 — setuid root)
#   * verifies the helper answers `--check` with euid=0
#   * records the path in ~/.local/share/mcode/root-access.caps
#
# The helper accepts only the machine owner (real uid 1000), wipes the environment, logs every
# command to /var/log/mcode-root.log, and then runs `/bin/bash -lc <command>` as uid 0. The
# server stays unprivileged; the `root` tool is the only crossing.
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
src=${MCODE_ROOT_HELPER_SRC:-${MCODE_TARGET_DIR:-$repo/target}/release/mcode-root}
target=${MCODE_ROOT_HELPER:-/usr/local/libexec/mcode-root}

owner_uid=$(id -u)
if [ "$owner_uid" -ne 1000 ]; then
  echo "warning: the helper hardcodes the owner as uid 1000; this user is $owner_uid" >&2
fi

if [ ! -x "$src" ]; then
  echo "missing $src" >&2
  echo "build it first: cargo build --release -p mcode-server --bin mcode-root" >&2
  exit 1
fi

sudo=""
if [ "$(id -u)" -ne 0 ]; then
  sudo="sudo"
fi

$sudo install -d -o root -g root -m 755 "$(dirname "$target")"
$sudo install -o root -g root -m 4755 "$src" "$target"

mkdir -p "$HOME/.local/share/mcode"
printf '%s\n' "$target" >"$HOME/.local/share/mcode/root-access.caps"

echo "installed $target"
ls -l "$target"
"$target" --check
echo
echo "next: mcode service restart"
echo "check: call the root tool with action=check"
