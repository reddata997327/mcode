//! Serves MCP tools to the Mcode server, one JSON-RPC message per WebSocket text frame. [`connect`] reconnects
//! with backoff until the connection closes or drops.

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use futures_util::stream::FuturesUnordered;
use serde_json::{Map, Value, json};
use tokio::sync::oneshot;
use url::Url;

pub use crate::ws::Tungstenite;
use crate::ws::{self, BoxFuture, Incoming};

const SESSION_ID_META_KEY: &str = "ai.mcode/sessionID";
pub const PROTOCOL_VERSION: &str = "2025-11-25";
pub const RECONNECT_MIN: Duration = Duration::from_millis(500);
pub const RECONNECT_MAX: Duration = Duration::from_secs(10);

/// `connectClientMcp`'s options.
#[derive(Clone)]
pub struct Options {
    /// The mcode server's base URL. Its query is kept.
    pub url: Url,
    /// `[a-zA-Z0-9_-]+`. The model sees the tools as `<name>_<tool>`.
    pub name: String,
    /// Sent as `location[directory]`.
    pub directory: Option<String>,
    /// Handshake headers, such as `authorization`.
    pub headers: Vec<(String, String)>,
    pub tools: Vec<Tool>,
}

/// Runs a tool with its arguments; an `Err` becomes an `isError` result with the message.
pub type Handler =
    Arc<dyn Fn(Map<String, Value>, Context) -> BoxFuture<Result<ToolResult, String>> + Send + Sync>;

#[derive(Clone)]
pub struct Tool {
    pub name: String,
    pub description: Option<String>,
    /// JSON Schema of the arguments; `type: "object"` is always set. Arguments are not validated.
    pub input_schema: Map<String, Value>,
    pub handler: Handler,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// The mcode session that called the tool.
    pub session_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Image { data: String, mime_type: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolResult {
    pub content: Vec<Content>,
    pub is_error: bool,
}

impl ToolResult {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            content: vec![Content::Text(text.into())],
            is_error: false,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            is_error: true,
            ..Self::text(text)
        }
    }

    fn to_value(&self) -> Value {
        let content = self
            .content
            .iter()
            .map(|content| match content {
                Content::Text(text) => json!({ "type": "text", "text": text }),
                Content::Image { data, mime_type } => {
                    json!({ "type": "image", "data": data, "mimeType": mime_type })
                }
            })
            .collect::<Vec<_>>();
        let mut value = json!({ "content": content });
        if self.is_error {
            value["isError"] = json!(true);
        }
        value
    }
}

/// An open socket of text frames. Dropping `outgoing` closes it with code 1000.
pub type Socket = ws::Socket<String>;

/// Opens sockets with handshake headers: [`Tungstenite`] on the network.
pub trait Connector: Send + Sync {
    fn open(&self, url: Url, headers: Vec<(String, String)>) -> BoxFuture<Result<Socket, String>>;
}

impl<F> Connector for F
where
    F: Fn(Url, Vec<(String, String)>) -> Result<Socket, String> + Send + Sync,
{
    fn open(&self, url: Url, headers: Vec<(String, String)>) -> BoxFuture<Result<Socket, String>> {
        let result = self(url, headers);
        Box::pin(async move { result })
    }
}

impl Connector for Tungstenite {
    fn open(&self, url: Url, headers: Vec<(String, String)>) -> BoxFuture<Result<Socket, String>> {
        Box::pin(ws::open(url, headers))
    }
}

/// The socket URL: `location[directory]` and `name` set on the base URL's query.
pub fn endpoint(options: &Options) -> Url {
    let mut query = Vec::new();
    if let Some(directory) = options.directory.as_deref().filter(|dir| !dir.is_empty()) {
        query.push(("location[directory]", directory));
    }
    query.push(("name", options.name.as_str()));
    ws::url(&options.url, "api/experimental/client-mcp", &query)
}

/// A running connection. [`Connection::close`] or dropping it closes the socket and cancels a pending reconnect.
pub struct Connection {
    stop: Option<oneshot::Sender<()>>,
}

impl Connection {
    pub fn close(mut self) {
        self.stop.take();
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.stop.take();
    }
}

