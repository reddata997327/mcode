//! The native XAMPP toolset on the client side: slash commands that call the server's `/api/xampp/*`
//! routes, so the operator can inspect stacks, build, and drive the Apache / MariaDB / ProFTPD
//! services whether or not the agent is running.
//!
//! The commands are thin: turn the typed line into the tool's argument object, POST it to
//! `/api/xampp/tool`, and show the returned JSON in a scrollable dialog. The panel reads the
//! readiness report, the stack list and the service status.

use mcode_api::client::{Body, Call};
use mcode_api::error::Error;
use mcode_ui::dialog::{FooterAction, FooterProps, layout};

use crate::prelude::*;

/// Installs the XAMPP slash commands: `/xampp`, `/xampp-doctor`, `/xampp-stacks`, `/xampp-plan`,
/// `/xampp-build`, `/xampp-status`, `/xampp-start`, `/xampp-stop`, `/xampp-restart`, `/xampp-logs`,
/// `/xampp-http`, `/xampp-sql`, `/xampp-config`.
pub fn install(tui: &Rc<Tui>) {
    let command = |id: &'static str, title: &'static str, run: fn(&Tui, Option<&str>)| {
        TuiCommand::new(
            id,
            bind!(tui, |tui, input: Option<&str>, _| run(&tui, input)),
        )
        .bind(Bind::Off)
        .title(title)
        .group("XAMPP")
    };
    let commands = vec![
        command("xampp.panel", "XAMPP panel", panel)
            .palette()
            .slash("xampp"),
        command("xampp.doctor", "XAMPP readiness report", |tui, _| {
            invoke(tui, "xampp_doctor", Ok(json!({})))
        })
        .palette()
        .slash("xampp-doctor"),
        command("xampp.stacks", "List XAMPP stacks", |tui, _| {
            invoke(tui, "xampp_stack_list", Ok(json!({})))
        })
        .palette()
        .slash("xampp-stacks"),
        command("xampp.plan", "Plan a stack build", |tui, input| {
            invoke(tui, "xampp_build_plan", stack_args(input))
        })
        .slash("xampp-plan"),
        command(
            "xampp.build",
            "Build a stack (plan, or run with 'run')",
            |tui, input| invoke(tui, "xampp_build", build_args(input)),
        )
        .palette()
        .slash("xampp-build"),
        command("xampp.status", "Service status", |tui, input| {
            invoke(tui, "xampp_service_status", service_args(input))
        })
        .slash("xampp-status"),
        command("xampp.start", "Start a service", |tui, input| {
            invoke(tui, "xampp_service_start", service_args(input))
        })
        .palette()
        .slash("xampp-start"),
        command("xampp.stop", "Stop a service", |tui, input| {
            invoke(tui, "xampp_service_stop", service_args(input))
        })
        .slash("xampp-stop"),
        command("xampp.restart", "Restart a service", |tui, input| {
            invoke(tui, "xampp_service_restart", service_args(input))
        })
        .slash("xampp-restart"),
        command("xampp.logs", "Tail a service log", |tui, input| {
            invoke(tui, "xampp_logs_read", logs_args(input))
        })
        .slash("xampp-logs"),
        command("xampp.http", "Probe the local web server", |tui, input| {
            invoke(tui, "xampp_http_probe", http_args(input))
        })
        .slash("xampp-http"),
        command("xampp.sql", "Run one SQL statement", |tui, input| {
            invoke(tui, "xampp_db_query", sql_args(input))
        })
        .slash("xampp-sql"),
        command(
            "xampp.config",
            "Read a file inside the install",
            |tui, input| invoke(tui, "xampp_config_read", config_args(input)),
        )
        .slash("xampp-config"),
    ];
    tui.keymap.install(
        "xampp",
        [
            KeymapLayer::global(commands),
            KeymapLayer::global(Vec::new()).bindings([
                "xampp.panel",
                "xampp.doctor",
                "xampp.stacks",
                "xampp.plan",
                "xampp.build",
                "xampp.status",
                "xampp.start",
                "xampp.stop",
                "xampp.restart",
                "xampp.logs",
                "xampp.http",
                "xampp.sql",
                "xampp.config",
            ]),
        ],
    );
}

// ------------------------------------------------------------------------------------------------- the calls

