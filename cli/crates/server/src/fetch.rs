//! Rust counterpart of the TypeScript module `mcode/packages/server/src/fetch.rs`.
//! The outbound HTTP client (`fetchLayer(options.fetch)` / `httpFetch`):
//! an HTTP/1.1 client used to reach local OpenAI-compatible providers (Ollama
//! :11434, LM Studio :1234, vLLM :8000), hosted providers over TLS, and any
//! `MCODE_FETCH_URL` configured upstream.
//!
//! One pooled `reqwest` client serves every call. Before this, each HTTPS request forked a `curl` child: a fresh
//! TCP connection, a fresh TLS handshake, `connection: close`, and a process spawn — per agent step, up to 96 per
//! turn. The pool now keeps the connection open (keep-alive, HTTP/1.1) and pays one handshake per host, not per
//! request. A streamed (SSE) request still returns a pull-based [`Stream`] and stays abortable: the body is pumped
//! by a runtime task, and [`Aborter::abort`] cancels that task, which drops the response and closes the socket.

#![allow(dead_code)]

use crate::json::{self, J};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const DEFAULT_TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Clone)]
pub struct FetchTarget {
    pub host: String,
    pub port: u16,
    pub base_path: String,
}

/// Provider discovery mirrors the original's provider registry: probe the
/// well-known local OpenAI-compatible endpoints, then env overrides.
pub fn probe_local_targets() -> Vec<FetchTarget> {
    let mut out = Vec::new();
    if let Ok(url) = std::env::var("MCODE_PROVIDER_URL") {
        if !url.is_empty() {
            if let Some(t) = parse_url(&url) {
                out.push(t);
            }
        }
    }
    for (host, port, path) in [
        ("127.0.0.1", 11434u16, "/v1"), // Ollama
        ("127.0.0.1", 1234u16, "/v1"),  // LM Studio
        ("127.0.0.1", 8000u16, "/v1"),  // vLLM
    ] {
        if !out.iter().any(|t| t.port == port) {
            out.push(FetchTarget {
                host: host.into(),
                port,
                base_path: path.into(),
            });
        }
    }
    out
}

pub fn parse_url(url: &str) -> Option<FetchTarget> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => {
            (h.to_string(), p.parse().ok()?)
        }
        _ => (hostport.to_string(), 80),
    };
    Some(FetchTarget {
        host,
        port,
        base_path: path.trim_end_matches('/').to_string(),
    })
}

// ------------------------------------------------------------------------------------------------------------------
// The one client, and the one runtime under it.
//
// `reqwest` is async, but the server is thread-per-connection std code: every caller here is a plain blocking thread.
// A single multi-threaded runtime is started on first use, and `block_on` from a caller thread only parks that thread.
// The connection pool lives on the client, so it outlives every request on every thread.
// ------------------------------------------------------------------------------------------------------------------

fn runtime() -> Result<&'static tokio::runtime::Runtime, String> {
    static RT: OnceLock<Result<tokio::runtime::Runtime, String>> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            // One worker: every task here is a socket poll, and `block_on` on a caller thread drives its own
            // request, so a second worker only costs a thread (and the provider-catalog test counts threads).
            .worker_threads(1)
            .enable_all()
            .thread_name("mcode-fetch")
            .build()
            .map_err(|e| format!("cannot start the fetch runtime: {e}"))
    })
    .as_ref()
    .map_err(Clone::clone)
}

