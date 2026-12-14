//! The hosted providers the server can talk to, their API keys and their models.
//!
//! * One module per provider under `provider/` — `openai.rs`, `deepseek.rs`, `anthropic.rs`, ... — each
//!   holding that provider's endpoint, key variables, model-list path and complete model catalog.
//!   Every module has a matching `provider/<id>.md` with its full details and requirements.
//! * `SPECS` is assembled from those modules; `find` looks a provider up by id and `all` adds the
//!   custom providers the user created.
//! * A key comes from the credential store (`<state dir>/auth.json`, mode 0600, written by `connect/key`)
//!   or from the provider's environment variables.
//! * The shipped catalog (`Spec::models`) is what the picker shows when the provider cannot be reached;
//!   while a key is connected the live `GET <base>/models` list is authoritative and every id it returns
//!   is enriched with the catalog's context window, output limit, modalities, tools and price.
//! * Every base URL can be overridden with `<ID>_BASE_URL` (`NVIDIA_BASE_URL`, `VERCEL_BASE_URL`, ...).
//! * Custom providers (name + base URL + API key, added from *Connect a provider*) live next to the
//!   catalog: their name and URL in `<state dir>/custom-providers.json`, their key in `auth.json`;
//!   ids are `custom-<slug>`.

#![allow(dead_code)]

use crate::fetch;
use crate::json::{self, J};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// `POST <base>/chat/completions`, `Authorization: Bearer <key>`.
    OpenAi,
    /// `POST <base>/messages`, `x-api-key: <key>`.
    Anthropic,
    /// Workers AI: an OpenAI-compatible API under the account, `ACCOUNT_ID:API_TOKEN` as the key.
    Cloudflare,
}

/// One model a provider serves: the id to send, the display name, the limits and the capabilities.
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    /// Context window (prompt + completion), in tokens.
    pub context: f64,
    /// Maximum completion tokens.
    pub output: f64,
    /// Input modalities: `text`, `image`, `pdf`, `audio`, `video`.
    pub input: &'static [&'static str],
    /// The model accepts tool definitions.
    pub tools: bool,
    /// The model exposes a reasoning/thinking mode.
    pub reasoning: bool,
    /// USD per million input tokens; none when the provider publishes no price.
    pub price_in: Option<f64>,
    /// USD per million output tokens.
    pub price_out: Option<f64>,
    /// Release date (`2025-12-11`), empty when unknown.
    pub released: &'static str,
}

/// One row of a provider's model catalog: `model!(id, name, context, output, modalities, tools,
/// reasoning, price_in, price_out, released)`. The provider files carry one line per model.
macro_rules! model {
    (
        $id:expr, $name:expr, $context:expr, $output:expr, $input:expr,
        $tools:expr, $reasoning:expr, $price_in:expr, $price_out:expr, $released:expr $(,)?
    ) => {
        $crate::provider::Model {
            id: $id,
            name: $name,
            context: $context as f64,
            output: $output as f64,
            input: $input,
            tools: $tools,
            reasoning: $reasoning,
            price_in: $price_in,
            price_out: $price_out,
            released: $released,
        }
    };
}

pub(crate) use model;

/// A provider: where it lives, how it authenticates, and what it serves.
pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub base: &'static str,
    pub env: &'static [&'static str],
    /// The model-list path under the base URL; none when the provider has no such endpoint.
    pub models_path: Option<&'static str>,
    /// The shipped model catalog, shown while the live list cannot be fetched.
    pub models: &'static [Model],
}

#[path = "provider/abacus.rs"]
mod abacus;
#[path = "provider/ai21.rs"]
mod ai21;
#[path = "provider/aihubmix.rs"]
mod aihubmix;
#[path = "provider/aimlapi.rs"]
mod aimlapi;
#[path = "provider/akash.rs"]
mod akash;
#[path = "provider/alibaba.rs"]
mod alibaba;
#[path = "provider/anthropic.rs"]
mod anthropic;
#[path = "provider/avian.rs"]
mod avian;
#[path = "provider/baseten.rs"]
mod baseten;
#[path = "provider/berget.rs"]
mod berget;
#[path = "provider/cerebras.rs"]
mod cerebras;
#[path = "provider/chutes.rs"]
mod chutes;
#[path = "provider/clarifai.rs"]
mod clarifai;
#[path = "provider/cloudflare.rs"]
mod cloudflare;
#[path = "provider/codestral.rs"]
mod codestral;
#[path = "provider/cohere.rs"]
mod cohere;
#[path = "provider/cometapi.rs"]
mod cometapi;
#[path = "provider/cortecs.rs"]
mod cortecs;
#[path = "provider/dashscope-cn.rs"]
mod dashscope_cn;
#[path = "provider/deepinfra.rs"]
mod deepinfra;
#[path = "provider/deepseek.rs"]
mod deepseek;
#[path = "provider/digitalocean.rs"]
mod digitalocean;
#[path = "provider/electronhub.rs"]
mod electronhub;
#[path = "provider/fastrouter.rs"]
mod fastrouter;
#[path = "provider/featherless.rs"]
mod featherless;
#[path = "provider/fireworks.rs"]
mod fireworks;
#[path = "provider/friendli.rs"]
mod friendli;
#[path = "provider/github-models.rs"]
mod github_models;
#[path = "provider/glama.rs"]
mod glama;
#[path = "provider/gmi.rs"]
mod gmi;
#[path = "provider/google.rs"]
mod google;
#[path = "provider/groq.rs"]
mod groq;
#[path = "provider/helicone.rs"]
mod helicone;
#[path = "provider/huggingface.rs"]
mod huggingface;
#[path = "provider/hunyuan.rs"]
mod hunyuan;
#[path = "provider/hyperbolic.rs"]
mod hyperbolic;
#[path = "provider/iflytek.rs"]
mod iflytek;
#[path = "provider/inception.rs"]
mod inception;
#[path = "provider/inference-net.rs"]
mod inference_net;
#[path = "provider/ionet.rs"]
mod ionet;
#[path = "provider/ionos.rs"]
mod ionos;
#[path = "provider/kluster.rs"]
mod kluster;
#[path = "provider/lambda.rs"]
mod lambda;
#[path = "provider/llama.rs"]
mod llama;
#[path = "provider/llmgateway.rs"]
mod llmgateway;
#[path = "provider/logfare.rs"]
mod logfare;
#[path = "provider/logfire.rs"]
mod logfire;
#[path = "provider/longcat.rs"]
mod longcat;
#[path = "provider/minimax.rs"]
mod minimax;
#[path = "provider/minimax-cn.rs"]
mod minimax_cn;
#[path = "provider/mistral.rs"]
mod mistral;
#[path = "provider/modelscope.rs"]
mod modelscope;
#[path = "provider/moonshot.rs"]
mod moonshot;
#[path = "provider/moonshot-cn.rs"]
mod moonshot_cn;
#[path = "provider/muse.rs"]
mod muse;
#[path = "provider/nano-gpt.rs"]
mod nano_gpt;
#[path = "provider/nebius.rs"]
mod nebius;
#[path = "provider/nous.rs"]
mod nous;
#[path = "provider/novita.rs"]
mod novita;
#[path = "provider/nscale.rs"]
mod nscale;
#[path = "provider/nvidia.rs"]
mod nvidia;
#[path = "provider/ollama-cloud.rs"]
mod ollama_cloud;
#[path = "provider/openai.rs"]
mod openai;
#[path = "provider/opencode-zen.rs"]
mod opencode_zen;
#[path = "provider/openrouter.rs"]
mod openrouter;
#[path = "provider/ovhcloud.rs"]
mod ovhcloud;
#[path = "provider/302ai.rs"]
mod p_302ai;
#[path = "provider/parasail.rs"]
mod parasail;
#[path = "provider/perplexity.rs"]
mod perplexity;
#[path = "provider/poe.rs"]
mod poe;
#[path = "provider/qianfan.rs"]
mod qianfan;
#[path = "provider/qiniu.rs"]
mod qiniu;
#[path = "provider/reka.rs"]
mod reka;
#[path = "provider/requesty.rs"]
mod requesty;
#[path = "provider/sambanova.rs"]
mod sambanova;
#[path = "provider/scaleway.rs"]
mod scaleway;
#[path = "provider/siliconflow.rs"]
mod siliconflow;
#[path = "provider/siliconflow-cn.rs"]
mod siliconflow_cn;
#[path = "provider/stackit.rs"]
mod stackit;
#[path = "provider/stepfun.rs"]
mod stepfun;
#[path = "provider/targon.rs"]
mod targon;
#[path = "provider/telnyx.rs"]
mod telnyx;
#[path = "provider/together.rs"]
mod together;
#[path = "provider/tokenrouter.rs"]
mod tokenrouter;
#[path = "provider/upstage.rs"]
mod upstage;
#[path = "provider/venice.rs"]
mod venice;
#[path = "provider/vercel.rs"]
mod vercel;
#[path = "provider/volcengine.rs"]
mod volcengine;
#[path = "provider/vultr.rs"]
mod vultr;
#[path = "provider/wandb.rs"]
mod wandb;
#[path = "provider/xai.rs"]
mod xai;
#[path = "provider/xiaomi.rs"]
mod xiaomi;
#[path = "provider/yi.rs"]
mod yi;
#[path = "provider/zai.rs"]
mod zai;
#[path = "provider/zai-coding.rs"]
mod zai_coding;
#[path = "provider/zenmux.rs"]
mod zenmux;
#[path = "provider/zhipu.rs"]
mod zhipu;

