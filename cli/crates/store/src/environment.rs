//! Only clients connected to a local server upload their terminal environment for shells and tools.

use indexmap::IndexMap;
use mcode_api::client::Client;
use mcode_api::generated::{SessionEnvironmentInput, SessionID};

/// Variables that never leave the client: the server password, under both names.
const PRIVATE: [&str; 2] = ["MCODE_PASSWORD", "MCODE_SERVER_PASSWORD"];

/// `Env.session()`: the process environment without the password variables. Variables whose
/// name or value is not UTF-8 are skipped, as Node's `process.env` cannot hold them either.
pub fn session_environment() -> IndexMap<String, String> {
    filter(
        std::env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        }),
    )
}

/// The password filter of [`session_environment`] over any variables.
pub fn filter(variables: impl IntoIterator<Item = (String, String)>) -> IndexMap<String, String> {
    variables
        .into_iter()
        .filter(|(name, _)| !PRIVATE.contains(&name.as_str()))
        .collect()
}

/// Replaces the session's client environment (`session.environment`).
pub async fn upload(
    client: &Client,
    session: &SessionID,
    variables: IndexMap<String, String>,
) -> Result<(), mcode_api::error::Error> {
    client
        .session_environment(&SessionEnvironmentInput {
            session_id: session.clone(),
            variables,
        })
        .await
}
