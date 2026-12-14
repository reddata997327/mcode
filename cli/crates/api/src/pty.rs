//! Persistent PTY control messages are text; output is binary. Interaction frames start with a type byte (0 claims
//! control, 1 sends input), big-endian `u16` columns and rows, then input bytes.

use serde_json::Value;
use url::Url;

use crate::client::Client;
use crate::error::Error;
use crate::generated::{ExperimentalPersistentPtyConnectTokenInput, PtyID};
use crate::ws;
pub use crate::ws::{BoxFuture, Incoming, QUEUE, Tungstenite};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Controller,
    Observer,
}

/// The fields of each server message that clients read; the server may send more.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Attached {
        input_protocol: Option<f64>,
        size: Size,
        role: Option<Role>,
    },
    ReplayComplete,
    Resized {
        size: Size,
        /// Base64 of the screen at the new size.
        checkpoint: String,
    },
    /// `None` when the field is absent, `Some(None)` when it is `null`.
    ControllerChanged {
        attachment_id: Option<Option<String>>,
    },
    Exited {
        exit_code: Option<Option<f64>>,
    },
    TitleChanged {
        title: String,
    },
    ForegroundProcessChanged {
        process: Option<String>,
    },
}

/// Decodes a text message; `None` for malformed JSON, a missing or mistyped field, or an unknown type. A lone
/// surrogate escape reads as U+FFFD (deviation A01-lone-surrogate-escapes).
pub fn decode(text: &str) -> Option<Message> {
    let value: Value = serde_json::from_str(text).ok().or_else(|| {
        serde_json::from_slice(&mcode_api_types::de::well_formed(text.as_bytes())?).ok()
    })?;
    let field = |name: &str| value.get(name);
    let optional = |name: &str| match field(name) {
        None => Some(None),
        Some(value) => Some(Some(value)),
    };
    let nullable_string = |value: &Value| match value {
        Value::Null => Some(None),
        Value::String(text) => Some(Some(text.clone())),
        _ => None,
    };
    let message = match field("type")?.as_str()? {
        "attached" => Message::Attached {
            input_protocol: match optional("inputProtocol")? {
                None => None,
                Some(number) => Some(number.as_f64()?),
            },
            size: size(field("info")?.get("size")?).filter(|_| {
                let cell = |name| value["info"]["size"][name].as_f64();
                [cell("cols"), cell("rows")]
                    .into_iter()
                    .all(|cell| cell.is_some_and(positive_int))
            })?,
            role: match optional("role")? {
                None => None,
                Some(role) => Some(match role.as_str()? {
                    "controller" => Role::Controller,
                    "observer" => Role::Observer,
                    _ => return None,
                }),
            },
        },
        "replay_complete" => Message::ReplayComplete,
        "resized" => Message::Resized {
            size: size(&value)?,
            checkpoint: field("checkpoint")?.as_str()?.to_owned(),
        },
        "controller_changed" => Message::ControllerChanged {
            attachment_id: match optional("attachmentID")? {
                None => None,
                Some(value) => Some(nullable_string(value)?),
            },
        },
        "exited" => Message::Exited {
            exit_code: match optional("exitCode")? {
                None => None,
                Some(Value::Null) => Some(None),
                Some(value) => Some(Some(value.as_f64()?)),
            },
        },
        "title_changed" => Message::TitleChanged {
            title: field("title")?.as_str()?.to_owned(),
        },
        "foreground_process_changed" => Message::ForegroundProcessChanged {
            process: nullable_string(field("process")?)?,
        },
        _ => return None,
    };
    Some(message)
}

/// `PositiveInt`: a safe integer above 0.
fn positive_int(number: f64) -> bool {
    (1.0..=9_007_199_254_740_991.0).contains(&number) && number.fract() == 0.0
}

/// `{cols, rows}` as JSON numbers. A size beyond `u16` saturates.
fn size(value: &Value) -> Option<Size> {
    let cell = |name: &str| value.get(name)?.as_f64().map(|number| number as u16);
    Some(Size {
        cols: cell("cols")?,
        rows: cell("rows")?,
    })
}

/// An interaction frame: size only without `data`, an input frame with it (even when empty).
pub fn frame(size: Size, data: Option<&[u8]>) -> Vec<u8> {
    let mut frame = Vec::with_capacity(5 + data.map_or(0, <[u8]>::len));
    frame.push(u8::from(data.is_some()));
    frame.extend(size.cols.to_be_bytes());
    frame.extend(size.rows.to_be_bytes());
    frame.extend(data.unwrap_or_default());
    frame
}

/// An open socket of binary frames.
pub type Socket = ws::Socket<Vec<u8>>;

/// Opens sockets: [`Tungstenite`] on the network.
pub trait Connector: Send + Sync {
    fn open(&self, url: Url) -> BoxFuture<Result<Socket, String>>;
}

impl<F> Connector for F
where
    F: Fn(Url) -> Result<Socket, String> + Send + Sync,
{
    fn open(&self, url: Url) -> BoxFuture<Result<Socket, String>> {
        let result = self(url);
        Box::pin(async move { result })
    }
}

impl Connector for Tungstenite {
    fn open(&self, url: Url) -> BoxFuture<Result<Socket, String>> {
        Box::pin(ws::open(url, Vec::new()))
    }
}

/// `createPersistentPtyClient(...).connect`'s input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectInput {
    pub pty_id: PtyID,
    /// The output offset to replay from.
    pub cursor: i64,
    pub attachment_id: String,
    pub takeover: bool,
}

/// Asks for a connect ticket, then opens the socket. Returns the URL it opened, too.
pub async fn connect(
    client: &Client,
    connector: &dyn Connector,
    input: &ConnectInput,
) -> Result<(Url, Socket), Error> {
    let token = client
        .experimental_persistent_pty_connect_token(&ExperimentalPersistentPtyConnectTokenInput {
            pty_id: input.pty_id.clone(),
            x_mcode_ticket: Some("1".to_owned()),
        })
        .await?;
    let url = client
        .transport()
        .route(url(client.base_url(), input, &token.ticket)?);
    let socket = connector
        .open(url.clone())
        .await
        .map_err(Error::Transport)?;
    Ok((url, socket))
}

/// The socket URL, with the query in the TypeScript client's order. The base URL's own query is dropped, as
/// `new URL(path, base)` drops it.
pub fn url(base: &Url, input: &ConnectInput, ticket: &str) -> Result<Url, Error> {
    let path = format!(
        "api/experimental/persistent-pty/{}/connect",
        crate::client::path_param(&input.pty_id)?
    );
    let cursor = input.cursor.to_string();
    let mut base = base.clone();
    base.set_query(None);
    Ok(ws::ticket_url(
        &base,
        &path,
        ticket,
        &[
            ("cursor", &cursor),
            ("attachment_id", &input.attachment_id),
            ("takeover", if input.takeover { "true" } else { "false" }),
            ("input_protocol", "1"),
        ],
    ))
}
