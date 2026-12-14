//! The transport trait and its `reqwest` implementation.

use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::{Arc, LazyLock, OnceLock};

use bytes::Bytes;
use futures_util::{Stream, StreamExt};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde::de::DeserializeOwned;

use crate::client::Auth;
use crate::error::Error;
use crate::generated::{SessionReasoningDelta, SessionTextDelta, V2Event};

/// A future a transport returns.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A response body as a stream of chunks.
pub type BodyStream = Pin<Box<dyn Stream<Item = Result<Bytes, String>> + Send>>;

/// One HTTP request, fully prepared by the client.
#[derive(Debug, Clone)]
pub struct Request {
    pub method: &'static str,
    pub url: url::Url,
    /// Header names are lowercase; each name appears once.
    pub headers: Vec<(String, String)>,
    pub body: Option<Bytes>,
}

/// One HTTP response. The body is read lazily, so server-sent events can stream.
pub struct Response {
    pub status: u16,
    /// Header names are lowercase.
    pub headers: Vec<(String, String)>,
    pub body: BodyStream,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Reads the whole body.
    pub async fn bytes(mut self) -> Result<Bytes, String> {
        let mut buffer = Vec::new();
        while let Some(chunk) = self.body.next().await {
            buffer.extend_from_slice(&chunk?);
        }
        Ok(Bytes::from(buffer))
    }
}

impl std::fmt::Debug for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Response")
            .field("status", &self.status)
            .field("headers", &self.headers)
            .finish_non_exhaustive()
    }
}

/// Sends requests. The `reqwest` implementation talks to a server; tests and P-APP use in-memory ones.
pub trait Transport: Send + Sync {
    /// Sends `request`. An error is a transport failure (no response), described as text.
    fn send(&self, request: Request) -> BoxFuture<'_, Result<Response, String>>;

    /// Where a request to `url` would go now. A transport that follows a restarted service maps it to the
    /// service's current address; sockets opened beside the transport use this.
    fn route(&self, url: url::Url) -> url::Url {
        url
    }

    /// Where a socket to `url` that authenticates with `auth` would go now, and the credentials it would use. A
    /// transport that follows a restarted service answers with the service's current address and password.
    fn endpoint(&self, url: url::Url, auth: Option<&Auth>) -> (url::Url, Option<Auth>) {
        (self.route(url), auth.cloned())
    }

    /// Finds the server again after the event stream disconnected (the TS `service.reconnect`). Returns true when
    /// a server was resolved. The connection loop runs this between stream attempts, outside the connect timeout,
    /// so a managed service has time to start a replacement.
    fn reconnect(&self) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
}

/// An unread event stream whose status and content type have been checked.
pub struct SseResponse<T> {
    pub response: Response,
    event: PhantomData<fn() -> T>,
}

impl<T> SseResponse<T> {
    pub fn new(response: Response) -> Self {
        Self {
            response,
            event: PhantomData,
        }
    }

    /// The events, each payload made an item by `item`, as [`crate::sse::read`] frames them.
    pub fn read<U: Send>(
        self,
        activity: impl FnMut() + Send + 'static,
        item: impl FnMut(String) -> Result<U, crate::sse::Error> + Send + 'static,
    ) -> impl Stream<Item = Result<U, Error>> + Send {
        crate::sse::read(self.response.body, activity, item).map(|item| item.map_err(Error::from))
    }
}

impl<T: DeserializeOwned + Send> SseResponse<T> {
    /// The events, decoded by [`crate::sse::events`]. `activity` runs for every received chunk,
    /// keepalive comments included. The stream ends after the first error.
    pub fn events(
        self,
        activity: impl FnMut() + Send + 'static,
    ) -> impl Stream<Item = Result<T, Error>> + Send {
        crate::sse::events(self.response.body, activity).map(|item| item.map_err(Error::from))
    }
}

impl crate::events::Event for V2Event {
    fn connected(&self) -> bool {
        matches!(self, V2Event::ServerConnected(_))
    }

