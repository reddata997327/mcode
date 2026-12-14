//! Resolves an explicit server, standalone process, or shared service. Only the client's own channel is eligible for
//! version replacement.

use mcode_api::error::Error as ApiError;
use mcode_api::transport::Transport;
use mcode_local::channel::Channels;
use mcode_local::paths::Paths;
use mcode_local::registration;
use mcode_local::service_config::{self, ServiceConfig};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::discover;
use crate::ensure;
use crate::probe::Endpoint;
use crate::server_command::ServerCommand;
use crate::standalone;

pub use crate::ensure::Reason;

pub const SERVER_TIMEOUT: Duration = Duration::from_secs(5);

/// What the command line asked for.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub server: Option<String>,
    pub standalone: bool,
    /// This client's version, for the mismatch warning.
    pub client_version: String,
    /// Use a standalone server instead of starting the service when none runs (`autostart: false`,
    /// which `run` uses so a one-off run leaves no service behind).
    pub standalone_fallback: bool,
    /// Restart a mismatched service in the client's own channel using the resolved TypeScript binary. Otherwise
    /// accept any version.
    pub replace: bool,
    /// Runs once before the service is started or restarted, for "Starting background server..." and "Restarting
    /// background server (version mismatch)...".
    pub on_start: Option<fn(&ensure::Reason)>,
}

/// The environment `resolve` reads.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Env {
    /// Falls back to `MCODE_SERVER_PASSWORD` when `MCODE_PASSWORD` is unset.
    pub password: Option<String>,
    /// `MCODE_CHANNEL`.
    pub channel: Option<String>,
    /// `MCODE_PRINT_LOGS=1`, which `--print-logs` sets.
    pub print_logs: bool,
    /// `MCODE_SERVER_BIN`, the server binary that serves.
    pub server_bin: Option<String>,
}

impl std::fmt::Debug for Env {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Env")
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("channel", &self.channel)
            .field("print_logs", &self.print_logs)
            .field("server_bin", &self.server_bin)
            .finish()
    }
}

impl Env {
    pub fn from_env() -> Self {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Self {
        // Effect's `Config.Redacted` takes an empty value as set, so an empty password is sent.
        Self {
            password: var("MCODE_PASSWORD").or_else(|| var("MCODE_SERVER_PASSWORD")),
            channel: var("MCODE_CHANNEL").filter(|channel| !channel.is_empty()),
            print_logs: var("MCODE_PRINT_LOGS").as_deref() == Some("1"),
            server_bin: var(ServerCommand::VAR),
        }
    }

    fn server(&self) -> ServerCommand {
        self.server_with(
            |name| std::env::var_os(name),
            cfg!(windows),
            mcode_util::bundle::server_binary(),
        )
    }

    /// `server_bin` stands in for `MCODE_SERVER_BIN`; `PATH` and `PATHEXT` come from `var`; `bundled` is the
    /// server binary beside this executable.
    fn server_with(
        &self,
        var: impl Fn(&str) -> Option<std::ffi::OsString>,
        windows: bool,
        bundled: Option<PathBuf>,
    ) -> ServerCommand {
        ServerCommand::resolve(
            |name| {
                if name == ServerCommand::VAR {
                    self.server_bin.clone().map(Into::into)
                } else {
                    var(name)
                }
            },
            windows,
            bundled,
        )
    }
}

/// A server the client can use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub endpoint: Endpoint,
    /// The version the server reported.
    pub version: String,
    pub source: Source,
    /// A warning already printed for an explicit server. A discovered service's version mismatch is only logged.
    pub warning: Option<String>,
}

/// Where the server came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// `--server`.
    Server,
    /// A registered background service, found or started, and the process it answered from.
    Service {
        channel: String,
        file: PathBuf,
        pid: u32,
    },
    /// A private server for this client; dropping the last handle stops it.
    Standalone(Arc<standalone::Server>),
}

impl Connection {
    /// The executable the server's process runs, for a service or a standalone server, which run on this machine; not
    /// for `--server`, which may be on another. `None` where the platform does not tell
    /// ([`discover::process_executable`]).
    pub fn executable(&self) -> Option<PathBuf> {
        match &self.source {
            Source::Server => None,
            Source::Service { pid, .. } => discover::process_executable(*pid),
            Source::Standalone(server) => discover::process_executable(server.pid),
        }
    }
}

