//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/integration.rs`.
//! `server.integration`: the connectable-integration catalog and credential
//! connections. There is no sign-in: the catalog is the hosted providers in
//! providers.rs plus the local OpenAI-compatible backends, all connected by
//! API key (or the environment).
//!
//! `connect/key` checks the key against the provider's model list, then stores
//! it in `<state dir>/auth.json` (mode 0600); `integration.list` reflects it
//! back as a credential connection.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::{Arc, Mutex, OnceLock};

pub const INTEGRATION_GROUP_TAG: &str = "server.integration";

fn oauth(id: &str, label: &str) -> J {
    json::o(vec![
        ("type", json::s("oauth")),
        ("id", json::s(id)),
        ("label", json::s(label)),
    ])
}

fn key(label: &str) -> J {
    json::o(vec![("type", json::s("key")), ("label", json::s(label))])
}

fn env(names: &[&str]) -> J {
    json::o(vec![
        ("type", json::s("env")),
        ("names", J::Arr(names.iter().map(|n| json::s(n)).collect())),
    ])
}

fn integration_doc(id: &str, name: &str, methods: Vec<J>, connections: Vec<J>) -> J {
    json::o(vec![
        ("id", json::s(id)),
        ("name", json::s(name)),
        ("methods", J::Arr(methods)),
        ("connections", J::Arr(connections)),
    ])
}

/// Extra words the picker's filter matches besides the name and the id (misspellings people actually type).
fn aliases(id: &str) -> &'static [&'static str] {
    match id {
        // "logfare" is how Cloudflare and Pydantic Logfire both tend to get typed
        "cloudflare" | "logfire" => &["logfare"],
        "muse" => &["muse.ai", "meta", "muse spark"],
        "tokenrouter" => &["token router"],
        "zai" | "zai-coding" | "zhipu" => &["glm", "bigmodel"],
        "moonshot" | "moonshot-cn" => &["kimi"],
        "alibaba" | "dashscope-cn" => &["qwen", "dashscope"],
        "vercel" => &["ai gateway"],
        _ => &[],
    }
}

fn with_aliases(doc: J, id: &str) -> J {
    let extra = aliases(id);
    if extra.is_empty() {
        return doc;
    }
    match doc {
        J::Obj(mut pairs) => {
            pairs.push((
                "metadata".to_string(),
                json::o(vec![("aliases", json::s(extra.join(" ")))]),
            ));
            J::Obj(pairs)
        }
        other => other,
    }
}

/// The "add a custom provider" entry: a name and a base URL (asked as a form), then the API key.
fn custom_entry() -> J {
    let field = |key: &str, title: &str, description: &str, placeholder: &str| {
        json::o(vec![
            ("key", json::s(key)),
            ("type", json::s("string")),
            ("title", json::s(title)),
            ("description", json::s(description)),
            ("required", json::b(true)),
            ("placeholder", json::s(placeholder)),
        ])
    };
    let form = J::Arr(vec![
        field(
            "name",
            "Provider name",
            "How it is listed, e.g. My Server",
            "My provider",
        ),
        field(
            "baseUrl",
            "Base URL",
            "The OpenAI-compatible API root, e.g. https://api.example.com/v1",
            "https://api.example.com/v1",
        ),
    ]);
    let method = json::o(vec![
        ("type", json::s("key")),
        (
            "label",
            json::s("Custom provider API key (type none if it needs no key)"),
        ),
        ("form", form),
    ]);
    integration_doc(
        crate::provider::CUSTOM_ENTRY_ID,
        "Custom provider",
        vec![method],
        vec![],
    )
}

