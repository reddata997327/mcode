# Inception Labs

- **id** `inception`
- **kind** `openai` — `POST https://api.inceptionlabs.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.inceptionlabs.ai/v1`
- **base override** `INCEPTION_BASE_URL`
- **models endpoint** `GET /models`
- **key** `INCEPTION_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 6 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `mercury-3` | Mercury 3 | 1000000 | 131072 | text | yes | yes | 0.1 | 0.35 | 2026-10-16 |
| `mercury-2.5` | Mercury 2.5 | 260000 | 65536 | text | yes | yes | 0.2 | 0.75 | 2026-09-08 |
| `mercury-2` | Mercury 2 | 128000 | 50000 | text | yes | yes | 0.25 | 0.75 | 2026-02-24 |
| `mercury-edit-2` | Mercury Edit 2 | 32000 | 8192 | text | no | no | 0.25 | 0.75 | 2026-03-30 |
| `mercury` | mercury | 131072 | 8192 | text | yes | no | - | - | - |
| `mercury-coder` | mercury-coder | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `INCEPTION_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.inceptionlabs.ai/v1`; `INCEPTION_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