/// A connection failure, with the TypeScript client's text.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct Error {
    pub message: String,
    /// Set for tagged upstream errors such as `ServiceConfig.InvalidError` so the CLI prints their tag.
    pub tag: Option<&'static str>,
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            tag: None,
        }
    }

    fn config(error: service_config::Error) -> Self {
        match &error {
            service_config::Error::InvalidConfig { .. } => Self {
                message: error.to_string(),
                tag: Some(service_config::INVALID_ERROR_TAG),
            },
            _ => Self::new(format!("Failed to read the service config: {error}")),
        }
    }
}

/// Finds the server to use: `--server`, else standalone, else a registered service.
pub async fn resolve(
    transport: Arc<dyn Transport>,
    paths: &Paths,
    env: &Env,
    options: &Options,
) -> Result<Connection, Error> {
    if options.server.is_some() && options.standalone {
        return Err(Error::new("--server and --standalone cannot be combined"));
    }
    if let Some(url) = &options.server {
        let endpoint = Endpoint::new(url, env.password.clone());
        let version = server_version(transport, &endpoint).await?;
        let warning = mismatch(&endpoint, &version, options);
        if let Some(warning) = &warning {
            eprintln!("{warning}");
        }
        return Ok(Connection {
            endpoint,
            version,
            source: Source::Server,
            warning,
        });
    }
    if options.standalone {
        return start_standalone(env).await;
    }
    let channels = Channels::from_vars(|name| match name {
        "MCODE_CHANNEL" => env.channel.clone().map(Into::into),
        _ => None,
    });
    let config = ServiceConfig::new(paths, &channels.channel)
        .read()
        .map_err(Error::config)?;
    if config.disabled == Some(true) {
        return start_standalone(env).await;
    }
    let own = registration::Files::new(paths, &channels.channel).file;
    let found = match discover::discover_with(
        transport.as_ref(),
        paths,
        env.channel.as_deref(),
        &discover::Owner::new(env.server()),
    )
    .await
    {
        Ok(found) => found,
        Err(_) if options.standalone_fallback => return start_standalone(env).await,
        Err(missing) => {
            ensure_missing(
                transport.clone(),
                paths,
                env,
                &config,
                own.clone(),
                options.on_start,
                missing,
            )
            .await?
        }
    };
    // TS's `local` build registers in channel `local`, so it never restarts the shared service. This client's channel
    // defaults to `latest`, and no TS binary there reports `local`: a `local` build restarts only in channel `local`.
    let local = options.client_version == "local" && channels.channel != "local";
    let found = match options.replace
        && !local
        && found.file == own
        && restarts(env, &found, &options.client_version).await
    {
        true => {
            let version = Some(options.client_version.clone());
            run_ensure(
                transport,
                paths,
                env,
                &config,
                found.file,
                version,
                options.on_start,
            )
            .await?
        }
        false => found,
    };
    log::info!(
        "service connected channel={} file={} url={}",
        found.channel,
        found.file.display(),
        found.service.endpoint.url
    );
    let version = found.service.version.clone().unwrap_or_default();
    if let Some(warning) = mismatch(&found.service.endpoint, &version, options) {
        log::warn!("{warning}");
    }
    let pid = found.service.registration.pid;
    Ok(Connection {
        endpoint: found.service.endpoint,
        version,
        source: Source::Service {
            channel: found.channel,
            file: found.file,
            pid,
        },
        warning: None,
    })
}

/// Rediscovers the registered service after disconnecting, starting one quietly if necessary.
pub async fn reconnect(
    transport: Arc<dyn Transport>,
    paths: &Paths,
    env: &Env,
) -> Result<discover::Found, Error> {
    match discover::discover_with(
        transport.as_ref(),
        paths,
        env.channel.as_deref(),
        &discover::Owner::new(env.server()),
    )
    .await
    {
        Ok(found) => Ok(found),
        Err(missing) => {
            let channel = Channels::from_vars(|name| match name {
                "MCODE_CHANNEL" => env.channel.clone().map(Into::into),
                _ => None,
            })
            .channel;
            let config = ServiceConfig::new(paths, &channel)
                .read()
                .map_err(Error::config)?;
            let file = registration::Files::new(paths, &channel).file;
            ensure_missing(transport, paths, env, &config, file, None, missing).await
        }
    }
}

