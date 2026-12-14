# Scaleway

- **id** `scaleway`
- **kind** `openai` — `POST https://api.scaleway.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.scaleway.ai/v1`
- **base override** `SCALEWAY_BASE_URL`
- **models endpoint** `GET /models`
- **key** `SCALEWAY_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 14 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 256000 | 32768 | text | yes | yes | 0.468 | 0.936 | 2026-07-31 |
| `bge-multilingual-gemma2` | BGE Multilingual Gemma2 | 8191 | 8192 | text | no | no | 0.11215 | 0 | 2024-07-25 |
| `qwen3.8-27b` | Qwen3.8 27B | 262144 | 131072 | text, image, video | yes | yes | 0.684 | 3.762 | 2026-08-14 |
| `llama-3.3-70b-instruct` | Llama-3.3-70B-Instruct | 100000 | 16384 | text | yes | no | 1.00935 | 1.00935 | 2024-12-06 |
| `qwen3.5-397b-a17b` | Qwen3.5 397B A17B | 256000 | 16384 | text, image, video | yes | yes | 0.6729 | 4.0374 | 2026-02-15 |
| `mistral-medium-3.5-128b` | Mistral Medium 3.5 128B | 256000 | 16384 | text, image | yes | yes | 1.68225 | 8.41125 | 2026-04-28 |
| `qwen3-235b-a22b-instruct-2507` | Qwen3 235B A22B Instruct 2507 | 260000 | 16384 | text | yes | no | 0.841125 | 2.52338 | 2025-07-21 |
| `mistral-small-3.2-24b-instruct-2506` | Mistral Small 3.2 24B Instruct (2506) | 128000 | 32768 | text, image | yes | no | 0.168225 | 0.392525 | 2025-06-20 |
| `gpt-oss-120b` | GPT-OSS 120B | 128000 | 128000 | text | yes | yes | 0.168225 | 0.6729 | 2025-08-05 |
| `glm-5.3` | GLM-5.3 | 256000 | 16384 | text | yes | yes | 2.01 | 6.15 | 2026-08-14 |
| `glm-5.2` | GLM-5.2 | 256000 | 16384 | text | yes | yes | 2.0187 | 6.16825 | 2026-06-13 |
| `deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 256000 | 32768 | text, image | yes | yes | 0.672 | 2.016 | 2026-10-17 |
| `gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 256000 | 16384 | text, image | yes | yes | 0.280375 | 0.56075 | 2026-04-02 |
| `qwen3.6-35b-a3b` | Qwen3.6 35B A3B | 128000 | 16384 | text, image | yes | yes | 0.280375 | 1.68225 | 2026-04-17 |

## Requirements

- A key from the provider's console, exported as `SCALEWAY_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.scaleway.ai/v1`; `SCALEWAY_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
