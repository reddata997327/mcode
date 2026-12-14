//! Route built-in plugin requests through the same fetch interface as external plugins.

use mcode_api::client::{Body, Call};
use mcode_plugin::abi;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The fetch of `call`, as a generated builder made it. Its headers and a byte body do not cross; no builder a
/// built-in uses sets them.
pub fn fetch_of(call: Call) -> abi::Fetch {
    debug_assert!(call.headers.is_empty(), "a plugin fetch carries no headers");
    abi::Fetch::new(call.method, call.path)
        .query(call.query)
        .maybe(
            match call.body {
                Some(Body::Json(value)) => Some(value),
                _ => None,
            },
            abi::Fetch::body,
        )
}

pub fn data<T: DeserializeOwned>(reply: Result<Value, String>) -> Result<T, String> {
    #[derive(serde::Deserialize)]
    struct Data<T> {
        data: T,
    }
    serde_json::from_value::<Data<T>>(reply?)
        .map(|value| value.data)
        .map_err(|error| error.to_string())
}

pub(crate) fn call_of(fetch: abi::Fetch) -> Result<Call, String> {
    let method = ["GET", "POST", "PUT", "PATCH", "DELETE"]
        .into_iter()
        .find(|method| method.eq_ignore_ascii_case(&fetch.method))
        .ok_or_else(|| format!("unsupported method {}", fetch.method))?;
    if !fetch.path.starts_with('/') {
        return Err(format!("the path {} does not start with /", fetch.path));
    }
    let mut call = Call::new(method, fetch.path, 200, &[]);
    call.query = fetch.query;
    call.body = fetch.body.map(Body::Json);
    Ok(call)
}
