//! The event stream: one-shot reads and the reconnecting connection loop. On overflow the connection drops the stream
//! rather than silently losing deltas; consumers resynchronize on the next `server.connected`.

use std::collections::VecDeque;
use std::fmt;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_util::StreamExt;
use futures_util::future::BoxFuture;
use futures_util::stream::BoxStream;
use mcode_util::lock;
use tokio::sync::{Notify, mpsc, watch};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

/// The event every stream starts with, and the one that tells consumers to resynchronize.
pub const CONNECTED: &str = "server.connected";

/// A server event.
pub trait Event: Send + 'static {
    /// Whether it is the event every stream starts with ([`CONNECTED`]).
    fn connected(&self) -> bool;

    /// Folds `next` into `self` when both continue the same delta stream (for example two text deltas
    /// of one message part), and reports whether it did. Only adjacent events of one batch merge.
    fn merge(&mut self, _next: &Self) -> bool {
        false
    }
}

impl Event for serde_json::Value {
    fn connected(&self) -> bool {
        self.get("type").and_then(serde_json::Value::as_str) == Some(CONNECTED)
    }
}

/// One `GET /api/event` stream with each event decoded as `T`, for clients without the reconnecting
/// [`connect`] loop (mini, ACP). A failure to open the stream is its first item.
pub fn raw<T: serde::de::DeserializeOwned + Send + 'static>(
    client: &crate::client::Client,
) -> BoxStream<'static, Result<T, crate::error::Error>> {
    let client = client.clone();
    futures_util::stream::once(async move {
        client
            .event_subscribe(&crate::generated::EventSubscribeInput::default())
            .await
    })
    .flat_map(|opened| match opened {
        Ok(response) => crate::transport::SseResponse::<T>::new(response.response)
            .events(|| {})
            .boxed(),
        Err(error) => futures_util::stream::once(async move { Err(error) }).boxed(),
    })
    .boxed()
}

/// Reports transport activity, including keepalive comments that carry no event.
pub type Activity = Arc<dyn Fn() + Send + Sync>;

// ---------------------------------------------------------------------------------------------------
// Connection loop

/// Where the connection loop gets its streams.
pub trait Source<E>: Send + 'static {
    type Error: fmt::Display + Send;

    /// Opens a new event stream; `activity` must run for every received chunk.
    fn open(&mut self, activity: Activity) -> BoxStream<'static, Result<E, Self::Error>>;

    /// Runs after each disconnect, before the reconnect delay, to resolve the server again (the TS
    /// `reconnect` option). Returns true when a new server was resolved; the first reconnect after a
    /// fresh resolution then skips the delay.
    fn reconnect(&mut self) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub flush_interval: Duration,
    pub idle_timeout: Duration,
    pub connect_timeout: Duration,
    pub reconnect_delay: Duration,
    /// Batches the consumer may hold unread before the loop drops the stream and reconnects.
    pub queue: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            flush_interval: Duration::from_millis(10),
            idle_timeout: Duration::from_secs(45),
            connect_timeout: Duration::from_secs(2),
            reconnect_delay: Duration::from_secs(1),
            queue: 256,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Connecting,
    Connected,
    Reconnecting,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub status: Status,
    pub attempt: u32,
    pub error: Option<String>,
}

/// One entry of the connection history, as the TS `client.connection` event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub created: i64,
    pub status: RecordStatus,
    pub attempt: u32,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordStatus {
    Connecting,
    Connected,
    Disconnected,
    Reconnecting,
}

const HISTORY_LIMIT: usize = 50;

/// How long a stream past its idle deadline may still deliver before it counts as stalled.
const STALL_GRACE: Duration = Duration::from_secs(1);

/// A running connection loop. Dropping it stops the loop and closes the stream.
pub struct Connection {
    cancel: CancellationToken,
    state: watch::Receiver<State>,
    history: Arc<Mutex<VecDeque<Record>>>,
    resync: Arc<Resync>,
}

struct Resync {
    reason: Mutex<Option<String>>,
    notify: Notify,
}

impl Connection {
    pub fn state(&self) -> State {
        self.state.borrow().clone()
    }

