//! Kernel-level access: the calls the agent cannot make through `bash`.
//!
//! Capabilities are attached to the *binary*, not inherited across `exec`, so every operation here
//! is a direct syscall or a `/proc`/`/sys` write made by the server process itself. `bash` would
//! drop the privilege set on the way in.
//!
//! The unprivileged operations (`info`, `caps`, `sysctl` get, `modules` list, `dmesg`, `kallsyms`)
//! work on this box today. The mutating ones (`sysctl` set, `module load/unload`, `msr`, `devmem`,
//! `trace`) need root or the file capabilities that `scripts/grant-kernel-access.sh` installs on
//! `mcode-server`:
//!
//! ```text
//! sudo bash scripts/grant-kernel-access.sh
//! mcode service restart
//! ```
//!
//! Failures keep the kernel's own `errno` string (`EPERM`, `EACCES`, `EIO`, `ENOENT`) instead of a
//! paraphrase, because that is what tells the operator which capability is missing.

#![allow(unsafe_code)]

use crate::json::J;
use std::fmt::Write as _;
use std::os::unix::fs::FileExt;

/// The operations this module accepts, for the tool schema.
pub const ACTIONS: &[&str] = &[
    "info", "caps", "sysctl", "modules", "module", "dmesg", "kallsyms", "msr", "devmem", "trace",
];

/// One-line description of the mutating surface, used by the tool schema.
pub const DESCRIPTION: &str = "Kernel-level access: read/write sysctls, list/load/unload modules, read \
     the kernel ring buffer, kallsyms, MSRs, /dev/mem and ftrace. Every call runs in the server \
     process because file capabilities are lost across exec — `bash` cannot do this. `info` and \
     `caps` show which privileges are held; `scripts/grant-kernel-access.sh` grants them \
     (cap_sys_admin, cap_sys_module, cap_syslog, cap_sys_rawio, cap_bpf, cap_perfmon, cap_net_admin, \
     cap_net_raw, cap_dac_read_search).";

/// `input` is the whole tool call; `args` may be an object or a JSON string. Reading from both the
/// nested object and the top level matches how the other aggregate tools accept arguments.
pub fn dispatch(input: &J) -> Result<String, String> {
    let action = field(input, "action").unwrap_or("info").to_string();
    let args = args_object(input);

    match action.as_str() {
        "info" => Ok(info()),
        "caps" => Ok(caps_text()),
        "sysctl" => sysctl(&args),
        "modules" => modules(&args),
        "module" => module(&args),
        "dmesg" => dmesg(&args),
        "kallsyms" => kallsyms(&args),
        "msr" => msr(&args),
        "devmem" => devmem(&args),
        "trace" => trace(&args),
        other => Err(format!(
            "unknown kernel action {other:?}; actions: {}",
            ACTIONS.join(", ")
        )),
    }
}

// ----------------------------------------------------------------------------------------------- input

fn field<'a>(input: &'a J, key: &str) -> Option<&'a str> {
    input.get(key).and_then(J::as_str)
}

fn args_object(input: &J) -> J {
    match input.get("args") {
        Some(J::Str(text)) => crate::json::parse(text).unwrap_or(J::Null),
        Some(other) => other.clone(),
        None => input.clone(),
    }
}

// ---------------------------------------------------------------------------------------------- caps

/// Names of the capability bits set in `mask`, in the order the kernel numbers them.
pub fn cap_names(mask: u64) -> Vec<&'static str> {
    const NAMES: [&str; 41] = [
        "chown",
        "dac_override",
        "dac_read_search",
        "fowner",
        "fsetid",
        "kill",
        "setgid",
        "setuid",
        "setpcap",
        "linux_immutable",
        "net_bind_service",
        "net_broadcast",
        "net_admin",
        "net_raw",
        "ipc_lock",
        "ipc_owner",
        "sys_module",
        "sys_rawio",
        "sys_chroot",
        "sys_ptrace",
        "sys_pacct",
        "sys_admin",
        "sys_boot",
        "sys_nice",
        "sys_resource",
        "sys_time",
        "sys_tty_config",
        "mknod",
        "lease",
        "audit_write",
        "audit_control",
        "setfcap",
        "mac_override",
        "mac_admin",
        "syslog",
        "wake_alarm",
        "block_suspend",
        "audit_read",
        "perfmon",
        "bpf",
        "checkpoint_restore",
    ];
    NAMES
        .iter()
        .enumerate()
        .filter(|(bit, _)| mask & (1u64 << bit) != 0)
        .map(|(_, name)| *name)
        .collect()
}

