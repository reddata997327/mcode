# TokenRouter

- **id** `tokenrouter`
- **kind** `openai` — `POST https://api.tokenrouter.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.tokenrouter.com/v1`
- **base override** `TOKENROUTER_BASE_URL`
- **models endpoint** `GET /models`
- **key** `TOKENROUTER_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 1 chat-capable model; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek/deepseek-v4.1-flash-1017-free` | DeepSeek V4.1 Flash (free) | 131072 | 8192 | text | yes | yes | 0 | 0 | - |

## Requirements

- A key from the provider's console, exported as `TOKENROUTER_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.tokenrouter.com/v1`; `TOKENROUTER_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- `api.tokenrouter.com` is the working host: `api.tokenrouter.io` answers every key with
  `Missing or malformed API key. Pass 'Authorization: Bearer tr_...'`, which is not a key problem.
- This account's live list contains one model. The gateway answers 403 for `auto` and
  `z-ai/glm-5.3-free`, so they are not in the catalog any more.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
