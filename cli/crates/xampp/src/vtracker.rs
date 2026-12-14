//! Vtracker parser — parity with `vtrackerParser` (src/common.tcl).
//!
//! Format: `prog <name> =` starts a multi-line entry; inside the entry,
//! `key = value` lines are matched case-insensitively. In the original the
//! files live under `<projectDir>/tools/vtracker/<file>` (e.g. `frameworks`).

use crate::{CoreError, CoreResult};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default)]
pub struct VtrackerParser {
    entries: HashMap<String, String>,
    keys: Vec<String>,
}

impl VtrackerParser {
    pub fn parse(text: &str) -> VtrackerParser {
        let mut entries = HashMap::new();
        let mut keys = Vec::new();
        let mut current: Option<(String, String)> = None;
        for raw in text.lines() {
            let line = raw.trim_end_matches('\r');
            let trimmed = line.trim_start();
            // prog <name> = ...
            if let Some(rest) = trimmed.strip_prefix("prog ") {
                if let Some(prev) = current.take() {
                    entries.insert(prev.0, prev.1);
                }
                let rest = rest.trim_start();
                // name up to whitespace, then optional '='
                let mut it = rest.splitn(2, char::is_whitespace);
                let name = it.next().unwrap_or("").to_string();
                let after = it.next().unwrap_or("").trim_start();
                if after.is_empty() || after.starts_with('=') {
                    current = Some((name.to_lowercase(), String::new()));
                    keys.push(name);
                } else {
                    // `prog name =` data may be on the same line; treat rest as data
                    current = Some((name.to_lowercase(), String::new()));
                    keys.push(name);
                }
                continue;
            }
            if let Some((_, data)) = current.as_mut() {
                if !trimmed.is_empty() {
                    data.push_str(line);
                    data.push('\n');
                }
            }
        }
        if let Some(prev) = current.take() {
            entries.insert(prev.0, prev.1);
        }
        VtrackerParser { entries, keys }
    }

    pub fn load_file(path: &Path) -> CoreResult<VtrackerParser> {
        if !path.is_file() {
            return Err(CoreError::Fatal(format!(
                "vtracker file {} does not exist",
                path.display()
            )));
        }
        let text = std::fs::read_to_string(path)?;
        Ok(VtrackerParser::parse(&text))
    }

    /// `getKey $section $key` — returns "" when missing (parity).
    pub fn get_key(&self, section: &str, key: &str) -> String {
        let name = section.to_lowercase();
        let data = match self.entries.get(&name) {
            Some(d) if !d.is_empty() => d,
            _ => return String::new(),
        };
        for line in data.lines() {
            let t = line.trim();
            if let Some(eq) = t.find('=') {
                let k = t[..eq].trim();
                let v = t[eq + 1..].trim();
                if k.eq_ignore_ascii_case(key) {
                    return v.to_string();
                }
            }
        }
        String::new()
    }

    pub fn get_keys(&self) -> &[String] {
        &self.keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prog_entries() {
        let p = VtrackerParser::parse(
            "prog phpmyadmin =\n  version = 5.2.2\n  url = https://www.phpmyadmin.net\nprog wordpress =\n  version = 6.7\n",
        );
        assert_eq!(p.get_key("phpmyadmin", "version"), "5.2.2");
        assert_eq!(p.get_key("PHPMYADMIN", "url"), "https://www.phpmyadmin.net");
        assert_eq!(p.get_key("wordpress", "version"), "6.7");
        assert_eq!(p.get_key("missing", "version"), "");
    }
}
