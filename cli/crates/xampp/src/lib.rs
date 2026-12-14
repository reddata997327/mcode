//! # xampp-build-core
//!
//! Pure Rust rebuild of the XAMPP Linux build system (originally `createstack.tcl`
//! and friends, written in Tcl/Itcl by Apache Friends / Bitnami).
//!
//! Module map (Tcl original → Rust):
//!   * `metadata/versions/*.ini`, `bitnami::iniFileGet`        → [`ini`], [`versions`]
//!   * `src/versions.tcl` (`versions::get`, `revisions::get`)  → [`versions`]
//!   * `src/color.tcl` (`message`)                             → [`message`]
//!   * `src/common.tcl` (`buildEnvironment`, `vtrackerParser`) → [`env`], [`vtracker`]
//!   * `src/xampp-components.tcl` + component classes          → [`component`], [`registry`], [`recipes`]
//!   * `src/xamppstacks.tcl` + `src/stacks.tcl` (stack class)  → [`stack`], [`stacks_xampp`]
//!   * `src/createstack.tcl` actions                           → [`actions`]
//!   * installer / tarball naming, `getInstallerName`          → [`naming`]
//!   * per-component build pipeline (`findTarball`, `build`…)  → [`planner`], [`driver`]
//!   * component metadata (`metadata/components/general.ini`)  → [`metadata`]

pub mod dates;
pub mod driver;
pub mod env;
pub mod ini;
pub mod json;
pub mod message;
pub mod metadata;
pub mod naming;
pub mod planner;
pub mod recipes;
pub mod registry;
pub mod stack;
pub mod stacks_xampp;
pub mod versions;
pub mod vtracker;

pub mod actions;
pub mod agent;
pub mod component;

/// Result type used across the crate: the Tcl original calls `exit 1` on
/// fatal errors; the Rust port returns an error that the binaries turn into
/// exit codes.
pub type CoreResult<T> = Result<T, CoreError>;

#[derive(Debug)]
pub enum CoreError {
    /// Message printed like `message fatalerror`.
    Fatal(String),
    /// Message printed like `message error` (non fatal, but the action fails).
    Error(String),
    Io(std::io::Error),
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::Fatal(m) => write!(f, "{m}"),
            CoreError::Error(m) => write!(f, "{m}"),
            CoreError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<std::io::Error> for CoreError {
    fn from(e: std::io::Error) -> Self {
        CoreError::Io(e)
    }
}

pub fn fatal<T>(msg: impl Into<String>) -> CoreResult<T> {
    Err(CoreError::Fatal(msg.into()))
}
