# xAI

- **id** `xai`
- **kind** `openai` — `POST https://api.x.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.x.ai/v1`
- **base override** `XAI_BASE_URL`
- **models endpoint** `GET /models`
- **key** `XAI_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 9 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `grok-4.20-0309-non-reasoning` | Grok 4.20 (Non-Reasoning) | 1000000 | 30000 | text, image, pdf | yes | no | 1.25 | 2.5 | 2026-03-09 |
| `grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-07-08 |
| `grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-08-12 |
| `grok-4.20-multi-agent-0309` | Grok 4.20 Multi-Agent | 1000000 | 30000 | text, image, pdf | no | yes | 1.25 | 2.5 | 2026-03-09 |
| `grok-4.20-0309-reasoning` | Grok 4.20 (Reasoning) | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-09 |
| `grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-09-21 |
| `grok-4.3` | Grok 4.3 | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `grok-4` | grok-4 | 131072 | 8192 | text | yes | no | - | - | - |
| `grok-3-mini` | grok-3-mini | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `XAI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.x.ai/v1`; `XAI_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
