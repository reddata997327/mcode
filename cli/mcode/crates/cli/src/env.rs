/// The loopback hosts every client request to the local service must reach without a proxy.
const LOOPBACK: &str = "127.0.0.1,localhost,::1";

/// Sets `NO_PROXY` and `no_proxy` to the same merged list: both inherited lists plus the loopback
/// hosts. reqwest reads `NO_PROXY` and falls back to `no_proxy`; servers this client starts inherit
/// both. Call it before any thread starts.
#[allow(unsafe_code)]
pub fn apply_no_proxy() {
    let value = no_proxy(
        std::env::var("NO_PROXY").ok().as_deref(),
        std::env::var("no_proxy").ok().as_deref(),
    );
    // SAFETY: `main` calls this first, before any other thread exists.
    unsafe {
        std::env::set_var("NO_PROXY", &value);
        std::env::set_var("no_proxy", &value);
    }
}

/// The merged list: trimmed, non-empty entries in order, each once.
pub fn no_proxy(upper: Option<&str>, lower: Option<&str>) -> String {
    let mut entries: Vec<&str> = Vec::new();
    for entry in [upper, lower, Some(LOOPBACK)]
        .into_iter()
        .flatten()
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        if !entries.contains(&entry) {
            entries.push(entry);
        }
    }
    entries.join(",")
}

/// `MCODE_CLIENT` defaults to `mcode`. An explicitly empty value is retained.
pub fn client() -> String {
    std::env::var("MCODE_CLIENT").unwrap_or_else(|_| "mcode".to_owned())
}