fn client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            // `reqwest` installs its pool's timer/driver when the client is built, so the build has to run inside
            // the runtime it will use.
            let rt = runtime()?;
            rt.block_on(async move {
                reqwest::Client::builder()
                    .tls_backend_preconfigured(rustls::ClientConfig::clone(&crate::tls::config()))
                    .http1_only()
                    .tcp_nodelay(true)
                    .tcp_keepalive(Some(Duration::from_secs(30)))
                    // Per host, not global: a handful of providers, a couple of sessions each.
                    .pool_max_idle_per_host(8)
                    .pool_idle_timeout(Duration::from_secs(90))
                    .connect_timeout(Duration::from_secs(10))
                    .build()
                    .map_err(|e| format!("cannot build the HTTP client: {e}"))
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Starts the one-time pieces (the runtime, the client) now. A caller that counts threads around a request uses
/// this first, so the cost lands before the measurement instead of inside it.
pub fn warm() {
    let _ = runtime();
    let _ = client();
}

/// A transport failure as text. `reqwest`'s own `Display` names the URL but never the headers, so a key in an
/// `authorization` header stays out of the transcript.
fn describe(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return "request timed out".to_string();
    }
    if error.is_connect() {
        return format!("connect failed: {error}");
    }
    error.to_string()
}

fn builder(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<reqwest::RequestBuilder, String> {
    let method = reqwest::Method::from_bytes(method.as_bytes())
        .map_err(|e| format!("bad method {method}: {e}"))?;
    let mut rb = client()?.request(method, url).timeout(timeout);
    for (name, value) in headers {
        rb = rb.header(name.as_str(), value.as_str());
    }
    if let Some(body) = body {
        rb = rb
            .header("content-type", "application/json")
            .body(body.to_string());
    }
    Ok(rb)
}

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

/// One HTTP request. `method` is GET or POST; `body` is sent as `application/json` when present.
pub fn request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    let rt = runtime()?;
    let rb = builder(method, url, headers, body, timeout)?;
    // `send()` builds its timeout eagerly, and `tokio::time::sleep` needs the ambient runtime: the call has to
    // happen inside `block_on`, not as its argument.
    let response = rt
        .block_on(async move { rb.send().await })
        .map_err(|e| describe(&e))?;
    let status = response.status().as_u16();
    let body = rt
        .block_on(async move { response.text().await })
        .map_err(|e| describe(&e))?;
    Ok(HttpResponse { status, body })
}

/// Blocking POST with JSON body (`fetch` parity for the server's own calls).
pub fn post_json(
    target: &FetchTarget,
    path: &str,
    body: &J,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    request(
        "POST",
        &base_url(target, path),
        &[],
        Some(&json::to_string(body)),
        timeout,
    )
}

/// Blocking GET.
pub fn get(target: &FetchTarget, path: &str, timeout: Duration) -> Result<HttpResponse, String> {
    request("GET", &base_url(target, path), &[], None, timeout)
}

/// A `FetchTarget` is a local OpenAI-compatible endpoint (loopback, plain HTTP); `parse_url` keeps no scheme.
fn base_url(target: &FetchTarget, path: &str) -> String {
    format!(
        "http://{}:{}{}{}",
        target.host, target.port, target.base_path, path
    )
}

/// The first model id a target serves (`/v1/models` -> `data[0].id`).
pub fn first_model(target: &FetchTarget) -> Option<String> {
    let resp = get(target, "/models", Duration::from_secs(2)).ok()?;
    let v = json::parse(&resp.body).ok()?;
    let arr = v.get("data").and_then(|d| d.as_arr())?;
    arr.first()
        .and_then(|m| m.get("id"))
        .and_then(|id| id.as_str())
        .map(|s| s.to_string())
}

/// Probe `/models` on a target to decide provider availability.
/// Results are cached for 30 seconds per port so listing endpoints stay fast.
pub fn is_reachable(target: &FetchTarget) -> bool {
    use std::time::Instant;
    static CACHE: Mutex<Vec<(u16, bool, Instant)>> = Mutex::new(Vec::new());
    {
        let cache = CACHE.lock().unwrap();
        if let Some((_, ok, at)) = cache.iter().find(|(p, _, _)| *p == target.port) {
            if at.elapsed() < Duration::from_secs(30) {
                return *ok;
            }
        }
    }
    let ok = matches!(
        get(target, "/models", Duration::from_secs(2)),
        Ok(HttpResponse {
            status: 200..=299,
            ..
        })
    );
    let mut cache = CACHE.lock().unwrap();
    cache.retain(|(p, _, _)| *p != target.port);
    cache.push((target.port, ok, Instant::now()));
    ok
}

// ------------------------------------------------------------------------------------------------------------------
// Streaming requests (SSE). The body is read line by line while it arrives, and the transport can be aborted
// mid-flight: `Aborter::abort` cancels the pump task, which drops the response and closes the connection, so the
// next `next_line` returns None at once — without touching the buffer the reader thread is inside. This is what a
// session interrupt does to the in-flight provider request.
// ------------------------------------------------------------------------------------------------------------------

/// The abort primitive a live transport installed: the body pump task (cancelling it drops the response).
enum AbortPrim {
    Pump(tokio::task::JoinHandle<()>),
}

/// Shared abort handle for one in-flight request. Safe to call from any thread, any number of times.
pub struct Aborter {
    prim: Mutex<Option<AbortPrim>>,
}

impl Aborter {
    /// Stops the transport this request runs on. A no-op after the request finished.
    pub fn abort(&self) {
        if let Ok(mut slot) = self.prim.lock() {
            if let Some(prim) = slot.take() {
                match prim {
                    AbortPrim::Pump(task) => task.abort(),
                }
            }
        }
    }
}

/// A fresh handle.
pub fn aborter() -> std::sync::Arc<Aborter> {
    std::sync::Arc::new(Aborter {
        prim: Mutex::new(None),
    })
}

/// An abortable, incrementally-readable response body.
pub enum Stream {
    /// The body arrives on the fetch runtime and is queued for this reader; the `Aborter` keeps the pump task.
    Body {
        rx: std::sync::mpsc::Receiver<Result<Vec<u8>, String>>,
        /// Bytes received but not yet handed out as a line.
        buf: Vec<u8>,
        aborter: std::sync::Arc<Aborter>,
        done: bool,
    },
}

impl Stream {
    /// The next line of the body, or None when the stream ended (EOF or an abort closed it).
    pub fn next_line(&mut self) -> Option<String> {
        let Stream::Body { rx, buf, done, .. } = self;
        loop {
            if let Some(idx) = buf.iter().position(|b| *b == b'\n') {
                let line = String::from_utf8_lossy(&buf[..idx])
                    .trim_end_matches('\r')
                    .to_string();
                buf.drain(..=idx);
                return Some(line);
            }
            if *done {
                if buf.is_empty() {
                    return None;
                }
                let line = String::from_utf8_lossy(buf)
                    .trim_end_matches('\r')
                    .to_string();
                buf.clear();
                return Some(line);
            }
            match rx.recv() {
                Ok(Ok(chunk)) => buf.extend_from_slice(&chunk),
                Ok(Err(_why)) => *done = true,
                Err(_) => *done = true, // the pump task ended (EOF, abort, or a dropped stream)
            }
        }
    }

    /// Drops the transport at once. The next `next_line` returns None: the buffered bytes are discarded, so an
    /// interrupt does not trickle out the rest of a frame it already received.
    pub fn abort(&mut self) {
        let Stream::Body {
            aborter, buf, done, ..
        } = self;
        aborter.abort();
        buf.clear();
        *done = true;
    }
}

/// One streaming request: sends the request, and returns the body stream. Unlike [`request`], the caller reads the
/// body while it arrives (`Stream::next_line`) and may [`Aborter::abort`] it from anywhere. `abort` is the handle the
/// caller shares (for example with the session interrupt handler); the transport installs itself into it.
pub fn stream_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
    abort: &std::sync::Arc<Aborter>,
) -> Result<(u16, Stream), String> {
    let rt = runtime()?;
    let mut rb = builder(method, url, headers, body, timeout)?;
    rb = rb.header("accept", "text/event-stream");
    let mut response = rt
        .block_on(async move { rb.send().await })
        .map_err(|e| describe(&e))?;
    let status = response.status().as_u16();
    let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<u8>, String>>();
    let task = rt.spawn(async move {
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) => {
                    if tx.send(Ok(chunk.to_vec())).is_err() {
                        break; // the reader is gone
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    let _ = tx.send(Err(describe(&error)));
                    break;
                }
            }
        }
    });
    if let Ok(mut slot) = abort.prim.lock() {
        *slot = Some(AbortPrim::Pump(task));
    }
    Ok((
        status,
        Stream::Body {
            rx,
            buf: Vec::new(),
            aborter: abort.clone(),
            done: false,
        },
    ))
}

