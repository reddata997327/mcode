# Cloudflare Workers AI

- **id** `cloudflare`
- **kind** `cloudflare` — Workers AI, OpenAI-compatible, key `ACCOUNT_ID:API_TOKEN`
- **base** `https://api.cloudflare.com/client/v4/accounts/{account}/ai`
- **base override** `CLOUDFLARE_BASE_URL`
- **models endpoint** `GET /models/search?task=Text%20Generation&per_page=100`
- **key** `CLOUDFLARE_API_KEY`, `CLOUDFLARE_API_TOKEN` (environment), or `<state dir>/auth.json`
- **catalog** 18 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `@cf/meta/llama-3.3-70b-instruct-fp8-fast` | Llama 3.3 70B Instruct fp8 Fast | 24000 | 24000 | text | yes | no | 0.293 | 2.253 | 2024-12-06 |
| `@cf/meta/llama-3.2-11b-vision-instruct` | Llama 3.2 11B Vision Instruct | 128000 | 128000 | text, image | no | no | 0.0485 | 0.676 | 2024-09-25 |
| `@cf/meta/llama-4-scout-17b-16e-instruct` | Llama 4 Scout 17B 16E Instruct | 131000 | 16384 | text, image | yes | no | 0.27 | 0.85 | 2025-04-05 |
| `@cf/deepseek-ai/deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `@cf/google/gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 256000 | 16384 | text, image | yes | yes | 0.1 | 0.3 | 2026-04-02 |
| `@cf/zai-org/glm-4.7-flash` | GLM-4.7-Flash | 131072 | 131072 | text | yes | yes | 0.0605 | 0.4 | 2026-01-19 |
| `@cf/zai-org/glm-5.3` | Glm 5.3 | 1048576 | 1048576 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `@cf/daily-co/phonellm-mini-alpha-2` | PhoneLLM Mini Alpha 2 | 262140 | 262140 | text | yes | no | 0.06 | 0.24 | 2026-10-15 |
| `@cf/openai/gpt-oss-20b` | GPT OSS 20B | 128000 | 16384 | text | yes | yes | 0.2 | 0.3 | 2025-08-05 |
| `@cf/openai/gpt-oss-120b` | GPT OSS 120B | 128000 | 16384 | text | yes | yes | 0.35 | 0.75 | 2025-08-05 |
| `@cf/mistralai/mistral-small-3.1-24b-instruct` | Mistral Small 3.1 24B Instruct | 128000 | 128000 | text, image | yes | no | 0.351 | 0.555 | 2025-03-17 |
| `@cf/ibm-granite/granite-4.0-h-micro` | Granite 4.0 H Micro | 131000 | 131000 | text | yes | no | 0.017 | 0.112 | 2025-10-02 |
| `@cf/aisingapore/gemma-sea-lion-v4-27b-it` | Gemma Sea Lion V4 27B It | 128000 | 128000 | text | no | no | 0.351 | 0.555 | 2025-09-23 |
| `@cf/qwen/qwen3.8-27b` | Qwen3.8 27B | 262144 | 262144 | text, image | yes | yes | 0.45 | 3.2 | 2026-08-14 |
| `@cf/qwen/qwen2.5-coder-32b-instruct` | Qwen2.5 Coder 32B Instruct | 32768 | 32768 | text | no | no | 0.66 | 1 | 2024-11-12 |
| `@cf/cloudflare/clairic-flash` | Clairic Flash | 65536 | 65536 | text, image | no | no | 0.1 | 0 | 2026-10-29 |
| `@cf/thinkingmachines/inkling-2-small` | Inkling 2 Small | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1 | 2026-11-09 |
| `@cf/mistral/mistral-small-3.1-24b-instruct` | @cf/mistral/mistral-small-3.1-24b-instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `CLOUDFLARE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.cloudflare.com/client/v4/accounts/{account}/ai`; `CLOUDFLARE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