// Never start a second service beside one that is starting or unresponsive.
async fn ensure_missing(
    transport: Arc<dyn Transport>,
    paths: &Paths,
    env: &Env,
    config: &service_config::Info,
    file: PathBuf,
    on_start: Option<fn(&ensure::Reason)>,
    missing: discover::Missing,
) -> Result<discover::Found, Error> {
    if missing.pending.is_none()
        && let Some(reason) = missing.reason
    {
        return Err(Error::new(reason));
    }
    run_ensure(
        transport,
        paths,
        env,
        config,
        missing.pending.unwrap_or(file),
        None,
        on_start,
    )
    .await
}

// A development client and its server binary can have different versions. A restart that cannot fix the mismatch
// would restart the service on every launch: never restart through the binary the service already runs, or through
// one that reports the service's version. Try the binary if its version probe times out.
async fn restarts(env: &Env, found: &discover::Found, client_version: &str) -> bool {
    let running = found.service.version.as_deref();
    if running == Some(client_version) {
        return false;
    }
    let server = env.server();
    if discover::runs(&server, found.service.registration.pid) {
        log::info!(
            "background service version={} differs from this client's {client_version}, but it runs {:?}, which a restart would start again; not restarted",
            running.unwrap_or_default(),
            server.program
        );
        return false;
    }
    let binary = discover::binary_version(&server).await;
    if binary.is_some() && binary.as_deref() == running {
        log::info!(
            "background service version={} differs from this client's {client_version}, but {:?} starts the same version; not restarted",
            running.unwrap_or_default(),
            server.program
        );
        return false;
    }
    true
}

// `ensure` on `file` with the service config's environment, requiring `version` of the service registered there.
async fn run_ensure(
    transport: Arc<dyn Transport>,
    paths: &Paths,
    env: &Env,
    config: &service_config::Info,
    file: PathBuf,
    version: Option<String>,
    on_start: Option<fn(&ensure::Reason)>,
) -> Result<discover::Found, Error> {
    let mut ensure_options = ensure::Options::new(file, paths.state.clone(), &env.server());
    ensure_options.env = service_config::process_env(config.env.as_ref())
        .unwrap_or_default()
        .into_iter()
        .collect();
    ensure_options.version = version;
    let ensured = ensure::ensure(transport, &ensure_options, &mut |reason| {
        if let Some(on_start) = on_start {
            on_start(&reason);
        }
    })
    .await
    .map_err(|error| Error::new(error.0))?;
    Ok(discover::Found {
        channel: discover::channel_of(&ensured.file),
        service: ensured.service,
        file: ensured.file,
    })
}

fn mismatch(endpoint: &Endpoint, version: &str, options: &Options) -> Option<String> {
    (version != options.client_version).then(|| {
        format!(
            "Warning: Server at {} has version {version}; this client is {}. Continuing anyway.",
            endpoint.url, options.client_version
        )
    })
}

async fn server_version(
    transport: Arc<dyn Transport>,
    endpoint: &Endpoint,
) -> Result<String, Error> {
    let client = endpoint
        .client(transport)
        .map_err(|error| connect_error(endpoint, &error))?;
    match tokio::time::timeout(SERVER_TIMEOUT, client.server_info()).await {
        Ok(Ok(info)) => Ok(info.version),
        Ok(Err(error)) => Err(connect_error(endpoint, &error)),
        // The abort signal of the TypeScript client fails the fetch as a transport error.
        Err(_) => Err(Error::new(format!(
            "Could not reach server at {}: The operation timed out.",
            endpoint.url
        ))),
    }
}

fn connect_error(endpoint: &Endpoint, error: &ApiError) -> Error {
    let url = &endpoint.url;
    if error.reason() == "UnauthorizedError" {
        return Error::new(match endpoint.auth {
            None => format!("Server at {url} requires a password; set MCODE_PASSWORD"),
            Some(_) => format!("Server at {url} rejected the password"),
        });
    }
    if let ApiError::Transport(cause) = error {
        return Error::new(format!("Could not reach server at {url}: {cause}"));
    }
    Error::new(format!(
        "Server at {url} did not provide a compatible V2 health response: {error}"
    ))
}

async fn start_standalone(env: &Env) -> Result<Connection, Error> {
    let directory = std::env::current_dir()
        .map_err(|error| Error::new(format!("Failed to read the working directory: {error}")))?;
    let server = standalone::start(&env.server().standalone(), &directory, env.print_logs)
        .await
        .map_err(|error| Error::new(error.0))?;
    Ok(Connection {
        endpoint: server.endpoint.clone(),
        // The child is the TS binary this client runs; its version is not asked for.
        version: String::new(),
        source: Source::Standalone(Arc::new(server)),
        warning: None,
    })
}