    /// Joins adjacent deltas of one text or reasoning part (same session, message, and ordinal) or of
    /// one tool input (same session, message, and tool call). The store only appends deltas, so the
    /// joined event applies exactly as the two did.
    fn merge(&mut self, next: &Self) -> bool {
        match (self, next) {
            (
                Self::SessionTextDelta(SessionTextDelta { data: a, .. }),
                Self::SessionTextDelta(SessionTextDelta { data: b, .. }),
            )
            | (
                Self::SessionReasoningDelta(SessionReasoningDelta { data: a, .. }),
                Self::SessionReasoningDelta(SessionReasoningDelta { data: b, .. }),
            ) if a.session_id == b.session_id
                && a.assistant_message_id == b.assistant_message_id
                && a.ordinal == b.ordinal =>
            {
                a.delta.push_str(&b.delta);
                true
            }
            (Self::SessionToolInputDelta(a), Self::SessionToolInputDelta(b))
                if a.data.session_id == b.data.session_id
                    && a.data.assistant_message_id == b.data.assistant_message_id
                    && a.data.id == b.data.id =>
            {
                a.data.delta.push_str(&b.data.delta);
                true
            }
            _ => false,
        }
    }
}

impl<T> std::fmt::Debug for SseResponse<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SseResponse").field(&self.response).finish()
    }
}

/// The `reqwest` transport, with rustls. The default one uses [`http_client`].
#[derive(Debug, Clone)]
pub struct Reqwest {
    client: reqwest::Client,
}

impl Reqwest {
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }
}

impl Default for Reqwest {
    fn default() -> Self {
        Self::new(http_client())
    }
}

/// The process's HTTP client, built once, so its connections are pooled across transports.
pub fn http_client() -> reqwest::Client {
    static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
        client_builder()
            .build()
            .expect("a client on a preconfigured TLS backend builds")
    });
    CLIENT.clone()
}

/// A `reqwest` client builder on [`tls_config`]. `reqwest` has no crypto provider of its own here, so every client
/// is built from this. It does not follow redirects: `reqwest` would parse `Location` past `js::join_url`, so
/// send requests with [`fetch`]. This and [`fetch`] are the only functions allowed to build clients and send
/// requests on them (see `clippy.toml`).
#[allow(clippy::disallowed_methods)]
pub fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .tls_backend_preconfigured(rustls::ClientConfig::clone(&tls_config()))
        .redirect(reqwest::redirect::Policy::none())
}

/// The redirects Bun's `fetch` follows before it fails with `TooManyRedirects` (the spec says 20).
const MAX_REDIRECTS: usize = 126;

/// Why [`fetch`] has no response.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error("TooManyRedirects: The response redirected too many times")]
    TooManyRedirects,
    #[error("UnsupportedRedirectProtocol: {0}")]
    UnsupportedRedirectProtocol(url::Url),
    #[error(transparent)]
    Location(#[from] crate::js::UrlError),
    #[error("a streamed request body cannot follow a redirect")]
    StreamedBody,
}

