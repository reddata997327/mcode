# Upstage

- **id** `upstage`
- **kind** `openai` — `POST https://api.upstage.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.upstage.ai/v1`
- **base override** `UPSTAGE_BASE_URL`
- **models endpoint** none — catalog only
- **key** `UPSTAGE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 3 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `solar-pro4` | Solar Pro 4 | 524288 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-08-06 |
| `solar-mini4` | Solar Mini 4 | 524288 | 131072 | text | yes | yes | 0.1 | 0.4 | 2026-09-22 |
| `solar-pro2` | solar-pro2 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `UPSTAGE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.upstage.ai/v1`; `UPSTAGE_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