/// `connectClientMcp`: opens the socket on the current tokio runtime and answers the server until closed.
pub fn connect(options: Options, connector: Arc<dyn Connector>) -> Connection {
    let (stop, mut stopped) = oneshot::channel::<()>();
    tokio::spawn(async move {
        let url = endpoint(&options);
        let mut delay = RECONNECT_MIN;
        loop {
            let opened = tokio::select! {
                _ = &mut stopped => return,
                opened = connector.open(url.clone(), options.headers.clone()) => opened,
            };
            match opened {
                Ok(socket) => {
                    if serve(&options, socket, &mut delay, &mut stopped).await {
                        return;
                    }
                }
                Err(error) => log::debug!("client MCP connection failed: {error}"),
            }
            tokio::select! {
                _ = &mut stopped => return,
                _ = tokio::time::sleep(delay) => {}
            }
            delay = (delay * 2).min(RECONNECT_MAX);
        }
    });
    Connection { stop: Some(stop) }
}

/// Answers requests on one socket until it ends (false) or the connection stops (true). Replies go out in the order
/// their handlers finish, as in TS.
async fn serve(
    options: &Options,
    mut socket: Socket,
    delay: &mut Duration,
    stopped: &mut oneshot::Receiver<()>,
) -> bool {
    let mut pending = FuturesUnordered::new();
    loop {
        tokio::select! {
            _ = &mut *stopped => return true,
            Some(reply) = pending.next(), if !pending.is_empty() => {
                if socket.outgoing.send(reply).await.is_err() {
                    return false;
                }
            }
            incoming = socket.incoming.recv() => {
                let text = match incoming {
                    Some(Incoming::Text(text)) => text,
                    Some(Incoming::Binary(_)) => continue,
                    Some(Incoming::Closed | Incoming::Failed(_)) | None => return false,
                };
                let Some(message) = parse(&text) else { continue };
                let method = message.get("method").and_then(Value::as_str);
                // Reset backoff only once the mcode server finished initializing, so a failed attach keeps
                // backing off.
                if method == Some("notifications/initialized") {
                    *delay = RECONNECT_MIN;
                }
                // Notifications and responses need no reply.
                let id = match message.get("id") {
                    Some(id @ (Value::String(_) | Value::Number(_))) => id.clone(),
                    _ => continue,
                };
                let Some(method) = method.map(str::to_owned) else { continue };
                let params = message.get("params").cloned().unwrap_or(Value::Null);
                let options = options.clone();
                pending.push(async move {
                    let mut reply = Map::from_iter([("jsonrpc".to_owned(), json!("2.0")), ("id".to_owned(), id)]);
                    reply.extend(respond(&options, &method, &params).await);
                    Value::Object(reply).to_string()
                });
            }
        }
    }
}

/// The `result` or `error` member of the reply to `method`.
pub async fn respond(options: &Options, method: &str, params: &Value) -> Map<String, Value> {
    let result = |value: Value| Map::from_iter([("result".to_owned(), value)]);
    let error = |code: i64, message: String| {
        Map::from_iter([(
            "error".to_owned(),
            json!({ "code": code, "message": message }),
        )])
    };
    match method {
        "initialize" => result(json!({
            // The mcode server only offers versions it supports, so echo its choice.
            "protocolVersion": params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL_VERSION),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": options.name, "version": "1.0.0" },
        })),
        "ping" => result(json!({})),
        "tools/list" => result(json!({
            "tools": options.tools.iter().map(|tool| {
                let mut schema = Map::from_iter([("type".to_owned(), json!("object"))]);
                schema.extend(tool.input_schema.clone());
                let mut entry = Map::from_iter([("name".to_owned(), json!(tool.name))]);
                if let Some(description) = &tool.description {
                    entry.insert("description".to_owned(), json!(description));
                }
                entry.insert("inputSchema".to_owned(), Value::Object(schema));
                Value::Object(entry)
            }).collect::<Vec<_>>(),
        })),
        "tools/call" => {
            let name = params.get("name");
            let Some(tool) = options
                .tools
                .iter()
                .find(|tool| name.and_then(Value::as_str) == Some(tool.name.as_str()))
            else {
                let name = name.map_or_else(|| "undefined".to_owned(), crate::query::js_string);
                return error(-32602, format!("Unknown tool: {name}"));
            };
            let arguments = params
                .get("arguments")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let context = Context {
                session_id: params
                    .get("_meta")
                    .and_then(|meta| meta.get(SESSION_ID_META_KEY))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            };
            let outcome = (tool.handler)(arguments, context)
                .await
                .unwrap_or_else(ToolResult::error);
            result(outcome.to_value())
        }
        _ => error(-32601, format!("Method not found: {method}")),
    }
}

fn parse(text: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str(text).ok()? {
        Value::Object(object) => Some(object),
        _ => None,
    }
}
