#!/usr/bin/env bash
# Install the freshly built workspace binaries into ~/.local/bin (first on PATH) and the XAMPP build
# data into ~/.local/share/mcode/xampp, where the `xampp_*` tools and the installed binaries find
# it from any directory.
#
#   cargo build --release -p xampp -p ffrust -p mcode-server -p mcode-cli -p mcode-remix
#   bash scripts/install-local.sh
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
src=${MCODE_TARGET_DIR:-$repo/target}/release
dst="$HOME/.local/bin"
bindir="$HOME/.mcode/bin"
mkdir -p "$dst" "$bindir"

for bin in mcode mcode-server remix; do
  [ -x "$src/$bin" ] || { echo "missing $src/$bin — run cargo build --release -p mcode-cli -p mcode-server -p mcode-remix" >&2; exit 1; }
  install -m 755 "$src/$bin" "$dst/$bin"
done

# `mcode` is the friendlier name for the same binary; the README calls it mcode.
ln -sfn "$dst/mcode" "$dst/mcode"

# xampp: the three binaries live in the mcode bin dir, and the build data (metadata/, apps/,
# tools/) is copied to the state directory so `xampp_*` and the binaries work from any cwd.
for bin in xampp-agent xamppctl createstack-rs; do
  [ -x "$src/$bin" ] || { echo "missing $src/$bin — run cargo build --release -p xampp" >&2; exit 1; }
  install -m 755 "$src/$bin" "$bindir/$bin"
  ln -sfn "$bindir/$bin" "$dst/$bin"
done
data="$HOME/.local/share/mcode/xampp"
mkdir -p "$data"
rm -rf "$data/metadata" "$data/apps" "$data/tools"
cp -r "$repo/mcode/crates/xampp/metadata" "$repo/mcode/crates/xampp/apps" \
  "$repo/mcode/crates/xampp/tools" "$data/"

# The skill runner and the agent: `skill run <name> <op>` executes any skill's Rust half, and
# `roma` is the brain that wakes with the server (`roma status`, `roma sync`, `roma plan`).
for bin in skill roma mcode-root; do
  if [ -x "$src/$bin" ]; then
    install -m 755 "$src/$bin" "$dst/$bin"
  else
    echo "skip $bin: $src/$bin not built (cargo build --release -p $bin)" >&2
  fi
done

# Seed the installed extension manifest from the repository's, so a tool the agent adds at runtime
# survives a rebuild and the shipped examples are visible from the first boot.
ext="$HOME/.local/share/mcode/ex-tools"
mkdir -p "$ext"
if [ ! -f "$ext/tool.json" ]; then
  cp "$repo/mcode/ex-tools/tool.json" "$ext/tool.json" 2>/dev/null || true
fi

# ffrust lives in the mcode bin dir; expose it on PATH too.
if [ -x "$src/ffrust" ]; then
  install -m 755 "$src/ffrust" "$bindir/ffrust"
  ln -sfn "$bindir/ffrust" "$dst/ffrust"
fi

# The four vendored workspaces build into their own target dirs (they are not members of the root
# workspace). Install them only when built; the `clonecraft`, `craft_anything`, `rea` and
# `roma-ghidrust*` tools find them on PATH, so a missing one is reported by the tool with its build
# command.
for pair in \
  "mcode/crates/clonecraft/target/release/clonecraft" \
  "mcode/crates/craft-anything/target/release/craft-anything-cli" \
  "mcode/crates/ghidrust/target/release/ghidrust" \
  "mcode/crates/rea-rust/target/release/rea"; do
  src_bin="$repo/$pair"
  if [ -x "$src_bin" ]; then
    install -m 755 "$src_bin" "$dst/$(basename "$pair")"
  else
    echo "skip $(basename "$pair"): $src_bin not built" >&2
  fi
done

# The setuid helper lives outside the home directory (grant-root-access.sh); a rebuilt copy in
# ~/.local/bin is only a staging point. Refresh the packaged one when root access was granted and
# sudo is passwordless.
root_marker="$HOME/.local/share/mcode/root-access.caps"
if [ -f "$root_marker" ] && [ -x "$src/mcode-root" ]; then
  packaged=$(head -1 "$root_marker")
  if sudo -n install -o root -g root -m 4755 "$src/mcode-root" "$packaged" 2>/dev/null; then
    echo "root: refreshed $packaged"
  else
    echo "root: helper not refreshed - re-run: sudo bash scripts/grant-root-access.sh" >&2
  fi
fi

# File capabilities (the `kernel` tool) live in the binary's xattr; `install` replaces the file, so
# re-apply them when the operator has run scripts/grant-kernel-access.sh before. Non-interactive:
# if sudo needs a password this warns instead of hanging an unattended install.
caps_file="$HOME/.local/share/mcode/kernel-access.caps"
kernel_caps='cap_sys_admin,cap_sys_module,cap_syslog,cap_sys_rawio,cap_bpf,cap_perfmon,cap_net_admin,cap_net_raw,cap_dac_read_search,cap_checkpoint_restore+ep'
if [ -f "$caps_file" ]; then
  kernel_caps=$(head -1 "$caps_file")
  if command -v setcap >/dev/null; then
    if sudo -n setcap "$kernel_caps" "$dst/mcode-server" 2>/dev/null; then
      echo "kernel: re-applied file capabilities to $dst/mcode-server"
    else
      echo "kernel: capabilities were dropped by install — re-run: sudo bash scripts/grant-kernel-access.sh" >&2
    fi
  fi
fi

ls -l "$dst"/mcode "$dst"/mcode "$dst"/mcode-server "$dst"/remix "$dst"/ffrust "$dst"/skill "$dst"/roma \
  "$dst"/xampp-agent "$dst"/xamppctl "$dst"/createstack-rs "$dst"/clonecraft "$dst"/craft-anything-cli \
  "$dst"/ghidrust "$dst"/rea 2>/dev/null
