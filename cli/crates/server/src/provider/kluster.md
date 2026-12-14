# kluster.ai

- **id** `kluster`
- **kind** `openai` — `POST https://api.kluster.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.kluster.ai/v1`
- **base override** `KLUSTER_BASE_URL`
- **models endpoint** `GET /models`
- **key** `KLUSTER_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 1 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `klusterai/Meta-Llama-3.3-70B-Instruct-Turbo` | klusterai/Meta-Llama-3.3-70B-Instruct-Turbo | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `KLUSTER_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.kluster.ai/v1`; `KLUSTER_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
