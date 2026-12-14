//! Looks first in `MCODE_CHANNEL`, then the client's default channel, then other registrations. Among scanned
//! services, prefer one owned by the resolved `mcode` binary; otherwise prefer the newest. Discovery never
//! modifies a registration or stops a service.

use std::path::{Path, PathBuf};

use futures_util::future::join_all;
use mcode_api::transport::Transport;
use mcode_local::channel;
use mcode_local::paths::Paths;
use mcode_local::registration;
use mcode_util::path::realpath;

use crate::probe::{self, Decision, LocalService, REQUEST_TIMEOUT};
use crate::server_command::ServerCommand;

/// A service discovery found, and where it was registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub service: LocalService,
    pub file: PathBuf,
    /// The channel the file name stands for: `latest` for `service.json`, else the part after
    /// `service-` (a legacy file shows its hash).
    pub channel: String,
}

/// Why no candidate was usable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// Why the first registration that answered or timed out could not be used, if any (such as
    /// "Background service failed to start").
    pub reason: Option<String>,
    /// The first registration of a live service that is not ready yet: it answered that it is
    /// starting, or it did not answer in time. A client waits on it instead of starting a service
    /// beside it. When this is `None`, a `reason` is final: the service failed or is incompatible.
    pub pending: Option<PathBuf>,
}

/// Discovers a ready, compatible service. `env_channel` is `MCODE_CHANNEL`. Among the scanned
/// registrations it prefers the service of the TypeScript binary [`ServerCommand::from_env`] resolves.
pub async fn discover(
    transport: &dyn Transport,
    paths: &Paths,
    env_channel: Option<&str>,
) -> Result<Found, Missing> {
    discover_with(
        transport,
        paths,
        env_channel,
        &Owner::new(ServerCommand::from_env()),
    )
    .await
}

/// [`discover`], preferring the service `owner` runs among the scanned registrations.
pub async fn discover_with(
    transport: &dyn Transport,
    paths: &Paths,
    env_channel: Option<&str>,
    owner: &Owner,
) -> Result<Found, Missing> {
    let preferred = preferred(paths, env_channel);
    let mut missing = Missing {
        reason: None,
        pending: None,
    };
    for file in &preferred {
        match usable(transport, file).await {
            Ok(found) => return Ok(found),
            Err(unusable) => missing.add(file, unusable),
        }
    }
    let scanned = scan(&paths.state, &preferred);
    // Probes run together so that unresponsive registrations cost one timeout, not one each.
    let results = join_all(scanned.iter().map(|file| usable(transport, file))).await;
    let mut ready = Vec::new();
    for (file, result) in scanned.iter().zip(results) {
        match result {
            Ok(found) => ready.push(found),
            Err(unusable) => missing.add(file, unusable),
        }
    }
    if ready.len() < 2 {
        return ready.pop().ok_or(missing);
    }
    Ok(owner.pick(ready).await)
}

/// Identifies the server binary by executable path, falling back to its reported version when no process matches.
pub struct Owner {
    command: ServerCommand,
    process_executable: Box<dyn Fn(u32) -> Option<PathBuf> + Send + Sync>,
}

impl Owner {
    pub fn new(command: ServerCommand) -> Self {
        Self::with_lookup(command, process_executable)
    }

    /// `lookup` gives the executable a process runs, as [`process_executable`] does.
    pub fn with_lookup(
        command: ServerCommand,
        lookup: impl Fn(u32) -> Option<PathBuf> + Send + Sync + 'static,
    ) -> Self {
        Self {
            command,
            process_executable: Box::new(lookup),
        }
    }

    // The first of `ready` (newest first, at least two) that this binary runs, else the newest.
    async fn pick(&self, mut ready: Vec<Found>) -> Found {
        let index = match self.position_by_executable(&ready) {
            Some(index) => Some(index),
            None => self.position_by_version(&ready).await,
        };
        if let Some(index) = index {
            log::info!(
                "service discovery prefers {} run by {:?}",
                ready[index].file.display(),
                self.command.program
            );
        }
        ready.swap_remove(index.unwrap_or(0))
    }

    fn position_by_executable(&self, ready: &[Found]) -> Option<usize> {
        let executable = resolve(&self.command.program)?;
        ready.iter().position(|found| {
            (self.process_executable)(found.service.registration.pid)
                .is_some_and(|path| path == executable)
        })
    }

    async fn position_by_version(&self, ready: &[Found]) -> Option<usize> {
        let version = binary_version(&self.command).await?;
        ready
            .iter()
            .position(|found| found.service.version.as_deref() == Some(version.as_str()))
    }
}

