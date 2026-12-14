# DeepSeek

- **id** `deepseek`
- **kind** `openai` — `POST https://api.deepseek.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.deepseek.com/v1`
- **base override** `DEEPSEEK_BASE_URL`
- **models endpoint** `GET /models`
- **key** `DEEPSEEK_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 6 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek-flash` | DeepSeek V4.1 Flash 1017 | 1048576 | 393216 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-17 |
| `deepseek-v4-flash` | DeepSeek V4 Flash | 1048576 | 393216 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-17 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1048576 | 393216 | text | yes | yes | 0.66 | 1.98 | 2026-08-13 |
| `deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 393216 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-17 |
| `deepseek-chat` | deepseek-chat | 131072 | 8192 | text | yes | no | - | - | - |
| `deepseek-reasoner` | deepseek-reasoner | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `DEEPSEEK_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.deepseek.com/v1`; `DEEPSEEK_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