/// The built-in catalog, assembled from the 97 provider modules.
pub static SPECS: [Spec; 97] = [
    openai::SPEC,
    anthropic::SPEC,
    google::SPEC,
    nvidia::SPEC,
    cloudflare::SPEC,
    openrouter::SPEC,
    groq::SPEC,
    together::SPEC,
    fireworks::SPEC,
    deepseek::SPEC,
    mistral::SPEC,
    xai::SPEC,
    perplexity::SPEC,
    cohere::SPEC,
    cerebras::SPEC,
    sambanova::SPEC,
    hyperbolic::SPEC,
    deepinfra::SPEC,
    novita::SPEC,
    moonshot::SPEC,
    zai::SPEC,
    minimax::SPEC,
    alibaba::SPEC,
    baseten::SPEC,
    github_models::SPEC,
    huggingface::SPEC,
    nebius::SPEC,
    scaleway::SPEC,
    ovhcloud::SPEC,
    lambda::SPEC,
    chutes::SPEC,
    venice::SPEC,
    upstage::SPEC,
    ai21::SPEC,
    siliconflow::SPEC,
    vercel::SPEC,
    featherless::SPEC,
    tokenrouter::SPEC,
    muse::SPEC,
    logfire::SPEC,
    requesty::SPEC,
    helicone::SPEC,
    glama::SPEC,
    inception::SPEC,
    aimlapi::SPEC,
    kluster::SPEC,
    inference_net::SPEC,
    parasail::SPEC,
    friendli::SPEC,
    nscale::SPEC,
    gmi::SPEC,
    fastrouter::SPEC,
    llmgateway::SPEC,
    zenmux::SPEC,
    aihubmix::SPEC,
    p_302ai::SPEC,
    modelscope::SPEC,
    stepfun::SPEC,
    zhipu::SPEC,
    volcengine::SPEC,
    hunyuan::SPEC,
    qianfan::SPEC,
    iflytek::SPEC,
    yi::SPEC,
    minimax_cn::SPEC,
    moonshot_cn::SPEC,
    dashscope_cn::SPEC,
    siliconflow_cn::SPEC,
    zai_coding::SPEC,
    nano_gpt::SPEC,
    electronhub::SPEC,
    reka::SPEC,
    ollama_cloud::SPEC,
    opencode_zen::SPEC,
    codestral::SPEC,
    vultr::SPEC,
    akash::SPEC,
    wandb::SPEC,
    telnyx::SPEC,
    cortecs::SPEC,
    stackit::SPEC,
    ionos::SPEC,
    digitalocean::SPEC,
    poe::SPEC,
    cometapi::SPEC,
    nous::SPEC,
    avian::SPEC,
    logfare::SPEC,
    llama::SPEC,
    berget::SPEC,
    targon::SPEC,
    qiniu::SPEC,
    xiaomi::SPEC,
    longcat::SPEC,
    clarifai::SPEC,
    abacus::SPEC,
    ionet::SPEC,
];

pub fn find(id: &str) -> Option<&'static Spec> {
    SPECS
        .iter()
        .find(|s| s.id == id)
        .or_else(|| custom_specs().into_iter().find(|s| s.id == id))
}

/// The built-in catalog followed by the custom providers the user added.
pub fn all() -> Vec<&'static Spec> {
    let mut out: Vec<&'static Spec> = SPECS.iter().collect();
    out.extend(custom_specs());
    out
}

// -------------------------------------------------------------------------------------------- custom providers

/// Id prefix of every custom provider.
pub const CUSTOM_PREFIX: &str = "custom-";

/// The catalog entry that starts the "add a custom provider" flow (never stored, never listed as connected).
pub const CUSTOM_ENTRY_ID: &str = "custom";

pub fn is_custom(id: &str) -> bool {
    id.starts_with(CUSTOM_PREFIX)
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn custom_spec(id: String, name: String, base: String) -> &'static Spec {
    // custom providers are few and live as long as the server, so their strings are leaked rather than reference counted:
    // `Spec` is `'static` everywhere else (the model cache, the stream readers)
    Box::leak(Box::new(Spec {
        id: leak(id),
        name: leak(name),
        kind: Kind::OpenAi,
        base: leak(base),
        env: &[],
        models_path: Some("/models"),
        models: &[],
    }))
}

fn customs() -> &'static Mutex<Vec<&'static Spec>> {
    static CELL: OnceLock<Mutex<Vec<&'static Spec>>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut list: Vec<&'static Spec> = Vec::new();
        if let Some(J::Obj(pairs)) = std::fs::read_to_string(customs_path())
            .ok()
            .and_then(|t| json::parse(&t).ok())
        {
            for (id, entry) in pairs {
                let name = entry.get("name").and_then(|v| v.as_str());
                let base = entry.get("baseUrl").and_then(|v| v.as_str());
                if let (true, Some(name), Some(base)) = (is_custom(&id), name, base) {
                    list.push(custom_spec(id.clone(), name.to_string(), base.to_string()));
                }
            }
        }
        Mutex::new(list)
    })
}

fn customs_path() -> PathBuf {
    crate::store::Store::resolve_dir().join("custom-providers.json")
}

pub fn custom_specs() -> Vec<&'static Spec> {
    customs().lock().unwrap().clone()
}

fn save_customs(list: &[&'static Spec]) -> std::io::Result<()> {
    use std::io::Write;
    let path = customs_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut sorted: Vec<&&'static Spec> = list.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(b.id));
    let doc = J::Obj(
        sorted
            .into_iter()
            .map(|spec| {
                (
                    spec.id.to_string(),
                    json::o(vec![
                        ("name", json::s(spec.name)),
                        ("baseUrl", json::s(spec.base)),
                    ]),
                )
            })
            .collect(),
    );
    let tmp = path.with_extension("json.tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&tmp)?;
    file.write_all(json::to_string(&doc).as_bytes())?;
    file.sync_all()?;
    std::fs::rename(&tmp, &path)
}

/// `My Provider!` -> `my-provider`: lowercase letters and digits, anything else a single dash.
pub fn custom_slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-').to_string();
    slug.chars()
        .take(40)
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

/// A base URL as typed: `http(s)://host[:port][/path]`. A pasted endpoint (`.../chat/completions`, `.../models`)
/// is cut back to the base, a trailing slash is dropped.
pub fn clean_base_url(text: &str) -> Result<String, String> {
    let mut url = text.trim().trim_end_matches('/').to_string();
    for tail in ["/chat/completions", "/completions", "/models"] {
        if let Some(cut) = url.strip_suffix(tail) {
            url = cut.trim_end_matches('/').to_string();
        }
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("the base URL must start with http:// or https://")?;
    if rest.is_empty() || rest.starts_with('/') || rest.starts_with(':') {
        return Err("the base URL has no host".into());
    }
    if url.chars().any(|c| {
        c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '`' | '<' | '>' | '\\')
    }) {
        return Err("the base URL has characters a URL cannot hold".into());
    }
    Ok(url)
}

/// Checks `name` and `base` and builds the spec for a custom provider without registering it, so its models can be
/// fetched first: a failed attempt must not replace or remove a provider that already works.
pub fn prepare_custom(name: &str, base: &str) -> Result<&'static Spec, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 || name.chars().any(|c| c.is_control()) {
        return Err("give the provider a name of up to 60 characters".into());
    }
    let slug = custom_slug(name);
    if slug.is_empty() {
        return Err("the provider name needs at least one letter or digit".into());
    }
    let base = clean_base_url(base)?;
    Ok(custom_spec(
        format!("{CUSTOM_PREFIX}{slug}"),
        name.to_string(),
        base,
    ))
}

/// Registers (or replaces) a custom provider prepared by `prepare_custom`, and saves it.
pub fn commit_custom(spec: &'static Spec) -> Result<(), String> {
    let mut list = customs().lock().unwrap();
    list.retain(|s| s.id != spec.id);
    list.push(spec);
    save_customs(&list).map_err(|e| format!("could not save the custom provider: {e}"))?;
    drop(list);
    invalidate(spec.id);
    Ok(())
}

/// Removes a custom provider and its key. Built-in providers are untouched (only their key is forgotten).
pub fn forget_custom(id: &str) -> std::io::Result<()> {
    let mut list = customs().lock().unwrap();
    let before = list.len();
    list.retain(|s| s.id != id);
    if list.len() != before {
        save_customs(&list)?;
    }
    drop(list);
    forget_key(id)
}

// -------------------------------------------------------------------------------------------------- credentials

/// The credential file: `{ "<provider id>": { "key": "..." }, ... }`.
pub struct CredStore {
    path: PathBuf,
    keys: HashMap<String, String>,
}

impl CredStore {
    pub fn load(path: PathBuf) -> CredStore {
        let mut keys = HashMap::new();
        if let Some(J::Obj(pairs)) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| json::parse(&t).ok())
        {
            for (id, entry) in pairs {
                if let Some(key) = entry
                    .get("key")
                    .and_then(|k| k.as_str())
                    .filter(|k| !k.is_empty())
                {
                    keys.insert(id, key.to_string());
                }
            }
        }
        CredStore { path, keys }
    }

    pub fn get(&self, id: &str) -> Option<&String> {
        self.keys.get(id)
    }

    pub fn set(&mut self, id: &str, key: &str) -> std::io::Result<()> {
        self.keys.insert(id.to_string(), key.to_string());
        self.save()
    }

    pub fn remove(&mut self, id: &str) -> std::io::Result<()> {
        self.keys.remove(id);
        self.save()
    }

    /// Writes through a 0600 temp file and renames it into place, so a crash never leaves half a file.
    fn save(&self) -> std::io::Result<()> {
        use std::io::Write;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut ids: Vec<&String> = self.keys.keys().collect();
        ids.sort();
        let doc = J::Obj(
            ids.into_iter()
                .map(|id| (id.clone(), json::o(vec![("key", json::s(&self.keys[id]))])))
                .collect(),
        );
        let tmp = self.path.with_extension("json.tmp");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&tmp)?;
        file.write_all(json::to_string(&doc).as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, &self.path)
    }
}

