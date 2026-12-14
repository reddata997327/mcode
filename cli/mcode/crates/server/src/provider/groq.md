# Groq

- **id** `groq`
- **kind** `openai` — `POST https://api.groq.com/openai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.groq.com/openai/v1`
- **base override** `GROQ_BASE_URL`
- **models endpoint** `GET /models`
- **key** `GROQ_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 6 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `allam-2-7b` | ALLaM-2-7b | 4096 | 4096 | text | no | no | 0 | 0 | 2025-01-23 |
| `llama-3.1-8b-instant` | Llama 3.1 8B | 131072 | 131072 | text | yes | no | 0.05 | 0.08 | 2024-07-23 |
| `llama-3.3-70b-versatile` | Llama 3.3 70B | 131072 | 32768 | text | yes | no | 0.59 | 0.79 | 2024-12-06 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 65536 | text | yes | yes | 0.17 | 0.36 | 2025-08-05 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 65536 | text | yes | yes | 0.33 | 0.71 | 2025-08-05 |
| `qwen/qwen3.8-27b` | Qwen3.8 27B | 131072 | 16384 | text, image | yes | yes | 0.8 | 4 | 2026-08-14 |

## Requirements

- A key from the provider's console, exported as `GROQ_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.groq.com/openai/v1`; `GROQ_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
