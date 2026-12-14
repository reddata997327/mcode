# Logfare

- **id** `logfare`
- **kind** `openai` — `POST https://logfare.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://logfare.ai/v1`
- **base override** `LOGFARE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `LOGFARE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 6 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `logfare/auto` | logfare/auto | 131072 | 8192 | text | yes | no | - | - | - |
| `minimax-m3.1-flash` | minimax-m3.1-flash | 1000000 | 8192 | text | yes | no | - | - | - |
| `deepseek-v4.1-flash` | deepseek-v4.1-flash | 131072 | 8192 | text | yes | no | - | - | - |
| `deepseek-v3.2` | deepseek-v3.2 | 131072 | 8192 | text | yes | no | - | - | - |
| `stealth/psychotic-killer` | stealth/psychotic-killer | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `LOGFARE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://logfare.ai/v1`; `LOGFARE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