    /// A receiver that wakes on every state change.
    pub fn watch(&self) -> watch::Receiver<State> {
        self.state.clone()
    }

    /// The last 50 connection records, oldest first.
    pub fn history(&self) -> Vec<Record> {
        lock(&self.history).iter().cloned().collect()
    }

    /// Drops the live stream so the loop replaces it now, without the reconnect delay. Ignored unless
    /// connected.
    pub fn resync(&self, reason: &str) {
        if self.state.borrow().status != Status::Connected {
            return;
        }
        *lock(&self.resync.reason) = Some(reason.to_owned());
        self.resync.notify.notify_one();
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

/// Starts the connection loop on the current tokio runtime. Batches arrive on the returned receiver;
/// dropping the receiver stops the loop.
pub fn connect<E: Event, S: Source<E>>(
    source: S,
    options: Options,
) -> (Connection, mpsc::Receiver<Vec<E>>) {
    let (batches, receiver) = mpsc::channel(options.queue.max(1));
    let (state, watcher) = watch::channel(State {
        status: Status::Connecting,
        attempt: 0,
        error: None,
    });
    let connection = Connection {
        cancel: CancellationToken::new(),
        state: watcher,
        history: Arc::new(Mutex::new(VecDeque::new())),
        resync: Arc::new(Resync {
            reason: Mutex::new(None),
            notify: Notify::new(),
        }),
    };
    let runner = Runner {
        source,
        options,
        batches,
        state,
        history: connection.history.clone(),
        resync: connection.resync.clone(),
        cancel: connection.cancel.clone(),
        pending: Vec::new(),
    };
    tokio::spawn(runner.run());
    (connection, receiver)
}

struct Runner<E, S> {
    source: S,
    options: Options,
    batches: mpsc::Sender<Vec<E>>,
    state: watch::Sender<State>,
    history: Arc<Mutex<VecDeque<Record>>>,
    resync: Arc<Resync>,
    cancel: CancellationToken,
    pending: Vec<E>,
}

/// Why one stream ended.
enum End {
    /// The loop was stopped or the consumer is gone.
    Stopped,
    Failed {
        error: String,
        connected_at: Option<Instant>,
        forced: bool,
    },
}

impl<E: Event, S: Source<E>> Runner<E, S> {
    async fn run(mut self) {
        let mut attempt = 0;
        loop {
            self.state.send_modify(|state| {
                state.status = if attempt == 0 {
                    Status::Connecting
                } else {
                    Status::Reconnecting
                };
                state.attempt = attempt;
            });
            let End::Failed {
                error,
                connected_at,
                forced,
            } = self.stream(attempt).await
            else {
                return;
            };
            if connected_at.is_some_and(|at| at.elapsed() >= self.options.reconnect_delay) {
                attempt = 0;
            }
            attempt += 1;
            self.record(RecordStatus::Disconnected, attempt, Some(error.clone()));
            log::info!("event stream disconnected: attempt {attempt}: {error}");
            self.state.send_replace(State {
                status: Status::Reconnecting,
                attempt,
                error: Some(error),
            });

            let resolved = tokio::select! {
                _ = self.cancel.cancelled() => return,
                resolved = self.source.reconnect() => resolved,
            };
            if (resolved && attempt == 1) || forced {
                continue;
            }
            tokio::select! {
                _ = self.cancel.cancelled() => return,
                _ = tokio::time::sleep(self.options.reconnect_delay) => {}
            }
        }
    }

    async fn stream(&mut self, attempt: u32) -> End {
        let activity = Arc::new(Notify::new());
        let touch = activity.clone();
        self.record(
            if attempt == 0 {
                RecordStatus::Connecting
            } else {
                RecordStatus::Reconnecting
            },
            attempt,
            None,
        );
        log::info!("event stream connecting: attempt {attempt}");
        // A reader that panics ends its stream like a failed one, so the loop reconnects.
        let mut stream = AssertUnwindSafe(self.source.open(Arc::new(move || touch.notify_one())))
            .catch_unwind()
            .map(|item| match item {
                Ok(item) => item.map_err(|error| error.to_string()),
                Err(payload) => {
                    let message = payload
                        .downcast_ref::<&str>()
                        .map(|message| message.to_string())
                        .or_else(|| payload.downcast_ref::<String>().cloned())
                        .unwrap_or_default();
                    log::error!("event stream reader panicked: {message}");
                    Err(format!("Event stream reader panicked: {message}"))
                }
            });
        let failed = |error: &str, connected_at| End::Failed {
            error: error.to_owned(),
            connected_at,
            forced: false,
        };

        let first = tokio::select! {
            _ = self.cancel.cancelled() => return End::Stopped,
            _ = tokio::time::sleep(self.options.connect_timeout) => return failed("Timed out connecting to server", None),
            first = stream.next() => first,
        };
        let first = match first {
            None => return failed("Event stream disconnected", None),
            Some(Err(error)) => return failed(&error.to_string(), None),
            Some(Ok(first)) if !first.connected() => {
                return failed("Event stream did not start with server.connected", None);
            }
            Some(Ok(first)) => first,
        };
        self.record(RecordStatus::Connected, attempt, None);
        let connected_at = Some(Instant::now());
        log::info!("event stream connected");
        self.state.send_replace(State {
            status: Status::Connected,
            attempt: 0,
            error: None,
        });
        // A resync requested before this stream connected is stale.
        lock(&self.resync.reason).take();
        let mut idle = Instant::now() + self.options.idle_timeout;
        // Set once the idle deadline passed and the stream got its grace to deliver what is buffered.
        let mut probing = false;
        let mut flush = Some(Instant::now() + self.options.flush_interval);
        self.pending.push(first);

        let end = loop {
            tokio::select! {
                _ = self.cancel.cancelled() => break End::Stopped,
                _ = activity.notified() => {
                    idle = Instant::now() + self.options.idle_timeout;
                    probing = false;
                }
                // The clock keeps counting while the process is stopped (Ctrl+Z), so on resume the
                // deadline can fire before the runtime sees the events buffered in the socket.
                _ = tokio::time::sleep_until(idle) => {
                    if probing {
                        break failed("Event stream stalled", connected_at);
                    }
                    probing = true;
                    idle = Instant::now() + STALL_GRACE;
                }
                _ = self.resync.notify.notified() => {
                    if let Some(reason) = lock(&self.resync.reason).take() {
                        log::info!("event stream resync: {reason}");
                        break End::Failed { error: reason, connected_at, forced: true };
                    }
                }
                _ = tokio::time::sleep_until(flush.unwrap_or(idle)), if flush.is_some() => {
                    flush = None;
                    if let Some(end) = self.flush(connected_at) {
                        break end;
                    }
                }
                item = stream.next() => match item {
                    None => break failed("Event stream disconnected", connected_at),
                    Some(Err(error)) => break failed(&error.to_string(), connected_at),
                    Some(Ok(event)) => {
                        idle = Instant::now() + self.options.idle_timeout;
                        probing = false;
                        self.pending.push(event);
                        flush.get_or_insert_with(|| Instant::now() + self.options.flush_interval);
                    }
                },
            }
        };
        drop(stream);
        match self.flush(connected_at) {
            Some(End::Stopped) => End::Stopped,
            _ => end,
        }
    }

    /// Sends the pending events as one batch with adjacent deltas merged.
    fn flush(&mut self, connected_at: Option<Instant>) -> Option<End> {
        if self.pending.is_empty() {
            return None;
        }
        let mut batch: Vec<E> = Vec::with_capacity(self.pending.len());
        for event in self.pending.drain(..) {
            if batch.last_mut().is_some_and(|last| last.merge(&event)) {
                continue;
            }
            batch.push(event);
        }
        match self.batches.try_send(batch) {
            Ok(()) => None,
            Err(mpsc::error::TrySendError::Closed(_)) => Some(End::Stopped),
            Err(mpsc::error::TrySendError::Full(_)) => Some(End::Failed {
                error: "Event queue full".to_owned(),
                connected_at,
                forced: false,
            }),
        }
    }

    fn record(&self, status: RecordStatus, attempt: u32, error: Option<String>) {
        let created = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as i64);
        let mut history = lock(&self.history);
        history.push_back(Record {
            created,
            status,
            attempt,
            error,
        });
        if history.len() > HISTORY_LIMIT {
            history.pop_front();
        }
    }
}