/// The catalog: the hosted providers (key or environment), the custom providers the user added, the "add a custom
/// provider" entry, then the local OpenAI-compatible backends. There is no sign-in entry: every integration here
/// connects with an API key, and the server itself asks for no login.
pub fn catalog() -> Vec<J> {
    let mut out: Vec<J> = crate::provider::all()
        .into_iter()
        .map(|spec| {
            if crate::provider::is_custom(spec.id) {
                return integration_doc(
                    spec.id,
                    spec.name,
                    vec![key(&format!("{} API key", spec.name))],
                    vec![],
                );
            }
            let label = match spec.kind {
                crate::provider::Kind::Cloudflare => {
                    "Cloudflare API token as ACCOUNT_ID:TOKEN".to_string()
                }
                _ => format!("{} API key", spec.name),
            };
            let mut env_names: Vec<&str> = spec.env.to_vec();
            if spec.kind == crate::provider::Kind::Cloudflare {
                env_names.push("CLOUDFLARE_ACCOUNT_ID");
            }
            with_aliases(
                integration_doc(
                    spec.id,
                    spec.name,
                    vec![key(&label), env(&env_names)],
                    vec![],
                ),
                spec.id,
            )
        })
        .collect();
    out.push(custom_entry());
    out.push(integration_doc(
        "ollama",
        "Ollama",
        vec![key("Ollama API key"), env(&["OLLAMA_HOST"])],
        vec![],
    ));
    out.push(integration_doc(
        "lmstudio",
        "LM Studio",
        vec![key("LM Studio API key"), env(&["LM_STUDIO_BASE_URL"])],
        vec![],
    ));
    out.push(integration_doc(
        "vllm",
        "vLLM",
        vec![key("vLLM API key"), env(&["VLLM_API_KEY"])],
        vec![],
    ));
    out
}

/// Wire shape of a stored credential connection: `Connection.CredentialInfo`.
fn credential_doc(id: &str, label: &str) -> J {
    json::o(vec![
        ("type", json::s("credential")),
        ("id", json::s(id)),
        ("label", json::s(label)),
        ("method", json::s("key")),
    ])
}

pub fn integration_list() -> Vec<J> {
    catalog()
        .into_iter()
        .map(|doc| {
            let id = doc
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !crate::provider::has_stored_key(&id) {
                return doc;
            }
            let name = doc
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&id)
                .to_string();
            let connections = vec![credential_doc(&format!("cred-{id}"), &name)];
            match &doc {
                J::Obj(pairs) => {
                    let mut out: Vec<(&str, J)> = pairs
                        .iter()
                        .filter(|(k, _)| *k != "connections")
                        .map(|(k, v)| (k.as_str(), v.clone()))
                        .collect();
                    out.push(("connections", J::Arr(connections)));
                    json::o(out)
                }
                _ => doc,
            }
        })
        .collect()
}

fn invalid(message: String) -> Response {
    Response::json(
        400,
        json::to_string(&json::o(vec![
            ("_tag", json::s("InvalidRequestError")),
            ("message", json::s(message)),
        ])),
    )
}

