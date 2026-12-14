//! Rust counterpart of the TypeScript module `mcode/packages/server/src/options.ts`.
//! Server option structs: the mini server reads them from CLI args + env.

#![allow(dead_code)]

/// `AppOptions` slice used by the mini server.
#[derive(Debug, Clone, Default)]
pub struct AppOptions {
    pub app_name: Option<String>,
    pub app_version: Option<String>,
    pub app_channel: Option<String>,
}

/// `HttpListenerOptions`.
#[derive(Debug, Clone, Default)]
pub struct HttpListenerOptions {
    pub hostname: Option<String>,
    /// Explicit port; 0 or None = auto-scan from 4096 upward (process.rs).
    pub port: Option<u16>,
    /// Basic-auth password (`mcode:<password>`). None = unauthenticated.
    pub password: Option<String>,
    /// Extra allowed CORS origins (see cors.rs).
    pub cors: Vec<String>,
}

/// `ServerOptions` = AppOptions + listener options + runtime knobs.
#[derive(Debug, Clone, Default)]
pub struct ServerOptions {
    pub app: AppOptions,
    pub listener: HttpListenerOptions,
    pub events_persist: Option<bool>,
    pub fs_filewatcher: Option<bool>,
    pub config_directory: Option<String>,
}

/// `EmbeddedRoutesOptions` — routes without a listener.
#[derive(Debug, Clone, Default)]
pub struct EmbeddedRoutesOptions {
    pub database: Option<String>,
    pub events_persist: Option<bool>,
    pub fs_filewatcher: Option<bool>,
    pub fs_fff: Option<String>,
    pub config_directory: Option<String>,
}

impl ServerOptions {
    /// Resolve from CLI args + environment (the mini server's `start` path):
    ///   --port N, --hostname H, --password P, MCODE_PASSWORD,
    ///   --cors origin (repeatable), --config-dir D.
    pub fn from_cli_and_env(args: &[String]) -> ServerOptions {
        let mut opts = ServerOptions::default();
        let mut i = 0;
        while i < args.len() {
            let a = args[i].as_str();
            let take = |opts: &mut ServerOptions, i: &mut usize, key: &str| -> Option<String> {
                if a == key {
                    *i += 1;
                    return args.get(*i).cloned();
                }
                if let Some(rest) = a.strip_prefix(&format!("{}=", key)) {
                    return Some(rest.to_string());
                }
                None
            };
            if let Some(v) = take(&mut opts, &mut i, "--port") {
                opts.listener.port = v.parse().ok();
            } else if let Some(v) = take(&mut opts, &mut i, "--hostname") {
                opts.listener.hostname = Some(v);
            } else if let Some(v) = take(&mut opts, &mut i, "--password") {
                opts.listener.password = Some(v);
            } else if let Some(v) = take(&mut opts, &mut i, "--config-dir") {
                opts.config_directory = Some(v);
            } else if a == "--cors" {
                if let Some(v) = args.get(i + 1) {
                    opts.listener.cors.push(v.clone());
                }
            }
            i += 1;
        }
        if opts.listener.password.is_none() {
            if let Ok(p) = std::env::var("MCODE_PASSWORD") {
                if !p.is_empty() {
                    opts.listener.password = Some(p);
                }
            }
        }
        if opts.app.app_version.is_none() {
            opts.app.app_version = Some(crate::VERSION.to_string());
        }
        opts
    }
}