fn cap_mask() -> u64 {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("CapEff:") {
            return u64::from_str_radix(rest.trim(), 16).unwrap_or(0);
        }
    }
    0
}

/// The capabilities the process actually holds, plus the ones each mutating action needs.
fn caps_text() -> String {
    let mask = cap_mask();
    let names = cap_names(mask);
    let mut out = String::new();
    let _ = writeln!(out, "uid        {}", ids());
    let _ = writeln!(
        out,
        "cap_eff    {}",
        if names.is_empty() {
            "none".to_string()
        } else {
            format!("0x{mask:x} ({})", names.join(","))
        }
    );
    let needs = [
        ("sysctl set", "sys_admin"),
        ("module load/unload", "sys_module"),
        ("dmesg", "syslog"),
        ("msr / devmem", "sys_rawio"),
        ("trace", "sys_admin"),
    ];
    for (action, cap) in needs {
        let held = names.contains(&cap);
        let _ = writeln!(
            out,
            "{action:<20} {}",
            if held {
                "ready"
            } else {
                "needs root or file caps"
            }
        );
    }
    if names.is_empty() {
        let _ = writeln!(
            out,
            "\nrun `sudo bash scripts/grant-kernel-access.sh`, then `mcode service restart`"
        );
    }
    out
}

fn ids() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = |key: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map(str::trim)
            .unwrap_or("?")
    };
    let uid: Vec<&str> = line("Uid:").split_whitespace().collect();
    let gid: Vec<&str> = line("Gid:").split_whitespace().collect();
    format!(
        "real {} euid {} gid {} egid {}",
        uid.first().unwrap_or(&"?"),
        uid.get(1).unwrap_or(&"?"),
        gid.first().unwrap_or(&"?"),
        gid.get(1).unwrap_or(&"?")
    )
}

// --------------------------------------------------------------------------------------------- info

fn info() -> String {
    let mut out = String::new();
    let (release, version, machine, sysname) = match uname() {
        Some((release, version, machine, sysname)) => (release, version, machine, sysname),
        None => ("?".into(), "?".into(), "?".into(), "?".into()),
    };
    let _ = writeln!(out, "kernel     {sysname} {release} ({machine})");
    let _ = writeln!(out, "build      {version}");
    let _ = writeln!(
        out,
        "cmdline    {}",
        std::fs::read_to_string("/proc/cmdline")
            .unwrap_or_default()
            .trim()
    );
    let _ = writeln!(out, "uid        {}", ids());
    let mask = cap_mask();
    let names = cap_names(mask);
    let _ = writeln!(
        out,
        "cap_eff    0x{mask:x} {}",
        if names.is_empty() {
            "(none)".to_string()
        } else {
            format!("({})", names.join(","))
        }
    );
    let _ = writeln!(
        out,
        "lockdown   {}",
        read_trim("/sys/kernel/security/lockdown")
    );
    let _ = writeln!(
        out,
        "kptr       kptr_restrict={} dmesg_restrict={} perf_event_paranoid={}",
        read_trim("/proc/sys/kernel/kptr_restrict"),
        read_trim("/proc/sys/kernel/dmesg_restrict"),
        read_trim("/proc/sys/kernel/perf_event_paranoid"),
    );
    let _ = writeln!(out, "secureboot {}", secure_boot());
    let modules = std::fs::read_to_string("/proc/modules")
        .map(|text| text.lines().count())
        .unwrap_or(0);
    let _ = writeln!(out, "modules    {modules} loaded");
    let _ = writeln!(
        out,
        "tracing    {}",
        tracing_root()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "not mounted (need CAP_SYS_ADMIN to mount debugfs)".into())
    );
    out
}

fn read_trim(path: &str) -> String {
    std::fs::read_to_string(path)
        .map(|text| text.trim().to_string())
        .unwrap_or_else(|_| "?".into())
}

fn secure_boot() -> String {
    let Ok(entries) = std::fs::read_dir("/sys/firmware/efi/efivars") else {
        return "no EFI (BIOS boot)".into();
    };
    let Some(path) = entries.flatten().map(|entry| entry.path()).find(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("SecureBoot-"))
    }) else {
        return "unknown".into();
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return "unknown".into();
    };
    match bytes.get(4) {
        Some(0) => "disabled".into(),
        Some(1) => "enabled".into(),
        _ => "unknown".into(),
    }
}