fn creds() -> &'static Mutex<CredStore> {
    static CELL: OnceLock<Mutex<CredStore>> = OnceLock::new();
    CELL.get_or_init(|| {
        Mutex::new(CredStore::load(
            crate::store::Store::resolve_dir().join("auth.json"),
        ))
    })
}

fn env_var(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// The key to use for `spec`: the stored one, else the first of its environment variables that is set.
pub fn key_for(spec: &Spec) -> Option<String> {
    if let Some(key) = creds().lock().unwrap().get(spec.id) {
        return clean_key(key).map(|key| finish_key(spec, key));
    }
    spec.env
        .iter()
        .find_map(|name| env_var(name))
        .and_then(|token| clean_key(&token))
        .map(|key| finish_key(spec, key))
}

/// Every key that can be tried for `spec`: each non-empty line of the stored credential, then the
/// environment variables. A pasted multi-line value is a rotation of candidate keys, not one broken
/// key; the first one the provider accepts wins.
pub fn key_candidates(spec: &Spec) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(stored) = creds().lock().unwrap().get(spec.id) {
        lines.extend(stored.lines().map(str::to_string));
    }
    for name in spec.env {
        if let Some(value) = env_var(name) {
            lines.extend(value.lines().map(str::to_string));
        }
    }
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        if let Some(key) = clean_line(&line) {
            let key = finish_key(spec, key);
            if !out.contains(&key) {
                out.push(key);
            }
        }
    }
    out
}

/// The first key line of a value, for callers that need one key (chat sends one header).
pub fn first_key(raw: &str) -> String {
    clean_key(raw).unwrap_or_else(|| raw.trim().to_string())
}

/// Workers AI also needs the account: `CLOUDFLARE_ACCOUNT_ID` goes in front of the token.
fn finish_key(spec: &Spec, token: String) -> String {
    match spec.kind {
        Kind::Cloudflare if !token.contains(':') => match env_var("CLOUDFLARE_ACCOUNT_ID") {
            Some(account) => format!("{account}:{token}"),
            None => token,
        },
        _ => token,
    }
}

/// A key line as typed: trimmed and with a `Bearer ` prefix removed.
fn clean_line(raw: &str) -> Option<String> {
    let line = raw.trim();
    let line = line.strip_prefix("Bearer ").unwrap_or(line).trim();
    (!line.is_empty()).then(|| line.to_string())
}

fn clean_key(raw: &str) -> Option<String> {
    raw.lines().find_map(clean_line)
}

/// Where the key for `spec` comes from, for the integration list: stored keys are manageable, env ones are not.
pub fn has_stored_key(spec_id: &str) -> bool {
    creds().lock().unwrap().get(spec_id).is_some()
}

pub fn store_key(id: &str, key: &str) -> std::io::Result<()> {
    creds().lock().unwrap().set(id, key)
}

pub fn forget_key(id: &str) -> std::io::Result<()> {
    invalidate(id);
    creds().lock().unwrap().remove(id)
}

pub fn connected() -> Vec<&'static Spec> {
    all().into_iter().filter(|s| key_for(s).is_some()).collect()
}

// ------------------------------------------------------------------------------------------------------ requests

/// `(account, token)` of a Workers AI key `ACCOUNT_ID:API_TOKEN`.
pub fn cloudflare_parts(key: &str) -> Option<(&str, &str)> {
    key.split_once(':')
        .filter(|(account, token)| !account.is_empty() && !token.is_empty())
}

/// The base URL for `spec`: `<ID>_BASE_URL` wins; Workers AI gets its account filled in.
pub fn base_url(spec: &Spec, key: &str) -> Result<String, String> {
    let override_name = format!("{}_BASE_URL", spec.id.to_uppercase().replace('-', "_"));
    if let Some(url) = env_var(&override_name) {
        return Ok(url.trim_end_matches('/').to_string());
    }
    match spec.kind {
        Kind::Cloudflare => {
            let (account, _) = cloudflare_parts(key)
                .ok_or("Cloudflare needs the account too: enter the key as ACCOUNT_ID:API_TOKEN (or set CLOUDFLARE_ACCOUNT_ID)")?;
            Ok(spec.base.replace("{account}", account))
        }
        _ => Ok(spec.base.trim_end_matches('/').to_string()),
    }
}

/// The key a custom provider is given when its endpoint needs none (a local or LAN server).
pub const NO_KEY: &str = "none";

fn auth_headers(spec: &Spec, key: &str) -> Vec<(String, String)> {
    if is_custom(spec.id) && key.eq_ignore_ascii_case(NO_KEY) {
        return Vec::new();
    }
    match spec.kind {
        Kind::Anthropic => vec![
            ("x-api-key".into(), key.into()),
            ("anthropic-version".into(), "2023-06-01".into()),
        ],
        Kind::Cloudflare => {
            let token = cloudflare_parts(key).map(|(_, t)| t).unwrap_or(key);
            vec![("authorization".into(), format!("Bearer {token}"))]
        }
        Kind::OpenAi => vec![("authorization".into(), format!("Bearer {key}"))],
    }
}

// ---------------------------------------------------------------------------------------------------------- models

#[derive(Clone, Debug, PartialEq)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    /// Context window in tokens.
    pub context: f64,
    /// Maximum completion tokens.
    pub output: f64,
    /// Input modalities (`text`, `image`, ...).
    pub input: Vec<String>,
    pub tools: bool,
    pub reasoning: bool,
    /// USD per million input tokens.
    pub price_in: Option<f64>,
    /// USD per million output tokens.
    pub price_out: Option<f64>,
    /// Release date, empty when unknown.
    pub released: String,
}

impl ModelInfo {
    /// A model the catalog does not know: text in and out, tools on, default limits.
    pub fn unknown(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            context: DEFAULT_CONTEXT_LIMIT,
            output: 8192.0,
            input: vec!["text".to_string()],
            tools: true,
            reasoning: false,
            price_in: None,
            price_out: None,
            released: String::new(),
        }
    }
}

