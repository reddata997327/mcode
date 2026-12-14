#!/usr/bin/env bash
# Grant mcode-server kernel-level access.
#
# The `kernel` tool runs every syscall inside the server process, because file capabilities are
# dropped across `exec` — a `bash` tool that shells out to `insmod` would run unprivileged. This
# script attaches the capability set to the installed binary so the next service start has it.
#
# Run once, then restart the service:
#
#   sudo bash scripts/grant-kernel-access.sh
#   mcode service restart
#
# What each capability buys:
#   cap_sys_admin      mount debugfs/tracefs, write most /proc/sys entries, namespaces
#   cap_sys_module     init_module / delete_module
#   cap_syslog         klogctl READ_ALL even when kernel.dmesg_restrict=1
#   cap_sys_rawio      /dev/mem and /dev/cpu/*/msr
#   cap_bpf            load BPF programs
#   cap_perfmon        perf_event_open tracing
#   cap_net_admin      interfaces, routing, nftables
#   cap_net_raw        raw sockets (tcpdump-class capture without setuid)
#   cap_dac_read_search read any file (e.g. /proc/kcore)
#   cap_checkpoint_restore CRIU-style process checkpointing
#
# File capabilities live in the file's xattr, so `cargo install` / `scripts/install-local.sh`
# overwrite them: run this script again after upgrading, or let install-local.sh re-apply them.
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
bin=${MCODE_SERVER_BIN:-$HOME/.local/bin/mcode-server}
if [ ! -x "$bin" ]; then
  bin="$repo/target/release/mcode-server"
fi
[ -x "$bin" ] || {
  echo "no mcode-server at $bin — build it first (cargo build --release -p mcode-server)" >&2
  exit 1
}

caps='cap_sys_admin,cap_sys_module,cap_syslog,cap_sys_rawio,cap_bpf,cap_perfmon,cap_net_admin,cap_net_raw,cap_dac_read_search,cap_checkpoint_restore+ep'

command -v setcap >/dev/null || {
  echo "setcap is missing; install libcap2-bin (Debian/Ubuntu) or libcap (Arch) first" >&2
  exit 1
}

sudo=""
if [ "$(id -u)" -ne 0 ]; then
  sudo="sudo"
fi

$sudo setcap "$caps" "$bin"

mkdir -p "$HOME/.local/share/mcode"
printf '%s\n' "$caps" >"$HOME/.local/share/mcode/kernel-access.caps"

echo "granted on $bin"
getcap "$bin" || true
echo
echo "next: mcode service restart && roma sync"
echo "check: call the kernel tool with action=info (or ask roma: \"call kernel info\")"