fn call(method: &'static str, path: &'static str, body: Option<Value>) -> Call {
    Call {
        method,
        path: path.to_string(),
        query: Vec::new(),
        headers: Vec::new(),
        body: body.map(Body::Json),
        success_status: 200,
        declared_statuses: &[200],
    }
}

/// Runs one tool and shows its result.
fn invoke(tui: &Tui, tool: &'static str, args: Result<Value, String>) {
    let args = match args {
        Ok(args) => args,
        Err(usage) => {
            tui.toasts.error(usage);
            return;
        }
    };
    let body = json!({ "name": tool, "args": args });
    let client = tui.data.client().clone();
    tui.request(
        async move {
            client
                .reply(call("POST", "/api/xampp/tool", Some(body)))
                .await
        },
        move |tui, reply: Value| show(tui, tool, &reply),
    );
}

fn show(tui: &Tui, tool: &str, reply: &Value) {
    if !reply.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        let error = reply
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("the tool failed");
        tui.toasts.error(format!("{tool}: {error}"));
        return;
    }
    let text = reply
        .get("result")
        .map(|result| serde_json::to_string_pretty(result).unwrap_or_default())
        .unwrap_or_default();
    text_dialog(tui, tool.to_string(), text, "xampp-result");
}

/// The panel: readiness summary, the stack products, and the three services.
fn panel(tui: &Tui, _input: Option<&str>) {
    let client = tui.data.client().clone();
    tui.request(
        async move {
            let doctor = client
                .reply(call(
                    "POST",
                    "/api/xampp/tool",
                    Some(json!({ "name": "xampp_doctor", "args": {} })),
                ))
                .await?;
            let stacks = client
                .reply(call(
                    "POST",
                    "/api/xampp/tool",
                    Some(json!({ "name": "xampp_stack_list", "args": {} })),
                ))
                .await?;
            let services = client
                .reply(call(
                    "POST",
                    "/api/xampp/tool",
                    Some(json!({ "name": "xampp_service_status", "args": {} })),
                ))
                .await?;
            Ok::<_, Error>((doctor, stacks, services))
        },
        |tui, (doctor, stacks, services)| {
            let mut lines = Vec::new();
            let result = |reply: &Value| reply.get("result").cloned().unwrap_or(Value::Null);
            let doctor = result(&doctor);
            let install = doctor
                .get("install_dir")
                .and_then(Value::as_str)
                .unwrap_or("/opt/lampp");
            let ready = doctor.get("ok").and_then(Value::as_bool).unwrap_or(false);
            lines.push(format!(
                "Install: {install} — {}",
                if ready {
                    "ready"
                } else {
                    "not ready (see /xampp-doctor)"
                }
            ));
            let failed = doctor
                .get("summary")
                .and_then(|summary| summary.get("failed"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            lines.push(format!("Readiness: {failed} failing checks"));

            let stacks = result(&stacks);
            let count = stacks.get("count").and_then(Value::as_u64).unwrap_or(0);
            lines.push(format!("Stacks: {count}"));
            if let Some(items) = stacks.get("stacks").and_then(Value::as_array) {
                for stack in items {
                    let field = |key: &str| stack.get(key).and_then(Value::as_str).unwrap_or("?");
                    match stack.get("version").and_then(Value::as_str) {
                        Some(version) => lines.push(format!(
                            "  {} — php{} {version} (rev {})",
                            field("stack"),
                            field("php"),
                            field("revision")
                        )),
                        None => lines.push(format!(
                            "  {} — {}",
                            field("stack"),
                            stack
                                .get("error")
                                .and_then(Value::as_str)
                                .unwrap_or("unavailable")
                        )),
                    }
                }
            }

            let services = result(&services);
            lines.push(String::new());
            lines.push("Services:".to_string());
            if let Some(items) = services.get("services").and_then(Value::as_array) {
                for service in items {
                    let name = service
                        .get("service")
                        .and_then(Value::as_str)
                        .unwrap_or("?");
                    let running = service
                        .get("running")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let pid = service.get("pid").and_then(Value::as_u64).unwrap_or(0);
                    lines.push(format!(
                        "  {name}: {}",
                        if running {
                            format!("running (pid {pid})")
                        } else {
                            "stopped".to_string()
                        }
                    ));
                }
            } else {
                lines.push("  (service status unavailable)".to_string());
            }
            text_dialog(tui, "XAMPP".to_string(), lines.join("\n"), "xampp-panel");
        },
    );
}

// --------------------------------------------------------------------------------------------- the arguments

/// `word` at `index` of the typed line.
fn word(input: Option<&str>, index: usize) -> Option<String> {
    input?.split_whitespace().nth(index).map(str::to_string)
}

fn service_args(input: Option<&str>) -> Result<Value, String> {
    match word(input, 0) {
        Some(service) => Ok(json!({ "service": service })),
        None => Ok(json!({ "service": "all" })),
    }
}

fn stack_args(input: Option<&str>) -> Result<Value, String> {
    match word(input, 0) {
        Some(stack) => Ok(json!({ "stack": stack })),
        None => Ok(json!({})),
    }
}

fn build_args(input: Option<&str>) -> Result<Value, String> {
    let stack = word(input, 0).ok_or("usage: /xampp-build <stack> [run]")?;
    let simulate = word(input, 1).as_deref() != Some("run");
    Ok(json!({ "stack": stack, "simulate": simulate }))
}

fn logs_args(input: Option<&str>) -> Result<Value, String> {
    let service = word(input, 0).ok_or("usage: /xampp-logs <apache|mysql|proftpd> [lines]")?;
    match word(input, 1) {
        Some(lines) => {
            let lines: u64 = lines
                .parse()
                .map_err(|_| "usage: /xampp-logs <service> [lines] (lines is a number)")?;
            Ok(json!({ "service": service, "lines": lines }))
        }
        None => Ok(json!({ "service": service })),
    }
}

fn http_args(input: Option<&str>) -> Result<Value, String> {
    let mut args = serde_json::Map::new();
    if let Some(host) = word(input, 0) {
        args.insert("host".into(), Value::String(host));
    }
    if let Some(port) = word(input, 1) {
        let port: u64 = port
            .parse()
            .map_err(|_| "usage: /xampp-http [host] [port] [path] (port is a number)")?;
        args.insert("port".into(), Value::from(port));
    }
    if let Some(path) = word(input, 2) {
        args.insert("path".into(), Value::String(path));
    }
    Ok(Value::Object(args))
}

fn sql_args(input: Option<&str>) -> Result<Value, String> {
    let sql = input.map(str::trim).filter(|sql| !sql.is_empty());
    let sql = sql.ok_or("usage: /xampp-sql <SQL>")?;
    Ok(json!({ "sql": sql }))
}

fn config_args(input: Option<&str>) -> Result<Value, String> {
    let path = word(input, 0).ok_or("usage: /xampp-config <path inside the install>")?;
    Ok(json!({ "path": path }))
}

// ------------------------------------------------------------------------------------------------ the dialog

/// Shows `body` in a scrollable, wrapped text dialog.
fn text_dialog(tui: &Tui, title: String, body: String, key: &'static str) {
    let weak = tui.weak();
    tui.dialogs.replace(
        move |cx| {
            let theme = cx.theme.page();
            cx.dialogs.set_centered(true);
            let app = &cx.app;
            let (_, height) = app.size();
            let max_height = (i32::from(height) * 7 / 10 - 2).max(6);

            let text = Text::new(app, body.clone())
                .fg(theme.text.base)
                .wrap(WrapMode::Word);
            let scroll = cx.scroll_box().scrollbars(true).max_height(max_height);
            scroll.content_view().min_height(0);
            scroll.add(&text);
            cx.keep_scroll(&scroll);

            let _ = &weak;
            let dialogs = cx.dialogs.clone();
            let close = move || dialogs.clear();
            let mut ok = FooterAction::new("close").key("enter");
            ok.on_trigger = Some(Rc::new(close.clone()));
            let commands = vec![
                TuiCommand::inline("return", {
                    let close = close.clone();
                    move |_, _| close()
                })
                .title("Close")
                .group("Dialog"),
            ];
            cx.layer(KeymapLayer::new(commands));

            layout(
                cx,
                &header(cx, HeaderProps::new(title.clone())),
                &scroll,
                Some(FooterProps {
                    primary: vec![ok],
                    ..FooterProps::default()
                }),
            )
        },
        None,
        DialogOptions::new(DialogSize::Large).key(key),
    );
    tui.dialogs.set_centered(true);
}