/// `connect/key` for the "Custom provider" entry: `answer.name`, `answer.baseUrl` and the key.
///
/// The models are fetched first (`GET <base>/models`): a wrong URL, an unreachable server or a rejected key is
/// reported where it is typed and nothing is saved. On success the provider is registered under `custom-<name>`,
/// its key stored, and its model list cached, so it shows in the provider list and the model picker at once.
fn connect_custom(body: &J, key: &str) -> Response {
    let answer = |field: &str| -> String {
        body.get("answer")
            .and_then(|a| a.get(field))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let (name, base) = (answer("name"), answer("baseUrl"));
    if name.is_empty() || base.is_empty() {
        return invalid("a custom provider needs a name and a base URL".to_string());
    }
    let spec = match crate::provider::prepare_custom(&name, &base) {
        Ok(spec) => spec,
        Err(why) => return invalid(why),
    };
    // fetch first, register after: a failed attempt leaves any provider of the same name untouched
    let (key, models) = match crate::provider::validate_key(spec, key) {
        Ok(validated) => validated,
        Err(failure) => {
            return invalid(match failure {
                crate::provider::ListError::Rejected(status) => {
                    format!("{} rejected the API key (HTTP {status})", spec.name)
                }
                crate::provider::ListError::Unsupported => {
                    format!("{} has no model list", spec.name)
                }
                crate::provider::ListError::Failed(why) => {
                    format!(
                        "could not fetch the models of {} at {}: {why}",
                        spec.name, spec.base
                    )
                }
            });
        }
    };
    if let Err(why) = crate::provider::commit_custom(spec) {
        return invalid(why);
    }
    crate::provider::remember(spec, models);
    if let Err(e) = crate::provider::store_key(spec.id, &key) {
        crate::note!("could not save the credential for {}: {e}", spec.id);
    }
    Response::empty(204)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "integration.list" => {
            crate::location::response(&dir_ref.directory, J::Arr(integration_list()))
        }
        "integration.get" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "integrationID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            match integration_list()
                .into_iter()
                .find(|p| p.get("id").and_then(|v| v.as_str()) == Some(&id))
            {
                Some(doc) => crate::location::response(&dir_ref.directory, doc),
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("IntegrationNotFoundError")),
                        ("message", json::s(format!("Integration not found: {}", id))),
                    ])),
                ),
            }
        }
        "integration.connect.key" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "integrationID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let known = catalog()
                .iter()
                .any(|d| d.get("id").and_then(|v| v.as_str()) == Some(&id));
            if !known {
                return Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("IntegrationNotFoundError")),
                        ("message", json::s(format!("Integration not found: {}", id))),
                    ])),
                );
            }
            let body_text = String::from_utf8_lossy(&req.body).to_string();
            let body = json::parse(&body_text).ok().unwrap_or(J::Obj(vec![]));
            let key = body
                .get("key")
                .or_else(|| body.get("apiKey"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if key.trim().is_empty() {
                return Response::json(
                    400,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("InvalidRequestError")),
                        (
                            "message",
                            json::s("connect/key requires a non-empty `key` field"),
                        ),
                    ])),
                );
            }
            let mut key = key.trim().to_string();
            // a custom provider: name and base URL come from the form, the models are fetched before anything is saved
            if id == crate::provider::CUSTOM_ENTRY_ID {
                return connect_custom(&body, &key);
            }
            // a hosted provider: check the key against its model list, so a wrong key is refused where it is typed
            if let Some(spec) = crate::provider::find(&id) {
                if spec.kind == crate::provider::Kind::Cloudflare
                    && crate::provider::cloudflare_parts(&key).is_none()
                {
                    return invalid(
                        "Cloudflare needs the account too: enter the key as ACCOUNT_ID:API_TOKEN"
                            .to_string(),
                    );
                }
                crate::provider::invalidate(&id);
                // try every pasted line and store the one the provider accepts, so a multi-key paste
                // never leaves a dead key in front
                match crate::provider::validate_key(spec, &key) {
                    Ok((working, models)) => {
                        key = working;
                        crate::provider::remember(spec, models);
                    }
                    Err(crate::provider::ListError::Rejected(status)) => {
                        return invalid(format!(
                            "{} rejected the API key (HTTP {status})",
                            spec.name
                        ));
                    }
                    // no list endpoint, or the provider could not be reached: keep the first key
                    Err(_) => key = crate::provider::first_key(&key),
                }
            }
            if let Err(e) = crate::provider::store_key(&id, &key) {
                crate::note!("could not save the credential for {id}: {e}");
                // the key would be lost on restart: tell the person instead of answering "connected"
                return Response::json(
                    500,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("CredentialStoreError")),
                        (
                            "message",
                            json::s(format!("Could not save the API key for {id}: {e}")),
                        ),
                    ])),
                );
            }
            // the client's `Call` expects `Reply::Empty` with status 204
            Response::empty(204)
        }
        // `DELETE /api/credential/:credentialID`: the ids this server hands out are `cred-<integration id>`
        "integration.credential.remove" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "credentialID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let integration = id.strip_prefix("cred-").unwrap_or(&id).to_string();
            if crate::provider::find(&integration).is_none()
                || !crate::provider::has_stored_key(&integration)
            {
                return Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("CredentialNotFoundError")),
                        ("message", json::s(format!("Credential not found: {id}"))),
                    ])),
                );
            }
            let result = if crate::provider::is_custom(&integration) {
                crate::provider::forget_custom(&integration)
            } else {
                crate::provider::forget_key(&integration)
            };
            if let Err(e) = result {
                crate::note!("could not remove the credential for {integration}: {e}");
            }
            Response::empty(204)
        }
        "integration.connect.external"
        | "integration.connect.command"
        | "integration.connect.oauth.complete"
        | "integration.connect.oauth.cancel"
        | "integration.wellknown.add" => Response::empty(204),
        "integration.connect.oauth.status" => Response::json(
            404,
            json::to_string(&json::o(vec![
                ("_tag", json::s("IntegrationOauthSessionNotFoundError")),
                (
                    "message",
                    json::s("No OAuth session is running for this integration"),
                ),
            ])),
        ),
        _ => Response::empty(404),
    }
}
