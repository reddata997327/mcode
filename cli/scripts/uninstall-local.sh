#!/usr/bin/env bash
# Remove a local mcode installation, so `scripts/install-local.sh` can put a fresh one down.
#
#   bash scripts/uninstall-local.sh              # stop, back up the state, remove everything
#   bash scripts/uninstall-local.sh --keep-data  # keep the sessions database and the config
#
# What it removes, and only that:
#   - the `roma-web` user unit, the nginx front door, the server, the `pkr_stack_*` tools
#   - ~/.mcode            (bin/, nginx/, skill/, loot/)     686 MB
#   - ~/.local/share/mcode (server db, xampp data, web)      53 MB
#   - ~/.config/mcode      (mcode.json)
#   - ~/.cache/mcode, if it exists
#   - the binaries `install-local.sh` copies, and every PATH symlink that points into ~/.mcode
#
# It does not touch the source tree, and it does not remove the vendored workspaces' tools
# (clonecraft, craft-anything-cli, ghidrust, rea): those have their own targets and their own builds.
set -euo pipefail

keep_data=0
if [ "${1:-}" = "--keep-data" ]; then keep_data=1; fi

say() { printf '  %s\n' "$*"; }

echo "stopping"
systemctl --user disable --now roma-web.service 2>/dev/null || true
rm -f "$HOME/.config/systemd/user/roma-web.service"
rm -f "$HOME/.config/systemd/user/default.target.wants/roma-web.service"
systemctl --user daemon-reload 2>/dev/null || true

pkill -f "$HOME/.mcode/bin/roma-web" 2>/dev/null || true
pkill -f "$HOME/.mcode/nginx" 2>/dev/null || true
pkill -f "$HOME/.mcode/bin/mcode-server" 2>/dev/null || true
pkill -f "$HOME/.mcode/bin/pkr_stack_" 2>/dev/null || true
pkill -f "$HOME/.mcode/bin/xampp-" 2>/dev/null || true
pkill -f "mcode/mcode/servers/mcp-server/sec-mcp/server.py" 2>/dev/null || true
sleep 1
pkill -9 -f "$HOME/.mcode/bin/" 2>/dev/null || true
say "stopped"

echo "backing up the state"
stamp=$(date +%Y%m%d-%H%M%S)
backup="$HOME/mcode-state-$stamp.tar.gz"
paths=()
for p in .mcode/loot .mcode/skill .config/mcode .local/share/mcode; do
  if [ -e "$HOME/$p" ]; then paths+=("$p"); fi
done
if [ "${#paths[@]}" -gt 0 ] && tar czf "$backup" -C "$HOME" "${paths[@]}" 2>/dev/null; then
  say "$backup ($(du -h "$backup" | cut -f1))"
else
  rm -f "$backup"
  say "nothing to back up"
fi

echo "removing"
rm -rf "$HOME/.mcode"
rm -rf "$HOME/.cache/mcode"
if [ "$keep_data" = 0 ]; then
  rm -rf "$HOME/.local/share/mcode" "$HOME/.config/mcode"
else
  say "kept ~/.local/share/mcode and ~/.config/mcode"
fi

for bin in mcode mcode mcode-server remix skill roma llm ffrust xampp-agent xamppctl createstack-rs; do
  rm -f "$HOME/.local/bin/$bin"
done
find "$HOME/.local/bin" -maxdepth 1 -type l -lname '*/.mcode/*' -delete 2>/dev/null || true
say "removed"

hash -r 2>/dev/null || true
echo "done. install again with: bash $(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/install-local.sh"
