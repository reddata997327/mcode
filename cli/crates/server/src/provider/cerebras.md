# Cerebras

- **id** `cerebras`
- **kind** `openai` — `POST https://api.cerebras.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.cerebras.ai/v1`
- **base override** `CEREBRAS_BASE_URL`
- **models endpoint** `GET /models`
- **key** `CEREBRAS_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 4 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `qwen-3.8-27b` | Qwen3.8 27B | 131072 | 40960 | text, image | yes | yes | 0.99 | 1.49 | 2026-08-14 |
| `gpt-oss-120b` | GPT OSS 120B | 131072 | 40960 | text | yes | yes | 0.35 | 0.75 | 2025-08-05 |
| `llama-3.3-70b` | llama-3.3-70b | 131072 | 8192 | text | yes | no | - | - | - |
| `qwen-3-32b` | qwen-3-32b | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `CEREBRAS_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.cerebras.ai/v1`; `CEREBRAS_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
