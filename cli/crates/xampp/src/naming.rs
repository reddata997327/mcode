//! Output naming — parity with `getInstallerName` / `getPlatformName` /
//! `compressTarball` (`regsub -- {-\d*$} ...`) / `getOutputSuffix`.

/// Installer file name (`xampp-linux-x64-8.5.13-1-installer.run`).
#[derive(Debug, Clone)]
pub struct InstallerName {
    pub name: String,
}

impl InstallerName {
    pub fn from_name(name: String) -> InstallerName {
        InstallerName { name }
    }
}

impl std::fmt::Display for InstallerName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// `getPlatformName {target}` parity (src/util.tcl).
pub fn platform_name(target: &str) -> String {
    if target == "osx-x64" {
        "osx-x86_64".to_string()
    } else {
        target.to_string()
    }
}

/// `getOutputSuffix` parity (src/common.tcl).
pub fn output_suffix(target: &str) -> &'static str {
    match target {
        "windows" | "windows-x64" => "exe",
        "linux" | "linux-x64" => "run",
        "osx-x86" | "osx-x64" | "osx-arm64" => "app",
        _ => "run",
    }
}

/// Date-stamped base tarball name produced by `compressTarball`:
///
/// `newTarballName = regsub {-\d*$} $baseTarball {}-$timeStamp`
///
/// The trailing `-<digits>` group is stripped from the base tarball name and
/// `YYYYMMDD` appended — including the quirky case where the tarball has no
/// date suffix (e.g. `xampp85-linux-x64` → `xampp85-linux-YYYYMMDD`).
pub fn compress_tarball_name(base_tarball: &str, timestamp: &str) -> String {
    let stripped = strip_trailing_dash_digits(base_tarball);
    format!("{stripped}-{timestamp}")
}

/// Tcl `regsub -- {-\d*$} $s {}`: removes the final `-<digits>` suffix.
pub fn strip_trailing_dash_digits(s: &str) -> String {
    if let Some(pos) = s.rfind('-') {
        let tail = &s[pos + 1..];
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            return s[..pos].to_string();
        }
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_trailing_digits_like_the_tcl_regex() {
        // "xampp82-...-20261123" ends in digits → stripped, new date appended
        assert_eq!(
            compress_tarball_name("xampp82-linux-x64-20261123", "20261207"),
            "xampp82-linux-x64-20261207"
        );
        // quirk kept: "-x64" is NOT all digits, so the Tcl `-\d*$` regex does
        // not strip it and the new date is simply appended
        assert_eq!(
            compress_tarball_name("xampp85-linux-x64", "20261207"),
            "xampp85-linux-x64-20261207"
        );
        // "2.4.71" contains dots → no strip either
        assert_eq!(strip_trailing_dash_digits("httpd-2.4.71"), "httpd-2.4.71");
        assert_eq!(strip_trailing_dash_digits("plain"), "plain");
        assert_eq!(strip_trailing_dash_digits("pkg-42"), "pkg");
    }

    #[test]
    fn output_suffixes_match_common_tcl() {
        assert_eq!(output_suffix("linux-x64"), "run");
        assert_eq!(output_suffix("osx-x64"), "app");
        assert_eq!(output_suffix("windows-x64"), "exe");
    }
}
