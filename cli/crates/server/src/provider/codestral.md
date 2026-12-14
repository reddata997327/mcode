# Mistral Codestral

- **id** `codestral`
- **kind** `openai` — `POST https://codestral.mistral.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://codestral.mistral.ai/v1`
- **base override** `CODESTRAL_BASE_URL`
- **models endpoint** `GET /models`
- **key** `CODESTRAL_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 1 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `codestral-latest` | codestral-latest | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `CODESTRAL_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://codestral.mistral.ai/v1`; `CODESTRAL_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
