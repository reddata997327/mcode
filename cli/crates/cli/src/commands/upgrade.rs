//! `upgrade` prints installation-specific update instructions and exits with status 1.

use std::path::Path;

use mcode_util::error;

use super::Context;
use crate::args::UpgradeArgs;
use crate::help::VERSION;

pub fn run(_context: &Context, _args: &UpgradeArgs) -> error::Result<()> {
    eprint!(
        "{}",
        message(VERSION, mcode_util::bundle::server().as_deref())
    );
    Err(crate::output::Exit(1).into())
}

/// What `upgrade` says in a build of `version`, with `bundled` the `mcode` installed beside it.
fn message(version: &str, bundled: Option<&Path>) -> String {
    const SEPARATE: &str =
        "`mcode upgrade` updates a separate TypeScript install, not this one.\n";
    if version.starts_with("0.0.0-native-") {
        return format!(
            "This is an Mcode native CLI preview build; re-run the install script to update it and its bundled \
             server.\n{SEPARATE}"
        );
    }
    if let Some(bundled) = bundled {
        return format!(
            "This mcode is updated with the mcode installed beside it ({}): run `mcode upgrade`.\n",
            bundled.display()
        );
    }
    if version == "local" {
        return format!(
            "This mcode is a source build; rebuild it to update it.\n{SEPARATE}"
        );
    }
    format!("This mcode has no updater; update it the way you installed it.\n{SEPARATE}")
}
