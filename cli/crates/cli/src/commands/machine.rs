//! `machine add`, `machine list` and `machine remove`: remote machines through the experimental API of `--server`
//! or the background service. Every failure prints one line to stderr and exits 1, as TS's `reportMachineError`.
//! `machine update` runs in the TypeScript CLI.

use std::io::IsTerminal;

use mcode_api::client::Client;
use mcode_api::error::Error as ApiError;
use mcode_api::generated::{
    ConflictError, ExperimentalMachineAddInput, ExperimentalMachineRemoveInput, ForbiddenError,
    InvalidRequestError, MachineInfo, MachineInvite, MachineInviteReachItem, MachineNotFoundError,
    MachineReach, MachineRefusal, MachineStatus, MachineTransport, tag,
};
use mcode_service::delegate;
use mcode_util::time::{Zone, now_ms};
use mcode_util::{bail, error};
use serde::Deserialize;

use super::Context;
use super::client::{Connected, block_on, connect};
use super::pair::{is_loopback, server_urls};
use super::service::Local;
use super::stats::js_round;
use crate::args::{MachineArgs, MachineCommand};
use crate::output::{Exit, print};

/// `MACHINE_LINK_PATH`.
const LINK_PATH: &str = "/api/experimental/machine/link";

/// The `machine.add` reply as a server from before `Machine.Invite`'s `reach` also sends it.
#[derive(Deserialize)]
struct Added {
    data: AddedInvite,
}

#[derive(Deserialize)]
struct AddedInvite {
    name: String,
    join: String,
    expires: i64,
    reach: Option<Vec<MachineInviteReachItem>>,
}

pub fn run(context: &Context, args: &MachineArgs) -> error::Result<()> {
    let Some(command) = &args.command else {
        return crate::help::print(&["machine"]);
    };
    if matches!(command, MachineCommand::Update) {
        crate::telemetry::flush();
        return Err(delegate::forward().into());
    }
    let name = match command {
        MachineCommand::Add(add) => Some(add.name.as_str()),
        MachineCommand::Remove(remove) => Some(remove.name.as_str()),
        MachineCommand::List | MachineCommand::Update => None,
    };
    let Err(error) = block_on(machine(context, command)).and_then(|result| result) else {
        return Ok(());
    };
    eprintln!("{}", message(&error, name));
    Err(Exit(1).into())
}

async fn machine(context: &Context, command: &MachineCommand) -> error::Result<()> {
    let connected = client(context).await?;
    let client = &connected.client;
    match command {
        MachineCommand::Add(args) => {
            let reach = reach(&server_urls(client, args.url.as_deref()).await?);
            let input = ExperimentalMachineAddInput {
                name: args.name.clone(),
                reach: reach.clone(),
                replace: args.replace.then_some(true),
            };
            let added: Added = client
                .json(Client::experimental_machine_add_call(&input)?)
                .await?;
            let invite = MachineInvite {
                name: added.data.name,
                join: added.data.join,
                expires: added.data.expires,
                // A server from before this field existed returns none; show what was sent.
                reach: added.data.reach.unwrap_or_else(|| {
                    reach.into_iter().map(MachineInviteReachItem::Url).collect()
                }),
            };
            print(&add_text(
                &invite,
                std::io::stdout().is_terminal(),
                now_ms(),
                Zone::Local,
            ))
        }
        MachineCommand::List => print(&format!(
            "{}\n",
            list_text(&client.experimental_machine_list().await?)
        )),
        MachineCommand::Remove(args) => {
            client
                .experimental_machine_remove(&ExperimentalMachineRemoveInput {
                    name: args.name.clone(),
                })
                .await?;
            print(&format!("Removed machine {}.\n", args.name))
        }
        MachineCommand::Update => unreachable!("machine update runs in the TypeScript CLI"),
    }
}

/// `ensureMachineClient`: the `--server` given, else the background service, started if needed.
async fn client(context: &Context) -> error::Result<Connected> {
    if context.server.standalone {
        bail!(
            "--standalone starts a server for this command only; a machine needs one that keeps running."
        );
    }
    if context.server.server.is_none() && Local::from_env()?.config().read()?.disabled == Some(true)
    {
        bail!(
            "Managing machines requires the background service; run `mcode service unset disabled` first."
        );
    }
    connect(context).await
}

/// `machineReach`: each server URL's link address over ws(s), reachable ones first, loopback ones last, once each.
fn reach(urls: &[String]) -> Vec<MachineReach> {
    let parsed: Vec<(String, bool)> = urls
        .iter()
        .filter_map(|raw| {
            let mut url =
                mcode_api::js::join_url(&mcode_api::js::parse_url(raw).ok()?, LINK_PATH)
                    .ok()?;
            // As `url.protocol = ...`, a scheme the URL cannot take leaves it as it was.
            let _ = url.set_scheme(if url.scheme() == "https" { "wss" } else { "ws" });
            let loopback = is_loopback(url.host_str().unwrap_or(""));
            Some((String::from(url), loopback))
        })
        .collect();
    let ordered = parsed
        .iter()
        .filter(|entry| !entry.1)
        .chain(parsed.iter().filter(|entry| entry.1));
    let mut seen: Vec<&str> = Vec::new();
    for (href, _) in ordered {
        if !seen.contains(&href.as_str()) {
            seen.push(href);
        }
    }
    seen.into_iter()
        .map(|url| MachineReach {
            r#type: tag::Url,
            url: url.into(),
        })
        .collect()
}