/// Whether process `pid` runs the executable `command` starts. `false` when either is unknown, or when `command` passes
/// leading arguments to an interpreter, which runs other programs too.
pub fn runs(command: &ServerCommand, pid: u32) -> bool {
    command.args.is_empty()
        && resolve(&command.program)
            .is_some_and(|executable| process_executable(pid) == Some(executable))
}

/// The version `<binary> --version` prints: `mcode v1.2.3` gives `1.2.3`, as Desktop's `parseCliVersion` reads it,
/// and a bare version stays. `None` when it does not run or print within the probe timeout.
pub async fn binary_version(server: &ServerCommand) -> Option<String> {
    let mut command = tokio::process::Command::new(&server.program);
    command
        .args(&server.args)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(REQUEST_TIMEOUT, command.output())
        .await
        .ok()?
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    let version = text.rsplit_once(" v").map_or(text, |(_, version)| version);
    (output.status.success() && !version.is_empty()).then(|| version.to_owned())
}

/// The executable process `pid` runs, real as `resolve` makes it; the image path when it cannot be
/// canonicalized. `None` when the process cannot be opened.
#[cfg(windows)]
pub fn process_executable(pid: u32) -> Option<PathBuf> {
    let image = mcode_util::win::process_image(pid).ok()?;
    Some(realpath(&image).unwrap_or(image))
}

/// The executable process `pid` runs, with symlinks resolved. A binary replaced since it started
/// keeps its path. `None` where the platform does not tell (only Linux and Windows do here).
#[cfg(not(windows))]
pub fn process_executable(pid: u32) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let link = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let text = link.to_str()?;
    Some(PathBuf::from(
        text.strip_suffix(" (deleted)").unwrap_or(text),
    ))
}

// `program` as `Command` would find it (a path, else on `PATH`), with symlinks resolved.
fn resolve(program: &std::ffi::OsStr) -> Option<PathBuf> {
    let program = Path::new(program);
    if program.components().count() > 1 {
        return realpath(program);
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
        .and_then(|candidate| realpath(&candidate))
}

impl Missing {
    fn add(&mut self, file: &Path, unusable: Unusable) {
        let reason = match unusable {
            Unusable::Gone => return,
            Unusable::Pending(reason) => {
                self.pending.get_or_insert_with(|| file.to_owned());
                reason
            }
            Unusable::Failed(reason) => reason,
        };
        self.reason.get_or_insert(reason);
    }
}

/// The registration files of `MCODE_CHANNEL` and of the default channel, without duplicates.
pub fn preferred(paths: &Paths, env_channel: Option<&str>) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = env_channel
        .filter(|channel| !channel.is_empty())
        .into_iter()
        .chain([channel::DEFAULT])
        .map(|channel| registration::Files::new(paths, channel).file)
        .collect();
    files.dedup();
    files
}

/// Every `service*.json` in `state` not in `skip`, newest first.
pub fn scan(state: &Path, skip: &[PathBuf]) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(state) else {
        return Vec::new();
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with("service") && name.ends_with(".json")
        })
        .filter(|entry| !skip.contains(&entry.path()))
        .filter_map(|entry| {
            let metadata = entry.metadata().ok().filter(std::fs::Metadata::is_file)?;
            Some((metadata.modified().ok()?, entry.path()))
        })
        .collect();
    files.sort_by(|left, right| right.cmp(left));
    files.into_iter().map(|(_, file)| file).collect()
}

/// The channel a registration file name stands for.
pub fn channel_of(file: &Path) -> String {
    let name = file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    match name
        .strip_prefix("service-")
        .and_then(|rest| rest.strip_suffix(".json"))
    {
        Some(channel) => channel.to_owned(),
        None => channel::DEFAULT.to_owned(),
    }
}

// Why a registration is not usable.
enum Unusable {
    /// No registration, or no process answers for it.
    Gone,
    /// Starting, or registered and not answering in time.
    Pending(String),
    /// Failed to start, or incompatible.
    Failed(String),
}

// The service registered in `file` when it is ready and compatible.
async fn usable(transport: &dyn Transport, file: &Path) -> Result<Found, Unusable> {
    let registration = registration::read(file).ok_or(Unusable::Gone)?;
    let probe = probe::probe(transport, &registration, REQUEST_TIMEOUT).await;
    if probe.timed_out {
        return Err(Unusable::Pending(format!(
            "Background service at {} is not responding",
            registration.url
        )));
    }
    let service = probe.service.ok_or(Unusable::Gone)?;
    match probe::decide(&service, None) {
        Decision::Reuse => Ok(Found {
            service,
            file: file.to_owned(),
            channel: channel_of(file),
        }),
        Decision::Wait => Err(Unusable::Pending(format!(
            "Background service at {} is still starting",
            service.endpoint.url
        ))),
        Decision::Fail(reason) => Err(Unusable::Failed(reason)),
        Decision::Replace { .. } => unreachable!("no version requirement"),
    }
}
