# OVHcloud AI Endpoints

- **id** `ovhcloud`
- **kind** `openai` — `POST https://oai.endpoints.kepler.ai.cloud.ovh.net/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://oai.endpoints.kepler.ai.cloud.ovh.net/v1`
- **base override** `OVHCLOUD_BASE_URL`
- **models endpoint** `GET /models`
- **key** `OVH_AI_ENDPOINTS_ACCESS_TOKEN` (environment), or `<state dir>/auth.json`
- **catalog** 18 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `qwen3.6-27b` | Qwen3.6-27B | 262144 | 262144 | text, image | yes | yes | 0.47 | 3.19 | 2026-04-22 |
| `nemotron3-nano-30b` | nemotron3-nano-30b | 262144 | 65536 | text | yes | yes | 0.06 | 0.23 | 2025-12-15 |
| `qwen3.8-27b` | Qwen3.8-27B | 262144 | 262144 | text, image | yes | yes | 0.47 | 3.19 | 2026-08-14 |
| `qwen3.5-397b-a17b` | Qwen3.5-397B-A17B | 262144 | 262144 | text, image | yes | yes | 0.71 | 4.25 | 2026-02-15 |
| `gpt-oss-20b` | gpt-oss-20b | 131072 | 65536 | text | yes | yes | 0.05 | 0.18 | 2025-08-05 |
| `nemotron3-omni-30b` | nemotron3-omni-30b | 131072 | 65536 | text, image | yes | yes | 0.19 | 0.57 | 2026-04-28 |
| `laguna-xs-2.1` | laguna-xs-2.1 | 131072 | 65536 | text | yes | yes | 0.06 | 0.12 | 2026-07-02 |
| `gemma-4-26b-a4b` | gemma-4-26b-a4b | 262144 | 65536 | text | yes | yes | 0.1 | 0.41 | 2026-04-02 |
| `olala-v1.0-translate` | Olala-v1.0-translate | 8192 | 8192 | text | no | no | 0 | 0 | 2026-11-18 |
| `mistral-small-3.2-24b-instruct-2506` | Mistral-Small-3.2-24B-Instruct-2506 | 131072 | 131072 | image, text | yes | no | 0.1 | 0.31 | 2025-06-20 |
| `gpt-oss-120b` | gpt-oss-120b | 131072 | 131072 | text | yes | yes | 0.09 | 0.47 | 2025-08-05 |
| `qwen3-vl-30b-a3b` | qwen3-vl-30b-a3b | 32768 | 16384 | text, image | yes | no | 0.15 | 0.58 | 2026-11-17 |
| `meta-llama-3_3-70b-instruct` | Meta-Llama-3_3-70B-Instruct | 131072 | 131072 | text | yes | no | 0.74 | 0.74 | 2024-12-06 |
| `deepseek-v4.1-flash-1017` | DeepSeek-V4.1-Flash-1017 | 1048576 | 262144 | text, image | yes | yes | 0.31 | 1.25 | 2026-10-17 |
| `qwen3.5-9b` | Qwen3.5-9B | 262144 | 65536 | text, image | yes | yes | 0.12 | 0.18 | 2026-02-23 |
| `qwen3.6-35b-a3b` | qwen3.6-35b-a3b | 262144 | 65536 | text | yes | yes | 0.2 | 1.33 | 2026-04-17 |
| `qwen2.5-vl-72b-instruct` | Qwen2.5-VL-72B-Instruct | 32768 | 32768 | text, image | no | no | 1.01 | 1.01 | 2025-01-26 |
| `Meta-Llama-3_3-70B-Instruct` | Meta-Llama-3_3-70B-Instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `OVH_AI_ENDPOINTS_ACCESS_TOKEN` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://oai.endpoints.kepler.ai.cloud.ovh.net/v1`; `OVHCLOUD_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