/// `formatMachineAdd`: only the join string when stdout is not a terminal.
fn add_text(invite: &MachineInvite, tty: bool, now: i64, zone: Zone) -> String {
    if !tty {
        return format!("{}\n", invite.join);
    }
    let addresses = match invite.reach.is_empty() {
        true => vec!["  (none)".to_string()],
        false => invite
            .reach
            .iter()
            .map(|entry| format!("  {}", address(entry)))
            .collect(),
    };
    let reachable = |entry: &MachineInviteReachItem| match entry {
        MachineInviteReachItem::Url(entry) => mcode_api::js::parse_url(&entry.url)
            .is_ok_and(|url| !is_loopback(url.host_str().unwrap_or(""))),
        _ => false,
    };
    let access = if invite
        .reach
        .iter()
        .any(|entry| matches!(entry, MachineInviteReachItem::Iroh(_)))
    {
        "Works from any network."
    } else if invite.reach.iter().any(reachable) {
        "Works from computers that can reach one of these addresses."
    } else {
        "Only works on this computer. Pass --url with an address other computers can reach."
    };
    let lines = [
        format!("Machine: {}", invite.name),
        expiry(invite.expires, now, zone),
        String::new(),
        invite.join.clone(),
        String::new(),
        access.into(),
        "Addresses:".into(),
    ];
    lines
        .into_iter()
        .chain(addresses)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// `entry.type === "iroh" ? "iroh" : entry.url`.
fn address(entry: &MachineInviteReachItem) -> &str {
    match entry {
        MachineInviteReachItem::Url(entry) => &entry.url,
        MachineInviteReachItem::Iroh(_) => "iroh",
        MachineInviteReachItem::Unknown(value) => value
            .get("url")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("undefined"),
    }
}

fn expiry(expires: i64, now: i64, zone: Zone) -> String {
    let minutes = js_round((expires - now).max(0) as f64 / 60_000.0) as i64;
    let at = zone
        .at(expires)
        .map(|date| date.two_digit_time())
        .unwrap_or_default();
    match minutes {
        0 => format!("Expires in less than a minute (at {at})."),
        1 => format!("Expires in 1 minute (at {at})."),
        _ => format!("Expires in {minutes} minutes (at {at})."),
    }
}

/// `formatMachineList`: name, status, then platform and how an online machine connects, or why it is incompatible.
fn list_text(machines: &[MachineInfo]) -> String {
    let Some(name_width) = machines.iter().map(|machine| machine.id.len()).max() else {
        return "No machines added.".into();
    };
    let status_width = machines
        .iter()
        .map(|machine| machine.status.tag().len())
        .max()
        .unwrap_or(0);
    machines
        .iter()
        .map(|machine| {
            let (id, status) = (&machine.id, machine.status.tag());
            match details(&machine.status) {
                None => format!("{id:name_width$}  {status}"),
                Some(details) => format!("{id:name_width$}  {status:status_width$}  {details}"),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `formatMachineDetails`.
fn details(status: &MachineStatus) -> Option<String> {
    match status {
        MachineStatus::Online(online) => {
            let carrier = online.connection.as_ref().map(|connection| {
                let route = match connection {
                    MachineTransport::Iroh(iroh) => iroh.route.as_ref(),
                    _ => None,
                };
                let path = route.map(|route| route.path.as_str().to_string());
                let rtt = route.map(|route| format!("{}ms", js_round(route.rtt) as i64));
                [Some(connection.tag().to_string()), path, rtt].into_iter().flatten().collect::<Vec<_>>().join(" ")
            });
            let platform = Some(format!("{}/{}", online.os, online.arch));
            let version =
                online.version.as_deref().filter(|version| !version.is_empty()).map(|version| format!("v{version}"));
            Some([platform, version, carrier].into_iter().flatten().collect::<Vec<_>>().join("  "))
        }
        MachineStatus::Incompatible(incompatible) => match &incompatible.reason {
            MachineRefusal::ProtocolMismatch(reason) => Some(format!(
                "worker speaks protocol {}, this server needs {}; {}",
                reason.worker,
                reason.server,
                if reason.worker < reason.server {
                    "update mcode-worker on that machine"
                } else {
                    "update Mcode on this server"
                }
            )),
            MachineRefusal::ProtocolError(_) => Some(
                "worker sent a first message this server can't read; update mcode-worker on that machine".into(),
            ),
            MachineRefusal::Unknown(_) => None,
        },
        _ => None,
    }
}

/// `formatMachineError`: the server's refusals with what to do about them, else the error's message.
fn message(error: &error::Error, name: Option<&str>) -> String {
    let Some(api) = error.downcast_ref::<ApiError>() else {
        return error.to_string();
    };
    let Some(declared) = api.declared() else {
        return api.error_message();
    };
    let quote = |text: &str| serde_json::to_string(text).unwrap_or_default();
    if declared.is::<ForbiddenError>() {
        return "Machines are experimental and disabled on this server. Turn them on with MCODE_FLAGS=machines or experimental.machines: true in your config.".into();
    }
    if declared
        .decode::<InvalidRequestError>()
        .is_ok_and(|invalid| invalid.kind.as_deref() == Some("invalid_name"))
    {
        let label = name.map_or_else(|| "That name".to_string(), quote);
        return format!(
            "{label} is not a valid machine name. Use lowercase letters, digits, and hyphens, starting with a letter, 2 to 63 characters, and not \"local\"."
        );
    }
    if let Ok(missing) = declared.decode::<MachineNotFoundError>() {
        return format!(
            "No machine named {}.",
            quote(name.unwrap_or(&missing.machine))
        );
    }
    if let Ok(conflict) = declared.decode::<ConflictError>() {
        let label = name.or(conflict.resource.as_deref()).map_or_else(
            || "This machine".to_string(),
            |target| format!("Machine {}", quote(target)),
        );
        return format!(
            "{label} is already paired. Pass --replace to issue a new join string; once the new computer joins, the computer currently paired stops being able to connect."
        );
    }
    api.error_message()
}