impl From<&Model> for ModelInfo {
    fn from(model: &Model) -> Self {
        Self {
            id: model.id.to_string(),
            name: model.name.to_string(),
            context: model.context,
            output: model.output,
            input: model.input.iter().map(|m| (*m).to_string()).collect(),
            tools: model.tools,
            reasoning: model.reasoning,
            price_in: model.price_in,
            price_out: model.price_out,
            released: model.released.to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Listing {
    pub models: Vec<ModelInfo>,
    /// True when the list came from the provider, false when it is the built-in fallback.
    pub live: bool,
    pub error: Option<String>,
}

#[derive(Debug)]
pub enum ListError {
    /// The provider refused the key (HTTP 401/403).
    Rejected(u16),
    /// The provider has no model-list endpoint.
    Unsupported,
    Failed(String),
}

/// Statuses worth one more attempt: the provider is rate limiting or briefly down, not refusing the
/// key. A turn that fails on one of these is retried before the error reaches the transcript.
fn transient_status(status: u16) -> bool {
    matches!(status, 408 | 425 | 429 | 500 | 502 | 503 | 504)
}

/// A provider that says it is briefly unavailable in the error body, whatever the status code.
/// TokenRouter and some gateways report a restart or overload as HTTP 400 with this text.
fn transient_body(body: &str) -> bool {
    let body = body.to_ascii_lowercase();
    [
        "temporarily unavailable",
        "temporarily overloaded",
        "service unavailable",
        "try again",
        "overloaded",
        "please retry",
    ]
    .iter()
    .any(|marker| body.contains(marker))
}

/// 400 ms, 1.2 s, 3.6 s, 8 s.
fn retry_delay(attempt: usize) -> Duration {
    Duration::from_millis((400 * 3u64.pow(attempt.saturating_sub(1) as u32)).min(8_000))
}

/// Sleeps out a retry backoff in 20 ms slices, and gives up the wait as soon as the process is asked to stop.
/// A plain `thread::sleep` here held a handler (or the catalog refresh) for its whole ladder: 13 s over four
/// attempts, during which a SIGTERM could not retire the process and the caller could not react.
fn backoff(delay: Duration) {
    let deadline = std::time::Instant::now() + delay;
    loop {
        let now = std::time::Instant::now();
        if now >= deadline || crate::lifecycle::stopping() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20).min(deadline - now));
    }
}

fn is_chat_model(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    ![
        "embed",
        "whisper",
        "tts",
        "moderation",
        "dall-e",
        "rerank",
        "transcribe",
        "-image",
        "image-",
        "audio",
        "guard",
        "stable-diffusion",
        // retrieval and detection models that answer, but not with a chat completion
        "gliner",
        "retriever",
        "clip",
        "detector",
        "segmentation",
        "depth-estimation",
        // Logfare lists it, but `/chat/completions` answers 404: it is a toy endpoint
        "8ball",
        // NVIDIA NIM lists the base code-completion model; `/chat/completions` answers 404
        "starcoder",
    ]
    .iter()
    .any(|skip| id.contains(skip))
}

/// Model ids out of the shapes providers answer with: `{data:[{id}]}` (OpenAI and most), a bare array (Together),
/// `{result:[{name}]}` (Cloudflare), `{models:[{name}]}` and ids carrying a `models/` prefix (Gemini).
pub fn parse_models(body: &str) -> Vec<ModelInfo> {
    let Ok(doc) = json::parse(body) else {
        return Vec::new();
    };
    let items: Vec<J> = match &doc {
        J::Arr(items) => items.clone(),
        _ => ["data", "result", "models"]
            .iter()
            .find_map(|key| doc.get(key).and_then(|v| v.as_arr()).map(|a| a.to_vec()))
            .unwrap_or_default(),
    };
    let mut out: Vec<ModelInfo> = Vec::new();
    for item in &items {
        // Workers AI items carry a UUID `id` next to the real model name (`@cf/...`): the name is the id to use
        let cloudflare_name = item
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|n| n.starts_with("@cf/") || n.starts_with("@hf/"));
        let id = item
            .as_str()
            .or(cloudflare_name)
            .or_else(|| item.get("id").and_then(|v| v.as_str()))
            .or_else(|| item.get("name").and_then(|v| v.as_str()));
        let Some(id) = id else { continue };
        let id = id.strip_prefix("models/").unwrap_or(id);
        if id.is_empty() || !is_chat_model(id) || out.iter().any(|m| m.id == id) {
            continue;
        }
        let name = item
            .get("display_name")
            .and_then(|v| v.as_str())
            .unwrap_or(id);
        out.push(ModelInfo::unknown(id, name));
        if out.len() >= 500 {
            break;
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Fetches the model list from the provider, trying every non-empty line of `key` in order.
pub fn fetch_live(spec: &Spec, key: &str) -> Result<Vec<ModelInfo>, ListError> {
    let candidates: Vec<String> = key.lines().filter_map(clean_line).collect();
    fetch_live_keys(spec, &candidates)
}

/// Tries each candidate key until one is accepted, returning the key that worked and its model list,
/// so `connect/key` stores the usable key instead of a dead one from a multi-line paste.
pub fn validate_key(spec: &Spec, raw: &str) -> Result<(String, Vec<ModelInfo>), ListError> {
    let candidates: Vec<String> = raw.lines().filter_map(clean_line).collect();
    if candidates.is_empty() {
        return Err(ListError::Rejected(401));
    }
    let mut last = ListError::Rejected(401);
    for candidate in candidates {
        let key = finish_key(spec, candidate);
        match fetch_live_one(spec, &key) {
            Ok(models) => return Ok((key, models)),
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn fetch_live_keys(spec: &Spec, candidates: &[String]) -> Result<Vec<ModelInfo>, ListError> {
    if candidates.is_empty() {
        return Err(ListError::Rejected(401));
    }
    let mut last = ListError::Rejected(401);
    for candidate in candidates {
        match fetch_live_one(spec, candidate) {
            Ok(models) => return Ok(models),
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// One model-list request with one key.
fn fetch_live_one(spec: &Spec, key: &str) -> Result<Vec<ModelInfo>, ListError> {
    let Some(path) = spec.models_path else {
        return Err(ListError::Unsupported);
    };
    let url = format!(
        "{}{}",
        base_url(spec, key).map_err(ListError::Failed)?,
        path
    );
    let reply = fetch::request(
        "GET",
        &url,
        &auth_headers(spec, key),
        None,
        Duration::from_secs(12),
    )
    .map_err(ListError::Failed)?;
    match reply.status {
        401 | 403 => Err(ListError::Rejected(reply.status)),
        200..=299 => {
            let models = parse_models(&reply.body);
            if models.is_empty() {
                Err(ListError::Failed(
                    "the provider's model list was empty or not understood".into(),
                ))
            } else {
                Ok(models)
            }
        }
        status => Err(ListError::Failed(format!(
            "HTTP {status}: {}",
            error_message(&reply.body)
        ))),
    }
}

/// The shipped catalog as `ModelInfo`: what the picker shows while the live list is unreachable.
fn catalog_models(spec: &Spec) -> Vec<ModelInfo> {
    spec.models.iter().map(ModelInfo::from).collect()
}

/// Fills live model ids with the catalog's metadata. Ids the catalog knows keep the provider's own
/// display name; ids it does not know stay as they came, with default limits.
fn enrich(spec: &Spec, models: Vec<ModelInfo>) -> Vec<ModelInfo> {
    models
        .into_iter()
        .map(|live| {
            spec.models
                .iter()
                .find(|model| model.id.eq_ignore_ascii_case(&live.id))
                .map(|model| {
                    let mut info = ModelInfo::from(model);
                    info.name = live.name.clone();
                    info
                })
                .unwrap_or(live)
        })
        .collect()
}

/// The catalog entry for one model id, or a default entry when the catalog does not know it.
pub fn model_info(provider: &str, id: &str) -> ModelInfo {
    find(provider)
        .and_then(|spec| {
            spec.models
                .iter()
                .find(|model| model.id.eq_ignore_ascii_case(id))
        })
        .map(ModelInfo::from)
        .unwrap_or_else(|| ModelInfo::unknown(id, id))
}

/// The context window (prompt + completion, in tokens) of the model families this server
/// knows. Providers' `/models` endpoints do not report limits, so the model catalog uses
/// this table and falls back to `DEFAULT_CONTEXT_LIMIT` for unknown ids.
pub const DEFAULT_CONTEXT_LIMIT: f64 = 131_072.0;

pub fn model_context_limit(provider: &str, id: &str) -> f64 {
    // `MCODE_CONTEXT_LIMIT` pins the window (a proxy or a self-hosted model may serve less than
    // the catalog claims), and makes compaction testable end to end.
    if let Ok(raw) = std::env::var("MCODE_CONTEXT_LIMIT") {
        if let Ok(limit) = raw.trim().parse::<f64>() {
            if limit >= 1024.0 {
                return limit;
            }
        }
    }
    if let Some(spec) = find(provider) {
        if let Some(model) = spec
            .models
            .iter()
            .find(|model| model.id.eq_ignore_ascii_case(id))
        {
            return model.context;
        }
    }
    let id = id.to_ascii_lowercase();
    let _ = provider;
    const KNOWN: &[(&str, f64)] = &[
        // NVIDIA NIM catalog and other OpenAI-compatible hosts of open models
        ("llama-3.1", 131_072.0),
        ("llama-3.3", 131_072.0),
        ("llama-4", 131_072.0),
        ("nemotron", 131_072.0),
        ("deepseek-r1", 131_072.0),
        ("deepseek-v3", 131_072.0),
        ("deepseek-reasoner", 131_072.0),
        ("deepseek-chat", 131_072.0),
        ("mistral-large", 131_072.0),
        ("mistral-medium", 131_072.0),
        ("mistral-small", 131_072.0),
        ("kimi", 131_072.0),
        ("glm-4", 131_072.0),
        ("gpt-oss", 131_072.0),
        ("qwen3-coder", 262_144.0),
        ("qwen3", 131_072.0),
        ("qwen2.5", 131_072.0),
        ("gpt-4o", 128_000.0),
        ("gpt-4.1", 1_047_576.0),
        ("gpt-4-turbo", 128_000.0),
        ("o3", 200_000.0),
        ("o4-mini", 200_000.0),
        ("claude", 200_000.0),
        ("gemini-2.5", 1_048_576.0),
        ("gemini-2.0", 1_048_576.0),
        ("gemini", 128_000.0),
        ("grok", 131_072.0),
        ("minimax", 1_000_000.0),
    ];
    KNOWN
        .iter()
        .find(|(needle, _)| id.contains(needle))
        .map(|(_, limit)| *limit)
        .unwrap_or(DEFAULT_CONTEXT_LIMIT)
}

struct Cached {
    at: Instant,
    listing: Listing,
}

fn cache() -> &'static Mutex<HashMap<&'static str, Cached>> {
    static CELL: OnceLock<Mutex<HashMap<&'static str, Cached>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn invalidate(id: &str) {
    lock(cache()).retain(|k, _| *k != id);
}

/// Primes the cache with a listing fetched elsewhere (a validated `connect/key`).
pub fn remember(spec: &'static Spec, models: Vec<ModelInfo>) {
    lock(cache()).insert(
        spec.id,
        Cached {
            at: Instant::now(),
            listing: Listing {
                models,
                live: true,
                error: None,
            },
        },
    );
}

/// Lock a mutex, ignoring poisoning: a panicked thread must not turn every later model listing into
/// a panic (the data is still consistent enough to serve a cached list).
fn lock<T>(m: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Providers with a background refresh in flight. At most one per provider: without this, a stale
/// entry made every `listing` call spawn a thread whose closure called `listing` again, which spawned
/// another thread — an endless chain that never performed the fetch. That burned ~4 cores for hours,
/// grew to the thread limit (`failed to spawn thread: EAGAIN`) and panicked panic messages into
/// `server.log`.
#[cfg(test)]
static REFRESH_STARTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn refreshing() -> &'static Mutex<std::collections::HashSet<&'static str>> {
    static CELL: OnceLock<Mutex<std::collections::HashSet<&'static str>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(std::collections::HashSet::new()))
}

/// Fetches one provider's model list and stores it in the cache. Deliberately does not call
/// `listing`, so the background refresh path can never recurse.
fn refresh(spec: &'static Spec) -> Option<Listing> {
    let keys = key_candidates(spec);
    if keys.is_empty() {
        return None;
    }
    let listing = match fetch_live_keys(spec, &keys) {
        Ok(models) => Listing {
            models: enrich(spec, models),
            live: true,
            error: None,
        },
        Err(ListError::Unsupported) => Listing {
            models: catalog_models(spec),
            live: false,
            error: None,
        },
        Err(ListError::Rejected(status)) => Listing {
            models: catalog_models(spec),
            live: false,
            error: Some(format!(
                "{} rejected the API key (HTTP {status})",
                spec.name
            )),
        },
        Err(ListError::Failed(why)) => Listing {
            models: catalog_models(spec),
            live: false,
            error: Some(why),
        },
    };
    lock(cache()).insert(
        spec.id,
        Cached {
            at: Instant::now(),
            listing: listing.clone(),
        },
    );
    Some(listing)
}

/// Starts one background refresh for `spec` unless one is already running. A failed spawn (thread
/// limit, EAGAIN) clears the guard and returns instead of panicking inside `std::thread::spawn`.
fn start_refresh(spec: &'static Spec) {
    if !lock(refreshing()).insert(spec.id) {
        return;
    }
    #[cfg(test)]
    REFRESH_STARTS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("provider-refresh".to_string())
        .spawn(move || {
            let _ = refresh(spec);
            lock(refreshing()).remove(&spec.id);
        });
    if spawned.is_err() {
        lock(refreshing()).remove(&spec.id);
    }
}

/// The models of a connected provider: the cached live list (10 minutes), else a fresh fetch, else the fallback list
/// with the reason the live one could not be had. None when the provider has no key.
pub fn listing(spec: &'static Spec) -> Option<Listing> {
    if key_candidates(spec).is_empty() {
        return None;
    }
    let cached = lock(cache())
        .get(spec.id)
        .map(|hit| (hit.at, hit.listing.clone()));
    if let Some((at, stale)) = cached {
        let ttl = if stale.live {
            Duration::from_secs(600)
        } else {
            Duration::from_secs(30)
        };
        if at.elapsed() < ttl {
            return Some(stale);
        }
        // stale: answer from the cache now and refresh behind the request, so a slow provider
        // never delays the picker
        start_refresh(spec);
        return Some(stale);
    }
    refresh(spec)
}

/// Every connected provider with its models. Providers not cached yet are fetched in parallel.
pub fn listings() -> Vec<(&'static Spec, Listing)> {
    let specs = connected();
    let mut out: Vec<Option<Listing>> = vec![None; specs.len()];
    std::thread::scope(|scope| {
        let handles: Vec<_> = specs
            .iter()
            .map(|spec| {
                let spec: &'static Spec = *spec;
                scope.spawn(move || listing(spec))
            })
            .collect();
        for (slot, handle) in out.iter_mut().zip(handles) {
            *slot = handle.join().ok().flatten();
        }
    });
    specs
        .into_iter()
        .zip(out)
        .filter_map(|(spec, listing)| listing.map(|l| (spec, l)))
        .collect()
}

/// Fetches every connected provider's model list in the background. Called once on boot so the first
/// model picker is rendered from the cache instead of waiting on the network.
pub fn warm() {
    std::thread::spawn(|| {
        let _ = listings();
    });
}

/// The model a new session starts on when none is chosen: the first model of the first connected provider.
/// How good a model is as the default: a chat-capable family first, then tool and reasoning
/// support. `/models` is often alphabetical, so "first id" is not a choice.
fn default_rank(model: &ModelInfo) -> i32 {
    const PREFERRED: &[&str] = &[
        "deepseek-v4.1-flash",
        "deepseek",
        "nemotron-3.5-lightning",
        "nemotron",
        "kimi",
        "qwen",
        "llama-3.3",
        "llama",
        "mistral-large",
        "glm",
        "gemma",
    ];
    let id = model.id.to_ascii_lowercase();
    let mut score = 0;
    for (rank, needle) in PREFERRED.iter().enumerate() {
        if id.contains(needle) {
            // the family dominates: a small 404-free deepseek beats a huge model outside the list
            score += (PREFERRED.len() - rank) as i32 * 100;
            break;
        }
    }
    if model.tools {
        score += 15;
    }
    if model.reasoning {
        score += 5;
    }
    if model.context >= 100_000.0 {
        score += 3;
    }
    score
}

/// The best chat model of `spec` for a fresh session.
pub fn best_model(spec: &'static Spec) -> Option<ModelInfo> {
    listing(spec)?
        .models
        .into_iter()
        .filter(|m| m.input.iter().any(|input| input == "text"))
        .max_by_key(default_rank)
}

/// The default provider and model: the best chat model across every connected provider, not the
/// alphabetically first id of the first provider (that was a 404 on NVIDIA).
pub fn default_choice() -> Option<(String, String)> {
    let mut best: Option<(&'static Spec, ModelInfo, i32)> = None;
    for (spec, listing) in listings() {
        for model in listing.models {
            if !model.input.iter().any(|input| input == "text") {
                continue;
            }
            let score = default_rank(&model);
            if best
                .as_ref()
                .map(|(_, _, current)| score > *current)
                .unwrap_or(true)
            {
                best = Some((spec, model, score));
            }
        }
    }
    best.map(|(spec, model, _)| (spec.id.to_string(), model.id))
}

// ---------------------------------------------------------------------------------------------------------- chat

pub fn error_message(body: &str) -> String {
    let text = json::parse(body).ok().and_then(|doc| {
        let error = doc.get("error")?;
        error
            .get("message")
            .and_then(|m| m.as_str())
            .or_else(|| error.as_str())
            .map(str::to_string)
            .or_else(|| {
                doc.get("message")
                    .and_then(|m| m.as_str())
                    .map(str::to_string)
            })
    });
    // an HTML error page (a wrong base URL, a proxy) is not worth showing
    let text = text.unwrap_or_else(|| {
        let body = body.trim();
        if body.starts_with('<') {
            "the reply was not JSON".to_string()
        } else {
            body.chars().take(300).collect()
        }
    });
    if text.is_empty() {
        "no details".into()
    } else {
        text
    }
}

/// One non-streaming completion. `messages` are `{role, content}` objects.
pub fn chat(spec: &Spec, key: &str, model: &str, messages: &[J]) -> Result<String, String> {
    let base = base_url(spec, key)?;
    let (url, body) = match spec.kind {
        Kind::Anthropic => (
            format!("{base}/messages"),
            json::o(vec![
                ("model", json::s(model)),
                ("max_tokens", json::n(8192.0)),
                ("messages", J::Arr(messages.to_vec())),
            ]),
        ),
        Kind::Cloudflare => (
            format!("{base}/v1/chat/completions"),
            json::o(vec![
                ("model", json::s(model)),
                ("messages", J::Arr(messages.to_vec())),
                ("stream", json::b(false)),
            ]),
        ),
        Kind::OpenAi => (
            format!("{base}/chat/completions"),
            json::o(vec![
                ("model", json::s(model)),
                ("messages", J::Arr(messages.to_vec())),
                ("stream", json::b(false)),
            ]),
        ),
    };
    let payload = json::to_string(&body);
    let mut attempt = 0usize;
    let reply = loop {
        match fetch::request(
            "POST",
            &url,
            &auth_headers(spec, key),
            Some(&payload),
            Duration::from_secs(fetch::DEFAULT_TIMEOUT_SECS),
        ) {
            Ok(reply) if (200..300).contains(&reply.status) => break reply,
            Ok(reply) if transient_status(reply.status) && attempt < 2 => {
                attempt += 1;
                backoff(retry_delay(attempt));
            }
            Ok(reply) => {
                return Err(format!(
                    "{} answered HTTP {}: {}",
                    spec.name,
                    reply.status,
                    error_message(&reply.body)
                ));
            }
            // Two retries, not four: the ladder past that is 3.6 s and 8 s of a caller's time spent on a
            // transport that is already down, and the caller has no way to see those seconds as anything but
            // a hang. The streaming path behind a real turn still retries further, where the operator can stop it.
            Err(error) if attempt < 2 => {
                let _ = error;
                attempt += 1;
                backoff(retry_delay(attempt));
            }
            Err(error) => return Err(format!("{}: {error}", spec.name)),
        }
    };
    reply_text(&reply.body).ok_or_else(|| format!("{} answered, but without any text", spec.name))
}

/// The assistant text out of an OpenAI (`choices[0].message.content`) or Anthropic (`content[].text`) reply.
pub fn reply_text(body: &str) -> Option<String> {
    let doc = json::parse(body).ok()?;
    if let Some(content) = doc
        .get("choices")
        .and_then(|c| c.as_arr())
        .and_then(|c| c.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
    {
        if let Some(text) = content.as_str() {
            return Some(text.to_string());
        }
        if let Some(parts) = content.as_arr() {
            let text: String = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                .collect();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    let text: String = doc
        .get("content")
        .and_then(|c| c.as_arr())?
        .iter()
        .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
        .collect();
    (!text.is_empty()).then_some(text)
}

// ------------------------------------------------------------------------------------------- streaming chat

/// One tool call accumulated from a stream (native `tool_calls` deltas).
#[derive(Debug, Clone, Default)]
pub struct ToolCallAcc {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// Everything one streamed completion produced.
#[derive(Debug, Clone, Default)]
pub struct StreamOutcome {
    pub text: String,
    pub reasoning: String,
    pub calls: Vec<ToolCallAcc>,
    /// The provider's finish reason (`stop`, `tool_calls`, `length`, ...), or `stop` when it sent none.
    pub finish: String,
    pub input_tokens: f64,
    pub output_tokens: f64,
    /// Tokens the model spent on reasoning (`completion_tokens_details.reasoning_tokens` on OpenAI-compatible
    /// APIs; Anthropic counts thinking output inside `output_tokens`, so this stays 0 there).
    pub reasoning_tokens: f64,
    /// Prompt tokens served from the provider's cache (`prompt_tokens_details.cached_tokens`,
    /// Anthropic `cache_read_input_tokens`).
    pub cache_read: f64,
    /// Prompt tokens written into the provider's cache (Anthropic `cache_creation_input_tokens`).
    pub cache_write: f64,
    /// Whether `input_tokens` already counts the cached prompt tokens, as an OpenAI-compatible
    /// `prompt_tokens` does and Anthropic's `input_tokens` does not. The window, the sidebar and the
    /// estimate calibration add the cache counters only when this is false.
    pub prompt_includes_cache: bool,
}

/// A live piece of the reply, handed to the caller's callback as it arrives.
#[derive(Debug, Clone)]
pub enum StreamDelta {
    Text(String),
    Reasoning(String),
    ToolCall {
        index: usize,
        id: String,
        name: String,
        arguments_delta: String,
    },
}

/// One streamed chat completion over SSE (`stream: true`). `tools` is the OpenAI-shaped tools array (it is
/// converted for Anthropic); `abort` is the handle the session's interrupt fires; `on` receives every delta
/// as it arrives and returns false to stop reading — the transport is aborted at once, which is what a
/// session interrupt does to the in-flight request.
pub fn chat_stream(
    spec: &Spec,
    key: &str,
    model: &str,
    system: Option<&str>,
    messages: &[J],
    tools: Option<&J>,
    abort: &std::sync::Arc<fetch::Aborter>,
    on: &mut dyn FnMut(&StreamDelta) -> bool,
) -> Result<StreamOutcome, String> {
    let base = base_url(spec, key)?;
    let (url, body) = match spec.kind {
        Kind::Anthropic => (
            format!("{base}/messages"),
            anthropic_body(model, system, messages, tools),
        ),
        _ => (
            match spec.kind {
                Kind::Cloudflare => format!("{base}/v1/chat/completions"),
                _ => format!("{base}/chat/completions"),
            },
            openai_body(model, system, messages, tools, true),
        ),
    };
    let payload = json::to_string(&body);
    let mut attempt = 0usize;
    let mut stream = loop {
        match fetch::stream_request(
            "POST",
            &url,
            &auth_headers(spec, key),
            Some(&payload),
            std::time::Duration::from_secs(900),
            abort,
        ) {
            Ok((status, stream)) if (200..300).contains(&status) => break stream,
            Ok((status, mut stream)) => {
                // the whole error body arrives as the stream; collect it for the message
                let mut body_text = String::new();
                while let Some(line) = stream.next_line() {
                    body_text.push_str(&line);
                    if body_text.len() > 8 * 1024 {
                        break;
                    }
                }
                if (transient_status(status) || transient_body(&body_text)) && attempt < 4 {
                    attempt += 1;
                    backoff(retry_delay(attempt));
                    continue;
                }
                return Err(format!(
                    "{} answered HTTP {}: {}",
                    spec.name,
                    status,
                    error_message(&body_text)
                ));
            }
            Err(error) if attempt < 2 => {
                let _ = error;
                attempt += 1;
                backoff(retry_delay(attempt));
            }
            Err(error) => return Err(format!("{}: {error}", spec.name)),
        }
    };

    let mut outcome = StreamOutcome {
        finish: "stop".into(),
        prompt_includes_cache: !matches!(spec.kind, Kind::Anthropic),
        ..Default::default()
    };
    match spec.kind {
        Kind::Anthropic => read_anthropic_sse(&mut stream, &mut outcome, on)?,
        _ => read_openai_sse(&mut stream, &mut outcome, on)?,
    }
    if !outcome.text.is_empty() || !outcome.calls.is_empty() {
        Ok(outcome)
    } else {
        Err(format!(
            "{} answered, but without any text or tool calls",
            spec.name
        ))
    }
}

/// One streamed chat completion from a local OpenAI-compatible target (Ollama :11434, LM Studio :1234,
/// vLLM :8000, or the configured probe URL).
pub fn local_chat_stream(
    target: &fetch::FetchTarget,
    model: &str,
    system: Option<&str>,
    messages: &[J],
    tools: Option<&J>,
    abort: &std::sync::Arc<fetch::Aborter>,
    on: &mut dyn FnMut(&StreamDelta) -> bool,
) -> Result<StreamOutcome, String> {
    let url = format!(
        "http://{}:{}{}/chat/completions",
        target.host, target.port, target.base_path
    );
    // local backends vary on `stream_options`; the hosted path is the one that
    // guarantees the usage chunk
    let body = openai_body(model, system, messages, tools, false);
    let (status, mut stream) = fetch::stream_request(
        "POST",
        &url,
        &[],
        Some(&json::to_string(&body)),
        std::time::Duration::from_secs(900),
        abort,
    )
    .map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        let mut body_text = String::new();
        while let Some(line) = stream.next_line() {
            body_text.push_str(&line);
            if body_text.len() > 8 * 1024 {
                break;
            }
        }
        return Err(format!("HTTP {status}: {}", error_message(&body_text)));
    }
    let mut outcome = StreamOutcome {
        finish: "stop".into(),
        prompt_includes_cache: true,
        ..Default::default()
    };
    read_openai_sse(&mut stream, &mut outcome, on)?;
    if !outcome.text.is_empty() || !outcome.calls.is_empty() {
        Ok(outcome)
    } else {
        Err("the local provider answered, but without any text or tool calls".to_string())
    }
}

/// The protocol messages that carry one step's tool results into the next request. Native calls go back in
/// the provider's own shape (`role: tool` for OpenAI-style APIs, `tool_result` blocks for Anthropic); markup
/// calls (which the provider never knew about) go back as user text, which every protocol accepts.
pub fn tool_followups(
    kind: Kind,
    assistant_text: &str,
    native: &[(ToolCallAcc, Result<String, String>)],
    markup: &[(crate::tools::Call, Result<String, String>)],
) -> Vec<J> {
    let mut out: Vec<J> = Vec::new();
    if kind == Kind::Anthropic {
        if !native.is_empty() {
            let mut blocks: Vec<J> = Vec::new();
            if !assistant_text.trim().is_empty() {
                blocks.push(json::o(vec![
                    ("type", json::s("text")),
                    ("text", json::s(assistant_text)),
                ]));
            }
            for (call, _) in native {
                let arguments = crate::compact::clip_arguments(&call.arguments);
                let input = json::parse(&arguments).unwrap_or_else(|_| J::Obj(vec![]));
                blocks.push(json::o(vec![
                    ("type", json::s("tool_use")),
                    ("id", json::s(&call.id)),
                    ("name", json::s(&call.name)),
                    ("input", input),
                ]));
            }
            out.push(json::o(vec![
                ("role", json::s("assistant")),
                ("content", J::Arr(blocks)),
            ]));
            let results: Vec<J> = native
                .iter()
                .map(|(call, result)| {
                    let text = result_text(result);
                    json::o(vec![
                        ("type", json::s("tool_result")),
                        ("tool_use_id", json::s(&call.id)),
                        (
                            "content",
                            J::Arr(vec![json::o(vec![
                                ("type", json::s("text")),
                                ("text", json::s(&text)),
                            ])]),
                        ),
                    ])
                })
                .collect();
            out.push(json::o(vec![
                ("role", json::s("user")),
                ("content", J::Arr(results)),
            ]));
        }
        for (call, result) in markup {
            let text = format!("[tool {} result]\n{}", call.name, result_text(result));
            out.push(json::o(vec![
                ("role", json::s("user")),
                ("content", json::s(&text)),
            ]));
        }
        return out;
    }
    // OpenAI shape (also Cloudflare and the local targets)
    if !native.is_empty() {
        let calls: Vec<J> = native
            .iter()
            .map(|(call, _)| {
                json::o(vec![
                    ("id", json::s(&call.id)),
                    ("type", json::s("function")),
                    (
                        "function",
                        json::o(vec![
                            ("name", json::s(&call.name)),
                            (
                                "arguments",
                                json::s(crate::compact::clip_arguments(&call.arguments)),
                            ),
                        ]),
                    ),
                ])
            })
            .collect();
        let content = if assistant_text.trim().is_empty() {
            J::Null
        } else {
            json::s(assistant_text)
        };
        out.push(json::o(vec![
            ("role", json::s("assistant")),
            ("content", content),
            ("tool_calls", J::Arr(calls)),
        ]));
        for (call, result) in native {
            out.push(json::o(vec![
                ("role", json::s("tool")),
                ("tool_call_id", json::s(&call.id)),
                ("content", json::s(&result_text(result))),
            ]));
        }
    }
    for (call, result) in markup {
        let text = format!("[tool {} result]\n{}", call.name, result_text(result));
        out.push(json::o(vec![
            ("role", json::s("user")),
            ("content", json::s(&text)),
        ]));
    }
    out
}

/// The text a tool result carries into the next request (an error is still text the model can read).
pub fn result_text(result: &Result<String, String>) -> String {
    match result {
        Ok(text) => text.clone(),
        Err(why) => format!("[error] {why}"),
    }
}

pub fn openai_body(
    model: &str,
    system: Option<&str>,
    messages: &[J],
    tools: Option<&J>,
    include_usage: bool,
) -> J {
    let mut msg_list: Vec<J> = Vec::new();
    if let Some(system) = system.filter(|s| !s.trim().is_empty()) {
        msg_list.push(json::o(vec![
            ("role", json::s("system")),
            ("content", json::s(system)),
        ]));
    }
    msg_list.extend(messages.iter().cloned());
    let mut pairs = vec![
        ("model", json::s(model)),
        ("messages", J::Arr(msg_list)),
        ("stream", json::b(true)),
    ];
    if include_usage {
        // OpenAI's `stream_options.include_usage`: the final SSE chunk then carries a real
        // `usage` object (prompt/completion tokens plus the cache and reasoning details).
        pairs.push((
            "stream_options",
            json::o(vec![("include_usage", json::b(true))]),
        ));
    }
    if let Some(tools) = tools.filter(|t| matches!(t, J::Arr(items) if !items.is_empty())) {
        pairs.push(("tools", tools.clone()));
        pairs.push(("tool_choice", json::s("auto")));
    }
    json::obj_owned(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// One OpenAI-shaped tool (`{type:function, function:{name, description, parameters}}`) in the Anthropic shape
/// (`{name, description, input_schema}`). A tool that is already in the Anthropic shape is passed through.
fn anthropic_tool(tool: &J) -> J {
    let Some(function) = tool.get("function") else {
        return tool.clone();
    };
    let name = function
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let description = function
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let schema = function
        .get("parameters")
        .cloned()
        .filter(|p| !matches!(p, J::Null))
        .unwrap_or_else(|| {
            json::o(vec![
                ("type", json::s("object")),
                ("properties", J::Obj(vec![])),
            ])
        });
    json::o(vec![
        ("name", json::s(name)),
        ("description", json::s(description)),
        ("input_schema", schema),
    ])
}

fn anthropic_body(model: &str, system: Option<&str>, messages: &[J], tools: Option<&J>) -> J {
    let mut pairs = vec![
        ("model", json::s(model)),
        ("max_tokens", json::n(8192.0)),
        ("stream", json::b(true)),
    ];
    if let Some(system) = system.filter(|s| !s.trim().is_empty()) {
        pairs.push(("system", json::s(system)));
    }
    pairs.push(("messages", J::Arr(messages.to_vec())));
    if let Some(J::Arr(items)) = tools.filter(|t| matches!(t, J::Arr(items) if !items.is_empty())) {
        pairs.push(("tools", J::Arr(items.iter().map(anthropic_tool).collect())));
    }
    json::obj_owned(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// One `data:` payload line of an SSE stream (comments and blanks skipped, `event:` lines ignored).
fn sse_data(line: &str) -> Option<&str> {
    let line = line.trim();
    if line.is_empty() || line.starts_with(':') || line.starts_with("event:") {
        return None;
    }
    line.strip_prefix("data:")
        .map(|rest| rest.trim_start())
        .filter(|rest| !rest.is_empty())
}

pub fn read_openai_sse(
    stream: &mut fetch::Stream,
    outcome: &mut StreamOutcome,
    on: &mut dyn FnMut(&StreamDelta) -> bool,
) -> Result<(), String> {
    let mut alive = true;
    while let Some(line) = stream.next_line() {
        let Some(data) = sse_data(line.trim()) else {
            continue;
        };
        if data == "[DONE]" {
            break;
        }
        let Ok(doc) = json::parse(data) else { continue };
        if doc.get("error").is_some() {
            return Err(error_message(data));
        }
        if let Some(usage) = doc.get("usage").filter(|u| !matches!(u, J::Null)) {
            outcome.input_tokens = usage
                .get("prompt_tokens")
                .and_then(|v| v.as_f64())
                .unwrap_or(outcome.input_tokens);
            outcome.output_tokens = usage
                .get("completion_tokens")
                .and_then(|v| v.as_f64())
                .unwrap_or(outcome.output_tokens);
            // optional detail blocks; absent on most providers, which keeps the counters at 0
            if let Some(details) = usage
                .get("prompt_tokens_details")
                .filter(|d| !matches!(d, J::Null))
            {
                outcome.cache_read = details
                    .get("cached_tokens")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(outcome.cache_read);
            }
            if let Some(details) = usage
                .get("completion_tokens_details")
                .filter(|d| !matches!(d, J::Null))
            {
                outcome.reasoning_tokens = details
                    .get("reasoning_tokens")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(outcome.reasoning_tokens);
            }
        }
        let Some(choice) = doc
            .get("choices")
            .and_then(|c| c.as_arr())
            .and_then(|c| c.first())
            .cloned()
        else {
            continue;
        };
        if let Some(finish) = choice.get("finish_reason").and_then(|v| v.as_str()) {
            if !finish.is_empty() && finish != "null" {
                outcome.finish = finish.to_string();
            }
        }
        let Some(delta) = choice.get("delta") else {
            continue;
        };
        if let Some(reasoning) = delta
            .get("reasoning_content")
            .and_then(|v| v.as_str())
            .or_else(|| delta.get("reasoning").and_then(|v| v.as_str()))
        {
            if !reasoning.is_empty() {
                outcome.reasoning.push_str(reasoning);
                alive = alive && on(&StreamDelta::Reasoning(reasoning.to_string()));
            }
        }
        if let Some(content) = delta.get("content").and_then(|v| v.as_str()) {
            if !content.is_empty() {
                outcome.text.push_str(content);
                alive = alive && on(&StreamDelta::Text(content.to_string()));
            }
        }
        if let Some(tool_calls) = delta.get("tool_calls").and_then(|v| v.as_arr()) {
            for call in tool_calls {
                let index = match call.get("index").and_then(|v| v.as_f64()) {
                    Some(i) => i as usize,
                    None => {
                        // Some OpenAI-compatible providers send no `index`. The delta then belongs
                        // to the call already being accumulated; a delta that carries a new id
                        // starts the next one. The old `unwrap_or(0.0)` merged every parallel call
                        // of such a provider into slot 0, concatenating their arguments into one
                        // invalid payload.
                        let id = call.get("id").and_then(|v| v.as_str()).unwrap_or("");
                        let new_call = !id.is_empty()
                            && outcome
                                .calls
                                .last()
                                .is_some_and(|slot| !slot.id.is_empty() && slot.id != id);
                        if new_call {
                            outcome.calls.len()
                        } else if outcome.calls.is_empty() {
                            0
                        } else {
                            outcome.calls.len() - 1
                        }
                    }
                };
                while outcome.calls.len() <= index {
                    outcome.calls.push(ToolCallAcc::default());
                }
                let slot = &mut outcome.calls[index];
                if let Some(id) = call.get("id").and_then(|v| v.as_str()) {
                    if !id.is_empty() {
                        slot.id = id.to_string();
                    }
                }
                if let Some(function) = call.get("function") {
                    if let Some(name) = function.get("name").and_then(|v| v.as_str()) {
                        if !name.is_empty() {
                            slot.name = name.to_string();
                        }
                    }
                    if let Some(arguments) = function.get("arguments").and_then(|v| v.as_str()) {
                        slot.arguments.push_str(arguments);
                    }
                }
                alive = alive
                    && on(&StreamDelta::ToolCall {
                        index,
                        id: slot.id.clone(),
                        name: slot.name.clone(),
                        arguments_delta: String::new(),
                    });
            }
        }
        if !alive {
            stream.abort();
            return Ok(());
        }
    }
    Ok(())
}

fn read_anthropic_sse(
    stream: &mut fetch::Stream,
    outcome: &mut StreamOutcome,
    on: &mut dyn FnMut(&StreamDelta) -> bool,
) -> Result<(), String> {
    let mut alive = true;
    let mut block_index = 0usize;
    while let Some(line) = stream.next_line() {
        let Some(data) = sse_data(line.trim()) else {
            continue;
        };
        let Ok(doc) = json::parse(data) else { continue };
        match doc.get("type").and_then(|v| v.as_str()).unwrap_or_default() {
            "error" => return Err(error_message(data)),
            "message_start" => {
                if let Some(usage) = doc
                    .get("message")
                    .and_then(|m| m.get("usage"))
                    .filter(|u| !matches!(u, J::Null))
                {
                    if let Some(input) = usage.get("input_tokens").and_then(|v| v.as_f64()) {
                        outcome.input_tokens = input;
                    }
                    if let Some(read) = usage
                        .get("cache_read_input_tokens")
                        .and_then(|v| v.as_f64())
                    {
                        outcome.cache_read = read;
                    }
                    if let Some(write) = usage
                        .get("cache_creation_input_tokens")
                        .and_then(|v| v.as_f64())
                    {
                        outcome.cache_write = write;
                    }
                }
            }
            "content_block_start" => {
                block_index = doc.get("index").and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
                if let Some(block) = doc.get("content_block") {
                    if block.get("type").and_then(|v| v.as_str()) == Some("tool_use") {
                        while outcome.calls.len() <= block_index {
                            outcome.calls.push(ToolCallAcc::default());
                        }
                        let slot = &mut outcome.calls[block_index];
                        slot.id = block
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        slot.name = block
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                    }
                }
            }
            "content_block_delta" => {
                block_index = doc
                    .get("index")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(block_index as f64) as usize;
                if let Some(delta) = doc.get("delta") {
                    match delta
                        .get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                    {
                        "text_delta" => {
                            if let Some(text) = delta.get("text").and_then(|v| v.as_str()) {
                                outcome.text.push_str(text);
                                alive = alive && on(&StreamDelta::Text(text.to_string()));
                            }
                        }
                        "thinking_delta" => {
                            if let Some(thinking) = delta.get("thinking").and_then(|v| v.as_str()) {
                                outcome.reasoning.push_str(thinking);
                                alive = alive && on(&StreamDelta::Reasoning(thinking.to_string()));
                            }
                        }
                        "input_json_delta" => {
                            if let Some(partial) =
                                delta.get("partial_json").and_then(|v| v.as_str())
                            {
                                while outcome.calls.len() <= block_index {
                                    outcome.calls.push(ToolCallAcc::default());
                                }
                                outcome.calls[block_index].arguments.push_str(partial);
                            }
                        }
                        _ => {}
                    }
                }
            }
            "message_delta" => {
                if let Some(stop) = doc
                    .get("delta")
                    .and_then(|d| d.get("stop_reason"))
                    .and_then(|v| v.as_str())
                {
                    outcome.finish = match stop {
                        "end_turn" => "stop".to_string(),
                        "tool_use" => "tool_calls".to_string(),
                        other => other.to_string(),
                    };
                }
                if let Some(output) = doc
                    .get("usage")
                    .and_then(|u| u.get("output_tokens"))
                    .and_then(|v| v.as_f64())
                {
                    outcome.output_tokens = output;
                }
            }
            "message_stop" => break,
            _ => {}
        }
        if !alive {
            stream.abort();
            return Ok(());
        }
    }
    Ok(())
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[test]
    fn catalog_has_97_unique_providers() {
        assert_eq!(SPECS.len(), 97);
        let mut ids: Vec<&str> = SPECS.iter().map(|s| s.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 97, "duplicate provider id");
        for spec in SPECS.iter() {
            assert!(
                spec.base.starts_with("https://"),
                "{} has a non-https base",
                spec.id
            );
            assert!(!spec.base.ends_with('/'), "{} base ends with /", spec.id);
            assert!(!spec.env.is_empty(), "{} has no key variable", spec.id);
            assert!(!is_custom(spec.id) && spec.id != CUSTOM_ENTRY_ID);
            assert_ne!(
                spec.id, "synthetic",
                "reserved: an old placeholder provider"
            );
        }
    }

    #[test]
    fn asked_for_providers_are_present() {
        for id in [
            "tokenrouter",
            "muse",
            "logfire",
            "logfare",
            "cloudflare",
            "nvidia",
        ] {
            assert!(find(id).is_some(), "{id} missing");
        }
        assert_eq!(
            find("tokenrouter").unwrap().base,
            "https://api.tokenrouter.com/v1"
        );
        assert_eq!(find("muse").unwrap().base, "https://api.meta.ai/v1");
        assert_eq!(find("logfare").unwrap().base, "https://logfare.ai/v1");
        assert_eq!(
            find("llama").unwrap().base,
            "https://api.llama.com/compat/v1"
        );
    }

    #[test]
    fn the_default_model_is_a_chat_model() {
        // alphabetically first on NVIDIA, but /chat/completions answers 404
        assert!(!is_chat_model("bigcode/starcoder2-15b"));
        assert!(!is_chat_model("8ball"));
        assert!(is_chat_model("deepseek/deepseek-v4.1-flash-1017-free"));
        // family preference beats a bigger model from another family
        assert!(
            default_rank(&ModelInfo::unknown(
                "deepseek/deepseek-v4.1-flash-1017-free",
                "deepseek"
            )) > default_rank(&ModelInfo::unknown(
                "nvidia/nemotron-3.5-lightning-30b-a3b",
                "nemotron"
            ))
        );
    }

    #[test]
    fn transient_provider_failures_are_retried() {
        for status in [408, 425, 429, 500, 502, 503, 504] {
            assert!(transient_status(status), "{status} should be retried");
        }
        for status in [200, 400, 401, 403, 404, 422] {
            assert!(!transient_status(status), "{status} should not be retried");
        }
        assert_eq!(retry_delay(1), Duration::from_millis(400));
        assert_eq!(retry_delay(2), Duration::from_millis(1200));
        assert_eq!(
            retry_delay(9),
            Duration::from_millis(8_000),
            "the ladder is capped"
        );
    }

    #[test]
    fn a_multi_line_key_is_a_rotation() {
        assert_eq!(clean_line("  sk-first  ").as_deref(), Some("sk-first"));
        assert_eq!(clean_line("Bearer sk-second").as_deref(), Some("sk-second"));
        assert_eq!(clean_line("   "), None);
        assert_eq!(first_key("sk-a\nsk-b\n"), "sk-a");
        let candidates: Vec<String> = "sk-a\n\nsk-b\n".lines().filter_map(clean_line).collect();
        assert_eq!(candidates, ["sk-a", "sk-b"]);
    }

    #[test]
    fn every_provider_ships_a_well_formed_catalog() {
        let mut ids: Vec<&str> = SPECS.iter().map(|s| s.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SPECS.len(), "duplicate provider id");
        let mut docs = 0usize;
        for spec in SPECS.iter() {
            for model in spec.models {
                assert!(!model.id.is_empty(), "{}: empty model id", spec.id);
                assert!(
                    !model.name.is_empty(),
                    "{}:{} has no display name",
                    spec.id,
                    model.id
                );
                assert!(
                    model.context > 0.0,
                    "{}:{} has no context window",
                    spec.id,
                    model.id
                );
                assert!(
                    model.output > 0.0,
                    "{}:{} has no output limit",
                    spec.id,
                    model.id
                );
                assert!(
                    !model.input.is_empty(),
                    "{}:{} has no input modalities",
                    spec.id,
                    model.id
                );
            }
            let mut model_ids: Vec<&str> = spec.models.iter().map(|m| m.id).collect();
            model_ids.sort_unstable();
            model_ids.dedup();
            assert_eq!(
                model_ids.len(),
                spec.models.len(),
                "{}: duplicate model id",
                spec.id
            );
            let doc = format!("src/provider/{}.md", spec.id);
            if std::path::Path::new(&doc).is_file() {
                docs += 1;
            }
        }
        assert_eq!(docs, SPECS.len(), "every provider has its detail document");
    }

    #[test]
    fn live_models_are_enriched_from_the_catalog() {
        let spec = find("openai").unwrap();
        let known = spec.models.first().expect("openai catalog");
        let enriched = enrich(spec, vec![ModelInfo::unknown(known.id, "Live Name")]);
        assert_eq!(enriched[0].context, known.context);
        assert_eq!(enriched[0].output, known.output);
        assert_eq!(enriched[0].name, "Live Name", "the provider's name wins");

        let unknown = enrich(
            spec,
            vec![ModelInfo::unknown("some-new-model", "Some New Model")],
        );
        assert_eq!(unknown[0].context, DEFAULT_CONTEXT_LIMIT);
        assert_eq!(unknown[0].tools, true);
    }

    #[test]
    fn cloudflare_models_use_the_name_not_the_uuid() {
        let body = r#"{"result":[{"id":"9c95c39d-45b3-4163-9631-22f6f4dddeb0","name":"@cf/meta/llama-3.3-70b-instruct-fp8-fast","task":{"name":"Text Generation"}}]}"#;
        let models = parse_models(body);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].id, "@cf/meta/llama-3.3-70b-instruct-fp8-fast");
    }

    #[test]
    fn anthropic_tools_are_converted() {
        let openai = json::o(vec![
            ("type", json::s("function")),
            (
                "function",
                json::o(vec![
                    ("name", json::s("read")),
                    ("description", json::s("Read a file")),
                    ("parameters", json::o(vec![("type", json::s("object"))])),
                ]),
            ),
        ]);
        let converted = anthropic_tool(&openai);
        assert_eq!(converted.get("name").and_then(|v| v.as_str()), Some("read"));
        assert!(converted.get("input_schema").is_some());
        assert!(converted.get("function").is_none());
    }

    #[test]
    fn catalog_context_beats_the_family_table() {
        let model = find("openai").unwrap().models.first().unwrap();
        assert_eq!(model_context_limit("openai", model.id), model.context);
        // an id no catalog holds still gets the family heuristic, never zero
        assert!(model_context_limit("nowhere", "gpt-4o-unknown") >= 128_000.0);
    }

    #[test]
    fn logfire_is_listed_and_overridable() {
        let spec = find("logfire").unwrap();
        assert_eq!(spec.base, "https://gateway-us.pydantic.dev/proxy/openai");
        assert!(!spec.models.is_empty());
    }

    #[test]
    fn slugs_and_urls() {
        assert_eq!(custom_slug("My Server!"), "my-server");
        assert_eq!(custom_slug("  --A__b--  "), "a-b");
        assert_eq!(custom_slug("!!!"), "");
        assert_eq!(
            clean_base_url("https://api.example.com/v1/").unwrap(),
            "https://api.example.com/v1"
        );
        assert_eq!(
            clean_base_url("https://api.example.com/v1/chat/completions").unwrap(),
            "https://api.example.com/v1"
        );
        assert_eq!(
            clean_base_url("http://localhost:8080/v1/models").unwrap(),
            "http://localhost:8080/v1"
        );
        assert!(clean_base_url("api.example.com").is_err());
        assert!(clean_base_url("https://").is_err());
        assert!(clean_base_url("https://a b/v1").is_err());
        assert!(clean_base_url("https://a/\"x").is_err());
    }

    fn thread_count() -> usize {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|text| {
                text.lines()
                    .find(|line| line.starts_with("Threads:"))
                    .and_then(|line| line.split_whitespace().nth(1)?.parse().ok())
            })
            .unwrap_or(0)
    }

    /// A backdated cache entry must start at most one refresh, however many callers see it stale.
    /// Before the fix every caller spawned a thread whose closure called `listing` again — the chain
    /// never fetched anything and never ended.
    #[test]
    fn stale_entry_starts_at_most_one_refresh() {
        let spec = &SPECS[0];
        if spec.env.is_empty() {
            return;
        }
        std::env::set_var(spec.env[0], "test-key");
        lock(cache()).insert(
            spec.id,
            Cached {
                at: Instant::now() - Duration::from_secs(3600),
                listing: Listing {
                    models: Vec::new(),
                    live: false,
                    error: None,
                },
            },
        );
        let before = REFRESH_STARTS.load(std::sync::atomic::Ordering::SeqCst);
        for _ in 0..50 {
            let _ = listing(spec);
        }
        let started = REFRESH_STARTS.load(std::sync::atomic::Ordering::SeqCst) - before;
        assert!(started <= 1, "50 stale calls started {started} refreshes");
        assert!(
            lock(refreshing()).contains(&spec.id),
            "the guard must stay set while the refresh thread runs"
        );
        lock(cache()).remove(spec.id);
        lock(refreshing()).remove(spec.id);
    }

    /// The regression test for the spawn storm: a stale cache entry used to make every `listing`
    /// call spawn a thread whose closure called `listing` again, forever, until `spawn` returned
    /// EAGAIN. While a refresh is in flight, `start_refresh` must do nothing.
    #[test]
    fn backoff_waits_its_delay_in_slices() {
        let started = std::time::Instant::now();
        backoff(Duration::from_millis(80));
        let waited = started.elapsed();
        assert!(waited >= Duration::from_millis(80), "waited {waited:?}");
        assert!(waited < Duration::from_millis(400), "waited {waited:?}");
        backoff(Duration::ZERO);
    }

    #[test]
    fn start_refresh_is_single_flight() {
        let spec = &SPECS[0];
        lock(refreshing()).insert(spec.id);
        // The fetch runtime and client start on first use; start them before counting, or the one-time worker
        // thread lands inside this test's window and reads as a refresh that spawned a thread.
        crate::fetch::warm();
        let before = thread_count();
        for _ in 0..200 {
            start_refresh(spec);
            let _ = listing(spec);
        }
        let after = thread_count();
        assert!(
            lock(refreshing()).contains(&spec.id),
            "the in-flight guard was dropped by a second caller"
        );
        assert!(
            after <= before + 3,
            "spawned threads while a refresh was in flight: {before} -> {after}"
        );
        lock(refreshing()).remove(&spec.id);
    }
}