fn uname() -> Option<(String, String, String, String)> {
    let mut uts = std::mem::MaybeUninit::<libc::utsname>::zeroed();
    // SAFETY: `uname` fills the struct on success; the pointer is valid and aligned.
    if unsafe { libc::uname(uts.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: the call succeeded, so every field is a NUL-terminated array.
    let uts = unsafe { uts.assume_init() };
    let conv = |field: &[libc::c_char]| {
        // SAFETY: kernel-filled, NUL-terminated.
        unsafe { std::ffi::CStr::from_ptr(field.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    };
    Some((
        conv(&uts.release),
        conv(&uts.version),
        conv(&uts.machine),
        conv(&uts.sysname),
    ))
}

// ------------------------------------------------------------------------------------------- sysctl

/// `kernel.kptr_restrict` → `/proc/sys/kernel/kptr_restrict`, rejecting anything outside the tree.
pub fn sysctl_path(key: &str) -> Result<String, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("sysctl needs a key (e.g. kernel.kptr_restrict)".into());
    }
    if key.contains("..")
        || key.starts_with('/')
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
    {
        return Err(format!("invalid sysctl key {key:?}"));
    }
    Ok(format!("/proc/sys/{}", key.replace('.', "/")))
}

fn sysctl(args: &J) -> Result<String, String> {
    let key = field(args, "key").unwrap_or("");
    if key.is_empty() {
        let prefix = field(args, "prefix").unwrap_or("kernel");
        let dir = format!("/proc/sys/{}", prefix.replace('.', "/"));
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .map_err(|e| format!("cannot list {dir}: {e}"))?
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let mut out = String::new();
        for name in names {
            let value = std::fs::read_to_string(format!("{dir}/{name}"))
                .map(|text| text.trim().replace('\n', " | "))
                .unwrap_or_default();
            let _ = writeln!(out, "{prefix}.{name} = {value}");
        }
        return Ok(out);
    }
    let path = sysctl_path(key)?;
    match field(args, "value") {
        None => std::fs::read_to_string(&path)
            .map(|text| format!("{key} = {}", text.trim()))
            .map_err(|e| format!("cannot read {path}: {e}")),
        Some(value) => {
            let before = std::fs::read_to_string(&path)
                .map(|text| text.trim().to_string())
                .unwrap_or_default();
            std::fs::write(&path, value).map_err(|e| {
                format!(
                    "cannot write {path}: {e} (needs root or cap_sys_admin; see scripts/grant-kernel-access.sh)"
                )
            })?;
            let after = std::fs::read_to_string(&path)
                .map(|text| text.trim().to_string())
                .unwrap_or_default();
            Ok(format!("{key}: {before} -> {after}"))
        }
    }
}

// ------------------------------------------------------------------------------------------ modules

fn modules(args: &J) -> Result<String, String> {
    let filter = field(args, "filter").unwrap_or("").to_ascii_lowercase();
    let limit: usize = field(args, "limit")
        .and_then(|value| value.parse().ok())
        .unwrap_or(400);
    let text = std::fs::read_to_string("/proc/modules")
        .map_err(|e| format!("cannot read /proc/modules: {e}"))?;
    let mut out = String::new();
    let mut shown = 0;
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let (Some(name), Some(size), Some(refs), Some(deps), Some(state)) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            continue;
        };
        if !filter.is_empty() && !name.to_ascii_lowercase().contains(&filter) {
            continue;
        }
        if shown >= limit {
            break;
        }
        let _ = writeln!(
            out,
            "{name:<28} {size:>9}  refs={refs:<3} {state:<12} {deps}"
        );
        shown += 1;
    }
    if out.is_empty() {
        return Ok("no matching modules".into());
    }
    Ok(out)
}