#[cfg(test)]
mod transport_tests {
    use super::*;

    #[test]
    fn request_to_a_closed_port_is_an_error_not_a_panic() {
        let out = request(
            "GET",
            "http://127.0.0.1:9/",
            &[("accept".to_string(), "application/json".to_string())],
            None,
            Duration::from_millis(500),
        );
        assert!(out.is_err(), "connecting to a closed port has to fail");
    }

    #[test]
    fn is_reachable_on_nothing_is_false() {
        let target = FetchTarget {
            host: "127.0.0.1".into(),
            port: 9,
            base_path: "/v1".into(),
        };
        assert!(!is_reachable(&target));
    }
}

#[cfg(test)]
mod probe_tests {
    #[test]
    fn runtime_has_time() {
        let rt = super::runtime().expect("runtime");
        rt.block_on(async {
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        });
        assert!(
            tokio::runtime::Handle::try_current().is_err(),
            "thread left the runtime context"
        );
    }
}

#[cfg(test)]
mod transport_more_tests {
    use super::*;
    use std::io::{Read, Write};

    /// A local server that sends one SSE frame and then holds the connection open, so an abort has something
    /// live to cancel.
    fn hold_open() -> (u16, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let handle = std::thread::spawn(move || {
            if let Ok((mut sock, _)) = listener.accept() {
                let mut head = [0u8; 4096];
                let _ = sock.read(&mut head);
                let _ = sock.write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n",
                );
                for frame in [b"data: one\n\n".as_slice(), b"data: two\n\n".as_slice()] {
                    let _ = sock.write_all(format!("{:x}\r\n", frame.len()).as_bytes());
                    let _ = sock.write_all(frame);
                    let _ = sock.write_all(b"\r\n");
                    std::thread::sleep(Duration::from_millis(150));
                }
                // hold the connection, as an idle SSE stream does
                std::thread::sleep(Duration::from_secs(5));
            }
        });
        (port, handle)
    }

    #[test]
    fn stream_yields_lines_then_abort_closes_it() {
        let (port, server) = hold_open();
        let abort = aborter();
        let (status, mut stream) = stream_request(
            "GET",
            &format!("http://127.0.0.1:{port}/events"),
            &[],
            None,
            Duration::from_secs(30),
            &abort,
        )
        .expect("stream");
        assert_eq!(status, 200);
        // an SSE frame is a `data:` line plus the blank line that ends it
        assert_eq!(stream.next_line().as_deref(), Some("data: one"));
        assert_eq!(stream.next_line().as_deref(), Some(""));
        assert_eq!(stream.next_line().as_deref(), Some("data: two"));
        let started = std::time::Instant::now();
        stream.abort();
        assert!(
            stream.next_line().is_none(),
            "an abort ends the body at once"
        );
        assert!(
            started.elapsed() < Duration::from_millis(500),
            "abort blocked for {:?}",
            started.elapsed()
        );
        drop(server);
    }

    #[test]
    #[ignore = "network"]
    fn https_get_works_through_the_pool() {
        for _ in 0..3 {
            let resp = request(
                "GET",
                "https://example.com/",
                &[],
                None,
                Duration::from_secs(15),
            )
            .expect("https get");
            assert_eq!(resp.status, 200);
            assert!(resp.body.contains("Example Domain"));
        }
    }
}
