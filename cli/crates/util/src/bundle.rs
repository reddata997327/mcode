//! Finds the bundled server beside the real client executable, following symlinks on `PATH`.

use std::path::{Path, PathBuf};

use crate::path::realpath;

/// The bundled TypeScript binary's file name.
pub const SERVER: &str = if cfg!(windows) {
    "mcode.exe"
} else {
    "mcode"
};

/// The native server binary's file name (`mcode-server`), which ships beside the client.
pub const SERVER_BIN: &str = if cfg!(windows) {
    "mcode-server.exe"
} else {
    "mcode-server"
};

/// The native server binary beside this executable, when there is one ([`beside_named`]).
pub fn server_binary() -> Option<PathBuf> {
    beside_named(&std::env::current_exe().ok()?, SERVER_BIN)
}

/// The TypeScript binary beside this executable, when there is one ([`beside`]).
pub fn server() -> Option<PathBuf> {
    beside(&std::env::current_exe().ok()?)
}

/// Returns the sibling `SERVER_BIN`'s real path, without a Windows verbatim prefix. Rejects the client executable itself.
pub fn beside_named(executable: &Path, name: &str) -> Option<PathBuf> {
    let real = realpath(executable)?;
    let server = realpath(&real.parent()?.join(name))?;
    (server != real && server.is_file()).then_some(server)
}

/// Returns the sibling server's real path, without a Windows verbatim prefix. Rejects the client executable itself.
pub fn beside(executable: &Path) -> Option<PathBuf> {
    let real = realpath(executable)?;
    let server = realpath(&real.parent()?.join(SERVER))?;
    (server != real && server.is_file()).then_some(server)
}
