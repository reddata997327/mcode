//! Plugin reads backed by the local host: locale, UTC offset and terminal text measurements.

use mcode_plugin_abi as abi;
use romatui::prelude::*;
use unicode_segmentation::UnicodeSegmentation;

/// The user's locale as a BCP 47 tag, from the first of `LC_ALL`, `LC_MESSAGES` and `LANG` that is set, as POSIX
/// orders them; when that names none (unset, `C`, `POSIX`, empty), the user's default locale on Windows (win-locale), and
/// elsewhere `None`.
pub fn locale() -> Option<String> {
    locale_of(|name| std::env::var(name).ok()).or_else(system_locale)
}

#[cfg(windows)]
fn system_locale() -> Option<String> {
    mcode_util::win::user_locale()
}

#[cfg(not(windows))]
fn system_locale() -> Option<String> {
    None
}

/// [`locale`] over the variables `var` gives.
pub fn locale_of(var: impl Fn(&str) -> Option<String>) -> Option<String> {
    let value = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(var)
        .find(|value| !value.is_empty())?;
    // `en_US.UTF-8@euro`: the language and the territory, without the codeset and the modifier.
    let name = value.split(['.', '@']).next().unwrap_or_default();
    if name.is_empty() || name == "C" || name == "POSIX" {
        return None;
    }
    Some(name.replace('_', "-"))
}

/// The seconds local time is east of UTC at `at`, in milliseconds since the epoch, in the process's zone.
pub fn utc_offset(at: i64) -> i32 {
    mcode_util::time::Zone::Local.offset(at)
}

/// The cells `text` takes in a row as RomaTui draws it in `app`, and its graphemes; a line break (`\n` or `\r\n`) takes
/// no cell and is no grapheme.
pub fn measure(app: &App, text: &str) -> abi::Measure {
    let lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    let context = app.session().context();
    let (mut cells, mut graphemes) = (0, 0);
    for line in lines {
        cells += context
            .text_width(line, app.width_method())
            .unwrap_or_else(|_| unicode_width::UnicodeWidthStr::width(line) as u32);
        graphemes += line.graphemes(true).count() as u32;
    }
    abi::Measure { cells, graphemes }
}