/// Sends `request` and follows redirects as Bun's `fetch` does: `Location` resolves through `js::join_url`; 301
/// and 302 turn a POST into a GET, and 303 turns anything but HEAD into a GET, without the body; 307 and 308 keep
/// the method and body; a change of origin drops the credentials; a target that is not HTTP(S) is an error.
#[allow(clippy::disallowed_methods)]
pub async fn fetch(request: reqwest::RequestBuilder) -> Result<reqwest::Response, FetchError> {
    let (client, request) = request.build_split();
    let mut request = request?;
    let mut redirects = 0;
    loop {
        let next = request.try_clone();
        let response = client.execute(request).await?;
        let status = response.status().as_u16();
        let Some(location) = response
            .headers()
            .get(reqwest::header::LOCATION)
            .filter(|_| matches!(status, 301 | 302 | 303 | 307 | 308))
        else {
            return Ok(response);
        };
        redirects += 1;
        if redirects > MAX_REDIRECTS {
            return Err(FetchError::TooManyRedirects);
        }
        let mut next = next.ok_or(FetchError::StreamedBody)?;
        let mut url =
            crate::js::join_url(next.url(), &String::from_utf8_lossy(location.as_bytes()))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(FetchError::UnsupportedRedirectProtocol(url));
        }
        // Bun sends no credentials from the `Location` userinfo.
        let _ = url.set_username("");
        let _ = url.set_password(None);
        if url.origin() != next.url().origin() {
            for name in ["authorization", "cookie", "proxy-authorization"] {
                next.headers_mut().remove(name);
            }
        }
        let method = next.method();
        if (matches!(status, 301 | 302) && method == reqwest::Method::POST)
            || (status == 303 && method != reqwest::Method::GET && method != reqwest::Method::HEAD)
        {
            for name in [
                "content-encoding",
                "content-language",
                "content-length",
                "content-location",
                "content-type",
            ] {
                next.headers_mut().remove(name);
            }
            *next.method_mut() = reqwest::Method::GET;
            *next.body_mut() = None;
        }
        *next.url_mut() = url;
        request = next;
    }
}

/// The TLS configuration of every HTTPS request and `wss://` socket: rustls on ring, HTTP/1.1, and the platform's
/// root store. The roots load on the first certificate check, so a plain `http://` server never reads them.
pub fn tls_config() -> Arc<rustls::ClientConfig> {
    static CONFIG: LazyLock<Arc<rustls::ClientConfig>> = LazyLock::new(|| {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut config = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .expect("ring supports the default TLS versions")
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(PlatformVerifier {
                provider,
                verifier: OnceLock::new(),
            }))
            .with_no_client_auth();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Arc::new(config)
    });
    CONFIG.clone()
}

/// `rustls_platform_verifier::Verifier`, created on the first certificate check.
#[derive(Debug)]
struct PlatformVerifier {
    provider: Arc<rustls::crypto::CryptoProvider>,
    verifier: OnceLock<Result<rustls_platform_verifier::Verifier, rustls::Error>>,
}

impl PlatformVerifier {
    fn get(&self) -> Result<&rustls_platform_verifier::Verifier, rustls::Error> {
        self.verifier
            .get_or_init(|| rustls_platform_verifier::Verifier::new(self.provider.clone()))
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl ServerCertVerifier for PlatformVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        self.get()?
            .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.get()?.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.get()?.verify_tls13_signature(message, cert, dss)
    }

    /// What the platform verifier answers, without loading the roots for the client hello.
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

impl Transport for Reqwest {
    fn send(&self, request: Request) -> BoxFuture<'_, Result<Response, String>> {
        Box::pin(async move {
            let method = reqwest::Method::from_bytes(request.method.as_bytes())
                .map_err(|error| error.to_string())?;
            let mut builder = self.client.request(method, request.url);
            for (name, value) in &request.headers {
                builder = builder.header(name, value);
            }
            if let Some(body) = request.body {
                builder = builder.body(body);
            }
            let response = fetch(builder).await.map_err(|error| describe(&error))?;
            let headers = response
                .headers()
                .iter()
                .filter_map(|(name, value)| {
                    Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
                })
                .collect();
            Ok(Response {
                status: response.status().as_u16(),
                headers,
                body: Box::pin(
                    response
                        .bytes_stream()
                        .map(|chunk| chunk.map_err(|error| describe(&error))),
                ),
            })
        })
    }
}

/// An HTTP error's text and the root of its cause: reqwest's own text ("error sending request for url (…)") does not
/// say why, such as a refused connection, which only the error's sources hold.
fn describe(error: &dyn std::error::Error) -> String {
    match std::iter::successors(error.source(), |source| source.source()).last() {
        Some(root) => format!("{error}: {root}"),
        None => error.to_string(),
    }
}
