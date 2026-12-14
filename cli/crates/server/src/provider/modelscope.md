# ModelScope

- **id** `modelscope`
- **kind** `openai` — `POST https://api-inference.modelscope.cn/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api-inference.modelscope.cn/v1`
- **base override** `MODELSCOPE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `MODELSCOPE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 7 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ZhipuAI/GLM-4.5` | GLM-4.5 | 131072 | 98304 | text | yes | yes | 0 | 0 | 2025-07-28 |
| `ZhipuAI/GLM-4.6` | GLM-4.6 | 202752 | 98304 | text | yes | yes | 0 | 0 | 2025-09-30 |
| `Qwen/Qwen3-235B-A22B-Instruct-2507` | Qwen3 235B A22B Instruct 2507 | 262144 | 131072 | text | yes | no | 0 | 0 | 2025-07-21 |
| `Qwen/Qwen3-235B-A22B-Thinking-2507` | Qwen3-235B-A22B-Thinking-2507 | 262144 | 131072 | text | yes | yes | 0 | 0 | 2025-07-25 |
| `Qwen/Qwen3-Coder-30B-A3B-Instruct` | Qwen3 Coder 30B A3B Instruct | 262144 | 65536 | text | yes | no | 0 | 0 | 2025-07-31 |
| `Qwen/Qwen3-30B-A3B-Instruct-2507` | Qwen3 30B A3B Instruct 2507 | 262144 | 16384 | text | yes | no | 0 | 0 | 2025-07-28 |
| `Qwen/Qwen3-30B-A3B-Thinking-2507` | Qwen3 30B A3B Thinking 2507 | 262144 | 32768 | text | yes | yes | 0 | 0 | 2025-07-30 |

## Requirements

- A key from the provider's console, exported as `MODELSCOPE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api-inference.modelscope.cn/v1`; `MODELSCOPE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
