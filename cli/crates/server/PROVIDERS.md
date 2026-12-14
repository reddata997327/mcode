# Providers

`mcode-server` talks to 97 hosted providers (see `src/providers.rs`), any number of custom providers you add yourself, plus
local Ollama, LM Studio and vLLM.
There is no sign-in: a provider is connected by API key.

**Connecting.** In the TUI open *Connect a provider*; the hosted ones are listed under *Services*. Entering a key makes
the server fetch that provider's model list at once. A key the provider rejects (HTTP 401/403) is refused with the
provider's name; a provider that cannot be reached keeps the key and shows a short fallback list plus the reason
(`error` on `/api/provider`). Instead of typing a key you can export the provider's variable (`NVIDIA_API_KEY`,
`OPENAI_API_KEY`, ... see `SPECS`).

**Where keys live.** `<state dir>/auth.json`, mode 0600 (`~/.local/share/mcode/server`, or `MCODE_SERVER_HOME`;
an existing `~/.mcode-server-mini` keeps being used).

**Custom providers.** *Connect a provider → Custom provider* asks for a name, a base URL and an API key. The server calls
`GET <base URL>/models` with the key; if the provider answers, it is added to the provider list as `custom-<name>` with the
models it reported, and it is remembered across restarts (`custom-providers.json` next to `auth.json`; the key goes in
`auth.json`). A pasted endpoint such as `.../v1/chat/completions` is cut back to `.../v1`. If the endpoint needs no key,
type `none`. A wrong key (HTTP 401/403), an unreachable server or an unreadable model list is reported and nothing is
saved. Adding a provider with the same name again replaces it; removing its account in the provider list deletes it.

**Added in this version.** TokenRouter (`tokenrouter`, `TOKENROUTER_API_KEY`), Meta Muse (`muse`, `MODEL_API_KEY`, base
`https://api.meta.ai/v1`), Pydantic Logfire's AI gateway (`logfire`, the base URL is the gateway region plus a route, so
set `LOGFIRE_BASE_URL` for the EU gateway or another route) and 47 more. "logfare" in the filter finds both Cloudflare
and Logfire.

**Cloudflare Workers AI** needs the account as well: enter the key as `ACCOUNT_ID:API_TOKEN`, or export
`CLOUDFLARE_ACCOUNT_ID` next to `CLOUDFLARE_API_TOKEN`.

**Base URLs.** Every provider's URL can be overridden with `<ID>_BASE_URL` (`NVIDIA_BASE_URL`, `GROQ_BASE_URL`, ...),
for a proxy, a regional endpoint or a test server.

**HTTPS.** The server is std-only and has no TLS, so HTTPS requests go through `curl` (URL, key and body on stdin, never
in the process list). `curl` must be installed; Kali has it.

**Models.** Live lists are cached for 10 minutes. Ids that are clearly not chat models (embeddings, speech, image,
moderation) are filtered out. With no model chosen, a new session starts on the first model of the first connected
provider.

**Not verified.** The base URLs and fallback model names are from memory, and the sandbox this was built in cannot reach
the providers. The protocol was tested against a local stand-in provider; if one provider's URL is stale, fix it in
`SPECS` or set its `<ID>_BASE_URL`.

**Fixes in this revision.** Cloudflare Workers AI model lists now use the `@cf/...` name instead of the UUID the API
also returns; Anthropic requests now send tools in Anthropic's own shape (`name`/`description`/`input_schema`) instead
of the OpenAI shape; a key that cannot be written to `auth.json` is now reported instead of answering "connected";
Logfire has a fallback model (`gpt-5.2`) for when its gateway has no `/models` route. "logfare" in the filter still
finds Logfire and Cloudflare.

**Logfare** (`logfare`, `LOGFARE_API_KEY`, base `https://logfare.ai/v1`) is a separate provider from Pydantic Logfire (`logfire`). Override its URL with `LOGFARE_BASE_URL`.

**Added with Logfare.** Meta Llama API (`llama`, `LLAMA_API_KEY`), Berget AI, Targon, Qiniu AI, Xiaomi MiMo, Meituan LongCat, Clarifai (`CLARIFAI_PAT`), Abacus.AI RouteLLM and io.net Intelligence. Only the Llama API URL was checked against its docs; the others are from memory, so fix a stale one in `SPECS` or set `<ID>_BASE_URL`.