fn module(args: &J) -> Result<String, String> {
    let op = field(args, "op").unwrap_or("list");
    match op {
        "list" => modules(args),
        "load" => {
            let path = field(args, "path").ok_or("module load needs `path` to the .ko file")?;
            let bytes = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
            let name = std::ffi::CString::new("").unwrap();
            // SAFETY: `bytes` lives for the whole call; the kernel copies it before returning.
            // `init_module` is not in libc's stable surface; go through the syscall directly.
            // SAFETY: `bytes` and `name` outlive the call and the kernel copies the image before
            // returning.
            let rc = unsafe {
                libc::syscall(
                    libc::SYS_init_module,
                    bytes.as_ptr() as *const libc::c_void,
                    bytes.len(),
                    name.as_ptr(),
                )
            };
            if rc == 0 {
                Ok(format!("loaded {path} ({} bytes)", bytes.len()))
            } else {
                Err(format!(
                    "init_module({path}) failed: {} (needs cap_sys_module)",
                    std::io::Error::last_os_error()
                ))
            }
        }
        "unload" => {
            let name = field(args, "name").ok_or("module unload needs `name`")?;
            let cname =
                std::ffi::CString::new(name).map_err(|_| "module name has a NUL".to_string())?;
            // SAFETY: `cname` is a valid NUL-terminated string that outlives the syscall.
            let rc = unsafe { libc::syscall(libc::SYS_delete_module, cname.as_ptr(), 0) };
            if rc == 0 {
                Ok(format!("unloaded {name}"))
            } else {
                Err(format!(
                    "delete_module({name}) failed: {} (needs cap_sys_module, and the module must be unused)",
                    std::io::Error::last_os_error()
                ))
            }
        }
        other => Err(format!(
            "module op {other:?}: use list, load <path>, unload <name>"
        )),
    }
}

// ------------------------------------------------------------------------------------------- dmesg

/// `SYSLOG_ACTION_READ_ALL`; reads the whole ring buffer in one call.
const SYSLOG_READ_ALL: libc::c_int = 3;

fn dmesg(args: &J) -> Result<String, String> {
    let lines: usize = field(args, "lines")
        .and_then(|value| value.parse().ok())
        .unwrap_or(200);
    let mut buffer = vec![0u8; 1 << 20];
    // SAFETY: the buffer is valid for `buffer.len()` bytes.
    let read = unsafe {
        libc::klogctl(
            SYSLOG_READ_ALL,
            buffer.as_mut_ptr() as *mut libc::c_char,
            buffer.len() as libc::c_int,
        )
    };
    if read < 0 {
        return Err(format!(
            "klogctl(READ_ALL) failed: {} (needs cap_syslog, or sysctl kernel.dmesg_restrict=0)",
            std::io::Error::last_os_error()
        ));
    }
    let text = String::from_utf8_lossy(&buffer[..read as usize]);
    let all: Vec<&str> = text.lines().map(strip_level).collect();
    let start = all.len().saturating_sub(lines);
    Ok(all[start..].join("\n"))
}

/// Remove the `<N>` priority prefix the ring buffer puts in front of every line.
pub fn strip_level(line: &str) -> &str {
    let Some(rest) = line.strip_prefix('<') else {
        return line;
    };
    let Some(end) = rest.find('>') else {
        return line;
    };
    if end <= 2 && rest[..end].chars().all(|c| c.is_ascii_digit()) {
        &rest[end + 1..]
    } else {
        line
    }
}

// ---------------------------------------------------------------------------------------- kallsyms

fn kallsyms(args: &J) -> Result<String, String> {
    let filter = field(args, "filter").unwrap_or("").to_ascii_lowercase();
    let limit: usize = field(args, "limit")
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let text = std::fs::read_to_string("/proc/kallsyms")
        .map_err(|e| format!("cannot read /proc/kallsyms: {e}"))?;
    let mut out = String::new();
    let mut shown = 0;
    let mut zeroed = false;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(address), Some(kind), rest) = (
            parts.next(),
            parts.next(),
            parts.collect::<Vec<_>>().join(" "),
        ) else {
            continue;
        };
        if address == "0000000000000000" {
            zeroed = true;
        }
        if !filter.is_empty()
            && !rest.to_ascii_lowercase().contains(&filter)
            && !address.ends_with(filter.as_str())
        {
            continue;
        }
        if shown >= limit {
            break;
        }
        let _ = writeln!(out, "{address} {kind} {rest}");
        shown += 1;
    }
    if zeroed {
        let _ = writeln!(
            out,
            "\n(addresses are zeroed: kptr_restrict={}; needs cap_syslog or kptr_restrict=0)",
            read_trim("/proc/sys/kernel/kptr_restrict")
        );
    }
    if out.is_empty() {
        return Ok("no matching symbols".into());
    }
    Ok(out)
}

// -------------------------------------------------------------------------------------- msr/devmem

pub fn parse_number(text: &str) -> Option<u64> {
    let text = text.trim();
    match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => text.parse().ok(),
    }
}

