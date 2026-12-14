# Volcengine Ark

- **id** `volcengine`
- **kind** `openai` — `POST https://ark.cn-beijing.volces.com/api/v3/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://ark.cn-beijing.volces.com/api/v3`
- **base override** `VOLCENGINE_BASE_URL`
- **models endpoint** none — catalog only
- **key** `ARK_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 20 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `doubao-seed-2-1-pro-260915` | Seed 2.1 Pro | 1024000 | 256000 | text, image, video, pdf | yes | yes | 0.8983 | 4.49149 | 2026-06-23 |
| `deepseek-v4-flash-ga-260731` | DeepSeek V4 Flash 0731 | 1000000 | 384000 | text | yes | yes | 0.4453 | 1.3359 | 2026-07-31 |
| `doubao-seed-2-0-lite-260428` | Seed 2.0 Lite | 256000 | 131072 | text, image, audio, video, pdf | yes | yes | 0.08906 | 0.53436 | 2026-02-14 |
| `kimi-k3-1-pro-261024` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video, pdf | yes | yes | 1.94631 | 10.1807 | 2026-10-23 |
| `deepseek-v4-1-flash-economy-261017` | DeepSeek V4.1 Flash 1017 Economy | 1000000 | 384000 | text, image, video, pdf | yes | yes | 0.11977 | 0.47909 | 2026-10-17 |
| `doubao-seed-translation-250915` | Seed Translation | 4000 | 3000 | text | no | no | 0.17989 | 0.53966 | 2025-09-15 |
| `doubao-seed-2-0-pro-260215` | Seed 2.0 Pro | 256000 | 128000 | text, image, video, pdf | yes | yes | 0.47499 | 2.37494 | 2026-02-14 |
| `doubao-seed-character-260628` | Seed Character | 128000 | 32000 | text, image, video, pdf | yes | yes | 0.11875 | 0.29687 | 2026-06-23 |
| `deepseek-v4-1-flash-261017` | DeepSeek V4.1 Flash 1017 | 1000000 | 384000 | text, image, video, pdf | yes | yes | 0.14972 | 0.59886 | 2026-10-17 |
| `doubao-seed-2-1-pro-260628` | Seed 2.1 Pro | 256000 | 256000 | text, image, video, pdf | yes | yes | 0.8906 | 4.45301 | 2026-06-23 |
| `deepseek-v4-1-flash-260910` | DeepSeek V4.1 Flash | 1000000 | 384000 | text, image, video, pdf | yes | yes | 0.14972 | 0.59886 | 2026-09-10 |
| `glm-5-4-261123` | GLM-5.4 | 1000000 | 131072 | text, image, video, pdf | yes | yes | 1.19808 | 4.19328 | 2026-11-23 |
| `doubao-seed-2-1-turbo-260628` | Seed 2.1 Turbo | 256000 | 256000 | text, image, video, pdf | yes | yes | 0.4453 | 2.22651 | 2026-06-23 |
| `deepseek-v4-pro-ga-260813` | DeepSeek V4 Pro 0813 | 1000000 | 384000 | text | yes | yes | 1.3359 | 4.00771 | 2026-08-13 |
| `doubao-seed-evolving` | Seed Evolving | 1024000 | 256000 | text, image, video, pdf | yes | yes | 0.8906 | 4.45301 | 2026-06-23 |
| `doubao-seed-2-0-mini-260428` | Seed 2.0 Mini | 256000 | 131072 | text, image, audio, video, pdf | yes | yes | 0.02969 | 0.29687 | 2026-02-14 |
| `glm-5-3-flash-260828` | GLM-5.3-Flash | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0.11875 | 0.41563 | 2026-08-26 |
| `glm-5-2-260617` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 1.18747 | 4.15615 | 2026-06-13 |
| `doubao-seed-2-1-lite-260915` | Seed 2.1 Lite | 1024000 | 256000 | text, image, audio, video, pdf | yes | yes | 0.11977 | 0.40423 | 2026-09-15 |
| `doubao-seed-1-6-250615` | doubao-seed-1-6-250615 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `ARK_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://ark.cn-beijing.volces.com/api/v3`; `VOLCENGINE_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
