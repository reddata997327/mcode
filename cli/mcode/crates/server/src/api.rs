//! Rust counterpart of the TypeScript module `mcode/packages/server/src/api.rs`.
//! `makeDefaultApi({...})`: the API assembly — route table, middleware
//! order (RequestSite -> CORS -> auth -> location/session-location/
//! form-location -> schema-error -> defect-response), openapi export.

#![allow(dead_code)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};

pub const API_TAG: &str = "mcode-server-mini";

/// The default API assembly. The middleware chain order mirrors the
/// original stack exactly:
///   1. request-site (403 cross-site)
///   2. CORS (maxAge 86400)
///   3. authorization (process.rs dispatch gate; basic auth)
///   4. location / session-location / form-location resolution
///   5. schema-error (400 decode / 500 encode)
///   6. defect-response (empty 500 -> UnknownError JSON)
pub struct Api {
    /// Extra allow-listed origins for CORS.
    pub cors: crate::cors::CorsOptions,
}

impl Api {
    pub fn make_default(cors_origins: Vec<String>) -> Api {
        Api {
            cors: crate::cors::CorsOptions { cors: cors_origins },
        }
    }

    /// Step 1+2 of the chain: cross-site rejection then CORS headers.
    pub fn site_and_cors(&self, request: &Request, resp: Option<Response>) -> Option<Response> {
        if crate::request_site::rejected(request, &self.cors) {
            return Some(crate::request_site::rejection_response());
        }
        let mut resp = resp?;
        // CORS: allow-origin echo when allowed, else the request fails at the
        // browser; preflight OPTIONS is answered here.
        if let Some(origin) = request.header("origin") {
            if crate::cors::is_allowed_cors_origin(Some(origin), &self.cors) {
                resp = resp
                    .header("access-control-allow-origin", origin)
                    .header("access-control-allow-methods", crate::httpd::CORS_METHODS)
                    .header("access-control-allow-headers", crate::httpd::CORS_HEADERS)
                    .header("access-control-max-age", crate::httpd::CORS_MAX_AGE)
                    .header("vary", "Origin");
            }
        } else {
            resp = resp
                .header("access-control-allow-methods", crate::httpd::CORS_METHODS)
                .header("access-control-allow-headers", crate::httpd::CORS_HEADERS)
                .header("access-control-max-age", crate::httpd::CORS_MAX_AGE);
        }
        if request.method == "OPTIONS" {
            return Some(
                Response::empty(204)
                    .header("access-control-allow-methods", crate::httpd::CORS_METHODS),
            );
        }
        Some(resp)
    }

    /// `/openapi.json` — the API surface as an OpenAPI document generated
    /// from the route table (vendored standard-openapi conversion parity).
    pub fn openapi() -> Response {
        let paths: Vec<(String, J)> = Vec::new();
        let mut paths_obj = J::Obj(paths);
        for entry in crate::routes::ROUTE_TABLE.iter() {
            let mut method = entry.method.to_ascii_lowercase();
            if method == "delete" {
                method = "delete".into();
            }
            let key = entry
                .path
                .replace(":param", "{param}")
                .replace("*path", "{path}");
            let op = json::o(vec![
                ("operationId", json::s(entry.handler)),
                ("tags", json::a(vec![json::s(&module_tag(entry.module))])),
                (
                    "responses",
                    json::o(vec![(
                        "200",
                        json::o(vec![("description", json::s("Success"))]),
                    )]),
                ),
            ]);
            if let Some(existing) = paths_obj.get(&key).cloned() {
                let mut existing = existing;
                existing.set(&method, op);
                paths_obj.set(&key, existing);
            } else {
                paths_obj.set(&key, json::o(vec![(method.as_str(), op)]));
            }
        }
        let doc = json::o(vec![
            ("openapi", json::s("3.1.0")),
            (
                "info",
                json::o(vec![
                    ("title", json::s("mcode server")),
                    ("version", json::s(crate::VERSION)),
                ]),
            ),
            ("paths", paths_obj),
        ]);
        Response::json_v(200, &doc)
    }
}

fn module_tag(module: &str) -> String {
    module
        .trim_start_matches("handlers/")
        .trim_end_matches("-tunnel")
        .to_string()
}
