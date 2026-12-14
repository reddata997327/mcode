use std::sync::Arc;

use mcode_api::client::Client;
use mcode_api::generated::{FileListInput, LocationGetInput, LocationQueryInput, SessionID};
use mcode_api::transport::Reqwest;
use mcode_local::channel::Channels;
use mcode_local::cli_config::{CliConfig, Resolved};
use mcode_local::paths::{self, Paths};
use mcode_service::connect::{self, Env, Options, Source};
use mcode_tui::plugins::host::External;
use mcode_tui::{Args, Deps, Launch, Route, app::Roots};
use mcode_util::{err, error};

use super::Context;
use crate::args::RootArgs;
use crate::help;
use crate::output::Exit;

pub fn run(context: &Context, args: &RootArgs) -> error::Result<()> {
    // TS changes directory only for an explicit one.
    let directory = match &args.directory {
        // `mcode login` reads as a mistyped command more often than a directory, so answer with help, not ENOENT.
        Some(directory) if !std::path::Path::new(directory).is_dir() => {
            return not_a_directory(directory);
        }
        Some(directory) => paths::enter(std::path::Path::new(directory))?,
        None => paths::current_dir()?,
    };
    let paths = Paths::from_env()?;
    crate::panic::install();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .thread_name("mcode-tui")
        .build()?;
    let transport = Arc::new(Reqwest::default());
    let env = Env::from_env();
    let connection = runtime.block_on(connect::resolve(
        transport.clone(),
        &paths,
        &env,
        &Options {
            server: context.server.server.clone(),
            standalone: context.server.standalone,
            client_version: crate::help::VERSION.to_owned(),
            standalone_fallback: false,
            replace: true,
            on_start: Some(|reason| match reason {
                connect::Reason::Missing => {
                    log::info!("background service starting reason=missing");
                    eprintln!("Starting background server...");
                }
                connect::Reason::VersionMismatch { previous } => {
                    log::info!(
                        "background service starting reason=version-mismatch previousVersion={}",
                        previous.as_deref().unwrap_or_default()
                    );
                    eprintln!("Restarting background server (version mismatch)...");
                }
            }),
        },
    ))?;
    // A managed service's client follows the service when it restarts on a new port or password.
    let client = mcode_service::follow::client(transport, &connection, &paths, &env)?;
    // A `--session` ID the server does not know becomes the ID of the session the first prompt creates.
    let session = match &args.session {
        Some(id) => {
            let id = SessionID(id.clone());
            let found = runtime
                .block_on(mcode_store::target::find_session(&client, &id))
                .map_err(|error| err!(error.error_message()))?;
            Some((id, found.is_some()))
        }
        None => None,
    };
    let info = CliConfig::new(&paths).get().unwrap_or_else(|error| {
        log::warn!("failed to read cli.json: {error}");
        Default::default()
    });
    let config = Resolved::new(info, |name| std::env::var(name).ok());
    // As TS `run` does, after the session lookup and the config read.
    let location = runtime.block_on(server_directory(&client, &directory.to_string_lossy()))?;
    let route = match &session {
        Some((id, true)) => Route::Session { id: id.clone() },
        _ => std::env::var("MCODE_ROUTE")
            .ok()
            .and_then(|value| mcode_tui::features::startup::env_route(&value))
            .unwrap_or(Route::Home),
    };
    // Managed and standalone servers run here; an explicit `--server` may be on another machine.
    let local = context.server.server.is_none();
    let tui_args = Args {
        version: crate::help::VERSION.to_owned(),
        prompt: args.prompt.clone(),
        new_session_id: session
            .as_ref()
            .and_then(|(id, found)| (!found).then(|| id.clone())),
        local,
        managed: matches!(connection.source, Source::Service { .. }),
        server_executable: connection.executable(),
        auto: args.permissions.auto(),
        environment: local.then(mcode_store::environment::session_environment),
        no_plugins: args.no_plugins,
        ..Args::default()
    };
    let plugins = External {
        config_dir: paths.config.clone(),
        cwd: directory.clone(),
    };
    // The TUI's tasks run on this runtime: `App::runtime` uses the multi-threaded runtime it starts in.
    let _guard = runtime.enter();
    mcode_tui::run(Launch {
        deps: Deps {
            client,
            directory: location,
            config,
            roots: Some(Roots {
                paths,
                storage_channel: Channels::from_env().storage,
            }),
            route,
            // With `--session` too, TS opens that session, then the continued one replaces it.
            continue_: args.continue_,
            events: true,
            builtins: vec![
                mcode_mermaid::plugin().into(),
                mcode_latex::plugin().into(),
            ],
        },
        args: tui_args,
        keep: Box::new(connection),
        plugins: Some(plugins),
    })?;
    Ok(())
}

/// TS fails with `CliError.ShowHelp`: the root help on stdout, the error on stderr, and exit 1.
fn not_a_directory(directory: &str) -> error::Result<()> {
    help::show(&[&crate::args::ROOT])?;
    let errors = [format!("No directory or command named \"{directory}\"")];
    eprint!(
        "{}",
        help::error_output(&errors, help::colors(), help::stderr_colors())
    );
    Err(Exit(1).into())
}

/// A remote server may not see the client's working directory; fall back to the server's directory.
async fn server_directory(client: &Client, directory: &str) -> error::Result<String> {
    let location = Some(LocationQueryInput {
        directory: Some(directory.to_owned()),
    });
    if let Ok(listed) = client
        .file_list(&FileListInput {
            location,
            path: None,
        })
        .await
    {
        return Ok(listed.location.directory.0);
    }
    let info = client
        .location_get(&LocationGetInput { location: None })
        .await
        .map_err(|error| err!(error.error_message()))?;
    Ok(info.directory.0)
}
