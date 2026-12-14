# Cohere

- **id** `cohere`
- **kind** `openai` — `POST https://api.cohere.ai/compatibility/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.cohere.ai/compatibility/v1`
- **base override** `COHERE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `COHERE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 20 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `command-r-plus-08-2024` | Command R+ | 128000 | 4000 | text | yes | no | 2.5 | 10 | 2024-08-30 |
| `c4ai-aya-expanse-32b` | Aya Expanse 32B | 128000 | 4000 | text | no | no | 0.5 | 1.5 | 2024-10-24 |
| `command-a-reasoning-08-2025` | Command A Reasoning | 256000 | 32000 | text | yes | yes | 2.5 | 10 | 2025-08-21 |
| `command-a-03-2025` | Command A | 256000 | 8000 | text | yes | no | 2.5 | 10 | 2025-03-13 |
| `c4ai-aya-vision-32b` | Aya Vision 32B | 16000 | 4000 | text, image | no | no | - | - | 2025-03-04 |
| `north-small-translate-1.0` | North Small Translate | 32768 | 16000 | text | no | no | 0 | 0 | 2026-09-09 |
| `command-r7b-12-2024` | Command R7B | 128000 | 4000 | text | yes | no | 0.0375 | 0.15 | 2024-12-13 |
| `command-a-vision-07-2025` | Command A Vision | 128000 | 8000 | text, image | no | no | 2.5 | 10 | 2025-07-31 |
| `north-mini-code-1-0` | North Mini Code | 256000 | 64000 | text | yes | yes | 0 | 0 | 2026-06-09 |
| `command-a-plus-05-2026` | Command A Plus | 128000 | 64000 | text, image | yes | yes | 0 | 0 | 2026-05-20 |
| `north-mini-code-1.0` | North Mini Code | 256000 | 64000 | text | yes | yes | 0 | 0 | 2026-06-09 |
| `north-small-translate-09-2026` | North Small Translate | 32768 | 16000 | text | no | no | 0 | 0 | 2026-09-09 |
| `tiny-aya-global` | Tiny Aya Global | 8000 | 8000 | text | yes | no | - | - | 2026-02-17 |
| `tiny-aya-fire` | Tiny Aya Fire | 8000 | 8000 | text | yes | no | - | - | 2026-02-17 |
| `command-r7b-arabic-02-2025` | Command R7B Arabic | 128000 | 4000 | text | yes | no | 0.0375 | 0.15 | 2025-02-27 |
| `tiny-aya-water` | Tiny Aya Water | 8000 | 8000 | text | yes | no | - | - | 2026-02-17 |
| `command-r-08-2024` | Command R | 128000 | 4000 | text | yes | no | 0.15 | 0.6 | 2024-08-30 |
| `tiny-aya-earth` | Tiny Aya Earth | 8000 | 8000 | text | yes | no | - | - | 2026-02-17 |
| `command-a-translate-08-2025` | Command A Translate | 8000 | 8000 | text | yes | no | 2.5 | 10 | 2025-08-28 |
| `command-r-plus` | command-r-plus | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `COHERE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.cohere.ai/compatibility/v1`; `COHERE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