fn msr(args: &J) -> Result<String, String> {
    let cpu: u32 = field(args, "cpu")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let reg = field(args, "reg").ok_or("msr needs `reg` (e.g. 0x10 for TSC)")?;
    let reg = parse_number(reg).ok_or_else(|| format!("invalid msr register {reg:?}"))?;
    let path = format!("/dev/cpu/{cpu}/msr");
    let file = std::fs::File::open(&path)
        .map_err(|e| format!("cannot open {path}: {e} (load msr module; needs cap_sys_rawio)"))?;
    let mut bytes = [0u8; 8];
    file.read_exact_at(&mut bytes, reg)
        .map_err(|e| format!("cannot read {path} at 0x{reg:x}: {e} (needs cap_sys_rawio)"))?;
    Ok(format!(
        "cpu{cpu} msr 0x{reg:x} = 0x{:016x} ({})",
        u64::from_le_bytes(bytes),
        u64::from_le_bytes(bytes)
    ))
}

fn devmem(args: &J) -> Result<String, String> {
    let addr = field(args, "addr").ok_or("devmem needs `addr` (hex, e.g. 0xfed00000)")?;
    let addr = parse_number(addr).ok_or_else(|| format!("invalid address {addr:?}"))?;
    let len: usize = field(args, "len")
        .and_then(|value| value.parse().ok())
        .unwrap_or(64)
        .min(4096);
    let file = std::fs::File::open("/dev/mem")
        .map_err(|e| format!("cannot open /dev/mem: {e} (needs cap_sys_rawio)"))?;
    let mut bytes = vec![0u8; len];
    file.read_exact_at(&mut bytes, addr)
        .map_err(|e| format!("cannot read /dev/mem at 0x{addr:x}: {e} (needs cap_sys_rawio; STRICT_DEVMEM forbids RAM)"))?;
    let mut out = String::new();
    for (index, chunk) in bytes.chunks(16).enumerate() {
        let hex: Vec<String> = chunk.iter().map(|byte| format!("{byte:02x}")).collect();
        let ascii: String = chunk
            .iter()
            .map(|byte| {
                if byte.is_ascii_graphic() {
                    *byte as char
                } else {
                    '.'
                }
            })
            .collect();
        let _ = writeln!(
            out,
            "{:016x}  {:<47}  |{ascii}|",
            addr + (index * 16) as u64,
            hex.join(" ")
        );
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------- trace

fn tracing_root() -> Option<std::path::PathBuf> {
    ["/sys/kernel/tracing", "/sys/kernel/debug/tracing"]
        .into_iter()
        .map(std::path::PathBuf::from)
        .find(|path| path.join("current_tracer").is_file())
}

fn trace(args: &J) -> Result<String, String> {
    let root = tracing_root().ok_or(
        "ftrace is not mounted; `mount -t tracefs nodev /sys/kernel/tracing` (needs cap_sys_admin)",
    )?;
    let op = field(args, "op").unwrap_or("status");
    match op {
        "status" => {
            let mut out = String::new();
            let _ = writeln!(out, "tracing    {}", root.display());
            let _ = writeln!(
                out,
                "tracer     {}",
                read_trim(&root.join("current_tracer").to_string_lossy())
            );
            let _ = writeln!(
                out,
                "on         {}",
                read_trim(&root.join("tracing_on").to_string_lossy())
            );
            let filters =
                std::fs::read_to_string(root.join("set_ftrace_filter")).unwrap_or_default();
            let _ = writeln!(
                out,
                "filters    {} entries",
                filters.lines().filter(|l| !l.trim().is_empty()).count()
            );
            Ok(out)
        }
        "on" => {
            if let Some(function) = field(args, "function") {
                std::fs::write(root.join("set_ftrace_filter"), function)
                    .map_err(|e| format!("cannot set ftrace filter: {e} (needs cap_sys_admin)"))?;
            }
            std::fs::write(root.join("current_tracer"), "function")
                .map_err(|e| format!("cannot set current_tracer: {e} (needs cap_sys_admin)"))?;
            std::fs::write(root.join("tracing_on"), "1")
                .map_err(|e| format!("cannot enable tracing: {e}"))?;
            Ok(format!(
                "ftrace function tracing on{}; read {}",
                field(args, "function")
                    .map(|f| format!(" (filter {f})"))
                    .unwrap_or_default(),
                root.join("trace").display()
            ))
        }
        "off" => {
            std::fs::write(root.join("tracing_on"), "0")
                .map_err(|e| format!("cannot disable tracing: {e}"))?;
            std::fs::write(root.join("current_tracer"), "nop")
                .map_err(|e| format!("cannot reset tracer: {e}"))?;
            Ok("ftrace off (tracer nop)".into())
        }
        "read" => {
            let lines: usize = field(args, "lines")
                .and_then(|value| value.parse().ok())
                .unwrap_or(100);
            let text = std::fs::read_to_string(root.join("trace"))
                .map_err(|e| format!("cannot read trace: {e}"))?;
            let all: Vec<&str> = text.lines().collect();
            Ok(all[all.len().saturating_sub(lines)..].join("\n"))
        }
        other => Err(format!(
            "trace op {other:?}: use status, on [function], off, read"
        )),
    }
}

// ------------------------------------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sysctl_keys_map_to_proc_paths() {
        assert_eq!(
            sysctl_path("kernel.kptr_restrict").unwrap(),
            "/proc/sys/kernel/kptr_restrict"
        );
        assert_eq!(
            sysctl_path("net.ipv4.ip_forward").unwrap(),
            "/proc/sys/net/ipv4/ip_forward"
        );
        assert!(sysctl_path("../etc/passwd").is_err());
        assert!(sysctl_path("/etc/shadow").is_err());
        assert!(sysctl_path("kernel..x").is_err());
        assert!(sysctl_path("").is_err());
    }

    #[test]
    fn capabilities_decode_by_bit() {
        assert_eq!(cap_names(0), Vec::<&str>::new());
        assert_eq!(cap_names(1 << 21), vec!["sys_admin"]);
        assert_eq!(
            cap_names((1 << 21) | (1 << 16)),
            vec!["sys_module", "sys_admin"]
        );
        assert_eq!(cap_names(1 << 39), vec!["bpf"]);
    }

    #[test]
    fn numbers_parse_hex_or_decimal() {
        assert_eq!(parse_number("0x10"), Some(16));
        assert_eq!(parse_number("0Xfed00000"), Some(0xfed0_0000));
        assert_eq!(parse_number("42"), Some(42));
        assert_eq!(parse_number("nope"), None);
    }

    #[test]
    fn dmesg_levels_are_stripped_only_when_present() {
        assert_eq!(strip_level("<6>hello world"), "hello world");
        assert_eq!(strip_level("<12>twelve"), "twelve");
        assert_eq!(strip_level("plain line"), "plain line");
        assert_eq!(strip_level("<notalevel>x"), "<notalevel>x");
        assert_eq!(strip_level("<12345>x"), "<12345>x");
    }

    #[test]
    fn info_and_caps_report_this_machine() {
        let info = info();
        assert!(info.contains("kernel"), "{info}");
        assert!(info.contains("cap_eff"), "{info}");
        assert!(info.contains("modules"), "{info}");
        let caps = caps_text();
        assert!(caps.contains("cap_eff"), "{caps}");
        assert!(caps.contains("sysctl set"), "{caps}");
    }

    #[test]
    fn read_only_actions_answer() {
        // A sysctl read works for everyone; the key exists on every Linux box.
        let input = J::Obj(vec![
            ("action".into(), J::Str("sysctl".into())),
            (
                "args".into(),
                J::Obj(vec![("key".into(), J::Str("kernel.kptr_restrict".into()))]),
            ),
        ]);
        let out = dispatch(&input).unwrap();
        assert!(out.starts_with("kernel.kptr_restrict = "), "{out}");

        let modules = dispatch(&J::Obj(vec![
            ("action".into(), J::Str("modules".into())),
            (
                "args".into(),
                J::Obj(vec![("limit".into(), J::Str("3".into()))]),
            ),
        ]))
        .unwrap();
        assert!(modules.lines().count() <= 3, "{modules}");
    }

    #[test]
    fn a_json_string_args_object_is_accepted() {
        let input = J::Obj(vec![
            ("action".into(), J::Str("sysctl".into())),
            (
                "args".into(),
                J::Str("{\"key\":\"kernel.kptr_restrict\"}".into()),
            ),
        ]);
        let out = dispatch(&input).unwrap();
        assert!(out.starts_with("kernel.kptr_restrict = "), "{out}");
    }

    #[test]
    fn unknown_actions_list_the_real_ones() {
        let err = dispatch(&J::Obj(vec![("action".into(), J::Str("rm-rf".into()))])).unwrap_err();
        assert!(err.contains("unknown kernel action"), "{err}");
        for action in ACTIONS {
            assert!(err.contains(action), "{action} missing from {err}");
        }
    }
}
