# SambaNova

- **id** `sambanova`
- **kind** `openai` — `POST https://api.sambanova.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.sambanova.ai/v1`
- **base override** `SAMBANOVA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `SAMBANOVA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 5 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.22 | 0.59 | 2025-08-05 |
| `GLM-5.3` | GLM-5.3 | 1048576 | 1048576 | text | yes | yes | 2.8 | 8.8 | 2026-08-14 |
| `MiniMax-M3.1-Flash` | MiniMax-M3.1-Flash | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-19 |
| `gemma-4-31B-it` | Gemma 4 31B IT | 131072 | 131072 | text, image, video | yes | yes | 0.38 | 1.15 | 2026-04-02 |
| `Meta-Llama-3.3-70B-Instruct` | Meta-Llama-3.3-70B-Instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `SAMBANOVA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.sambanova.ai/v1`; `SAMBANOVA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
