//! Bitnami INI file parser — parity with `bitnami::iniFileGet` (Tcl, in
//! `lib/bitnami/util.tcl` in the original tree).
//!
//! Format: `[section]` headers, `key=value` lines, `#`/`;` comments,
//! blank lines ignored. Keys and sections are case sensitive, values keep
//! surrounding whitespace only from the first non-space char to the end
//! (trailing CR stripped).

#[derive(Debug, Clone, Default)]
pub struct Ini {
    sections: Vec<(String, Vec<(String, String)>)>,
}

impl Ini {
    pub fn parse(text: &str) -> Ini {
        let mut sections: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let mut current: Option<usize> = None;
        for raw in text.lines() {
            let line = raw.trim_end_matches('\r').trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') {
                if let Some(end) = line.find(']') {
                    let name = line[1..end].to_string();
                    sections.push((name, Vec::new()));
                    current = Some(sections.len() - 1);
                }
                continue;
            }
            if let Some(idx) = current {
                if let Some(eq) = line.find('=') {
                    let key = line[..eq].trim().to_string();
                    let val = line[eq + 1..].trim_start().to_string();
                    sections[idx].1.push((key, val));
                }
            }
        }
        Ini { sections }
    }

    pub fn from_file(path: &std::path::Path) -> std::io::Result<Ini> {
        let text = std::fs::read_to_string(path)?;
        Ok(Ini::parse(&text))
    }

    /// Parity with `bitnami::iniFileGet $file $section $key $default`.
    /// The first matching section wins; within a section the last `key=value`
    /// wins (matches Tcl `array set` semantics used by the original).
    pub fn get(&self, section: &str, key: &str, default: &str) -> String {
        let mut found: Option<String> = None;
        for (name, entries) in &self.sections {
            if name != section {
                continue;
            }
            for (k, v) in entries {
                if k == key {
                    found = Some(v.clone());
                }
            }
        }
        found.unwrap_or_else(|| default.to_string())
    }

    pub fn section(&self, name: &str) -> Option<&Vec<(String, String)>> {
        self.sections
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, e)| e)
    }

    pub fn section_names(&self) -> Vec<String> {
        self.sections.iter().map(|(n, _)| n.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_keys() {
        let ini = Ini::parse("[PHP]\n74=7.4.33\n82=8.2.36\n\n[XamppInstaller82Stack]\nlinux-x64=xampp82-linux-x64-20261123\n");
        assert_eq!(ini.get("PHP", "82", "undefined"), "8.2.36");
        assert_eq!(ini.get("PHP", "99", "undefined"), "undefined");
        assert_eq!(
            ini.get("XamppInstaller82Stack", "linux-x64", "null"),
            "xampp82-linux-x64-20261123"
        );
    }

    #[test]
    fn last_duplicate_key_wins() {
        let ini = Ini::parse("[S]\nk=1\nk=2\n");
        assert_eq!(ini.get("S", "k", ""), "2");
    }
}
