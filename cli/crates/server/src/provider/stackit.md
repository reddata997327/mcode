# STACKIT AI Model Serving

- **id** `stackit`
- **kind** `openai` — `POST https://api.openai-compat.model-serving.eu01.onstackit.cloud/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.openai-compat.model-serving.eu01.onstackit.cloud/v1`
- **base override** `STACKIT_BASE_URL`
- **models endpoint** `GET /models`
- **key** `STACKIT_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 6 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 8192 | text | yes | yes | 0.18 | 0.29 | 2025-08-05 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131000 | 8192 | text | yes | yes | 0.53 | 0.76 | 2025-08-05 |
| `cortecs/Llama-3.3-70B-Instruct-FP8-Dynamic` | Llama 3.3 70B | 128000 | 128000 | text | yes | no | 0.53 | 0.76 | 2024-12-06 |
| `intfloat/e5-mistral-7b-instruct` | E5 Mistral 7B | 4096 | 4096 | text | no | no | 0.02243 | 0 | 2023-12-11 |
| `Qwen/Qwen3-VL-235B-A22B-Instruct-FP8` | Qwen3-VL 235B | 218000 | 16384 | text, image | yes | no | 1.76 | 2.05 | 2025-09-23 |
| `Qwen/Qwen3.6-27B` | Qwen3.6 27B | 262144 | 16384 | text | yes | no | 0.53 | 0.76 | 2026-04-22 |

## Requirements

- A key from the provider's console, exported as `STACKIT_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.openai-compat.model-serving.eu01.onstackit.cloud/v1`; `STACKIT_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
