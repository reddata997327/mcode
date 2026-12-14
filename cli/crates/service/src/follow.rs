//! Follows a managed service across port and password changes. A failed connection or 401 triggers rediscovery for
//! future requests; replaying the failed request could duplicate a write.

use std::sync::{Arc, RwLock};

use mcode_api::client::{Auth, Client};
use mcode_api::error::Error as ApiError;
use mcode_api::transport::{BoxFuture, Request, Response, Transport};
use mcode_local::paths::Paths;

use crate::connect::{self, Connection, Env, Source};

/// An API client for `connection`. For a managed service it follows the service when it restarts;
/// otherwise it is `connection.endpoint.client(transport)`.
pub fn client(
    transport: Arc<dyn Transport>,
    connection: &Connection,
    paths: &Paths,
    env: &Env,
) -> Result<Client, ApiError> {
    let Source::Service { .. } = connection.source else {
        return connection.endpoint.client(transport);
    };
    let origin =
        mcode_api::js::parse_url(&connection.endpoint.url).map_err(|error| match error {
            mcode_api::js::UrlError::NonAsciiHost(_) => ApiError::Transport(error.to_string()),
            error => ApiError::Transport(format!("{}: {error}", connection.endpoint.url)),
        })?;
    let follow = Follow {
        inner: transport,
        origin: origin.origin(),
        route: RwLock::new(Route {
            url: origin,
            auth: connection.endpoint.auth.clone(),
            generation: 0,
        }),
        resolving: tokio::sync::Mutex::new(()),
        paths: paths.clone(),
        env: env.clone(),
    };
    connection.endpoint.client(Arc::new(follow))
}

struct Follow {
    inner: Arc<dyn Transport>,
    /// The origin the client was built for. Only requests to it are rerouted.
    origin: url::Origin,
    route: RwLock<Route>,
    /// Held while the service is found again, so concurrent failures find it once.
    resolving: tokio::sync::Mutex<()>,
    paths: Paths,
    env: Env,
}

struct Route {
    url: url::Url,
    auth: Option<Auth>,
    /// Counts the times the service was found again.
    generation: u64,
}

impl Transport for Follow {
    fn send(&self, mut request: Request) -> BoxFuture<'_, Result<Response, String>> {
        Box::pin(async move {
            if request.url.origin() != self.origin {
                return self.inner.send(request).await;
            }
            // The event stream opens under the connection loop's connect timeout, which would cancel a
            // service start; the loop finds the service through `Transport::reconnect` instead.
            let stream = request.url.path() == "/api/event";
            let generation = self.reroute(&mut request);
            let result = self.inner.send(request).await;
            // A transport error or 401.
            if !stream && !result.as_ref().is_ok_and(|response| response.status != 401) {
                self.resolve(generation).await;
            }
            result
        })
    }

    fn reconnect(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let generation = self.route.read().expect("route lock").generation;
            self.resolve(generation).await
        })
    }

    fn route(&self, url: url::Url) -> url::Url {
        self.endpoint(url, None).0
    }

    // The terminal socket's `ws:` URL has another origin than the client's `http:` one, so this compares host and
    // port only.
    fn endpoint(&self, mut url: url::Url, auth: Option<&Auth>) -> (url::Url, Option<Auth>) {
        let url::Origin::Tuple(_, host, port) = &self.origin else {
            return (url, auth.cloned());
        };
        if url.host_str() != Some(&host.to_string()) || url.port_or_known_default() != Some(*port) {
            return (url, auth.cloned());
        }
        let route = self.route.read().expect("route lock");
        point(&route.url, &mut url);
        (url, route.auth.clone())
    }
}

// Points `url` at `route`'s host and port, keeping a socket scheme a socket scheme.
fn point(route: &url::Url, url: &mut url::Url) {
    let secure = route.scheme() == "https";
    let scheme = match url.scheme() {
        "ws" | "wss" if secure => "wss",
        "ws" | "wss" => "ws",
        _ => route.scheme(),
    };
    // The URL has a host, so these cannot fail.
    let _ = url.set_scheme(scheme);
    let _ = mcode_api::js::set_host(url, route.host_str());
    let _ = url.set_port(route.port());
}

impl Follow {
    // Points `request` at the current route and returns the route's generation.
    fn reroute(&self, request: &mut Request) -> u64 {
        let route = self.route.read().expect("route lock");
        point(&route.url, &mut request.url);
        request.headers.retain(|(name, _)| name != "authorization");
        if let Some(auth) = &route.auth {
            request.headers.push((
                "authorization".to_owned(),
                format!("Basic {}", auth.token()),
            ));
        }
        route.generation
    }

    // Rediscovers the service unless another request has already advanced `generation`.
    async fn resolve(&self, generation: u64) -> bool {
        let _resolving = self.resolving.lock().await;
        if self.route.read().expect("route lock").generation != generation {
            return true;
        }
        let found = connect::reconnect(self.inner.clone(), &self.paths, &self.env).await;
        let endpoint = match found {
            Ok(found) => found.service.endpoint,
            Err(error) => {
                log::warn!("service.reconnect failed: {error}");
                return false;
            }
        };
        let Ok(url) = mcode_api::js::parse_url(&endpoint.url) else {
            log::warn!("service.reconnect found an invalid url: {}", endpoint.url);
            return false;
        };
        log::info!("service.reconnect url={url}");
        *self.route.write().expect("route lock") = Route {
            url,
            auth: endpoint.auth,
            generation: generation + 1,
        };
        true
    }
}
