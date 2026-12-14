//! UTC date helpers replacing the Tcl `clock format` calls used for output
//! naming (`%Y%m%d` tarball stamps, `%Y-%m-%d` README dates, `%H%M%S` log
//! timestamps). Implemented with the civil-days algorithm, no dependencies.

use std::time::{SystemTime, UNIX_EPOCH};

/// Returns (year, month, day, hour, min, sec) in UTC for the current time.
fn now_utc() -> (i64, u32, u32, u32, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    civil_from_unix(secs)
}

/// Howard Hinnant's `civil_from_days` algorithm.
pub fn civil_from_unix(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // day of era [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // year of era
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // day of year
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if m <= 2 { y + 1 } else { y };
    (
        year,
        m,
        d,
        (rem / 3600) as u32,
        ((rem % 3600) / 60) as u32,
        (rem % 60) as u32,
    )
}

/// `clock format ... -format %Y%m%d` → e.g. `20261207`.
pub fn today_yyyymmdd() -> String {
    let (y, m, d, ..) = now_utc();
    format!("{y:04}{m:02}{d:02}")
}

/// `clock format ... -format %H%M%S` → e.g. `103015`.
pub fn timestamp_hhmmss() -> String {
    let (_, _, _, h, mi, s) = now_utc();
    format!("{h:02}{mi:02}{s:02}")
}

/// `clock format ... -format {%Y-%m-%d}` → e.g. `2026-12-07`.
pub fn date_ymd_hyphen() -> String {
    let (y, m, d, ..) = now_utc();
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_epochs() {
        // 2026-11-23 00:00:00 UTC (verified against Python datetime)
        assert_eq!(civil_from_unix(1_795_392_000), (2026, 11, 23, 0, 0, 0));
        // 1970-01-01 00:00:00 UTC
        assert_eq!(civil_from_unix(0), (1970, 1, 1, 0, 0, 0));
        // Leap day 2024-02-29 12:34:56 UTC
        assert_eq!(civil_from_unix(1_709_210_096), (2024, 2, 29, 12, 34, 56));
    }
}
