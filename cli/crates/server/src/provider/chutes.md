# Chutes

- **id** `chutes`
- **kind** `openai` — `POST https://llm.chutes.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://llm.chutes.ai/v1`
- **base override** `CHUTES_BASE_URL`
- **models endpoint** `GET /models`
- **key** `CHUTES_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 29 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `Amazon-FMR/Ergo-TEE` | Ergo TEE | 1048576 | 131072 | text | yes | yes | 0.85 | 2.65 | 2026-12-01 |
| `moonshotai/Kimi-K2.7-Code` | Kimi K2.7 Code | 262144 | 16384 | text, image, video | yes | yes | 0.832 | 3.5 | 2026-06-12 |
| `moonshotai/Kimi-K2.6-TEE` | Kimi K2.6 TEE | 262144 | 65535 | text, image, video | yes | yes | 0.39 | 1.8 | 2026-04-20 |
| `moonshotai/Kimi-K3-TEE` | Kimi K3 TEE | 1048576 | 65535 | text, image, video | yes | yes | 1.85 | 9.5 | 2026-07-16 |
| `deepseek-ai/DeepSeek-V3.2-TEE` | DeepSeek V3.2 TEE | 131072 | 65536 | text | yes | yes | 1 | 1 | 2025-12-01 |
| `deepseek-ai/DeepSeek-V4-Flash-0731-TEE` | DeepSeek V4 Flash 0731 TEE | 1048576 | 131072 | text | yes | yes | 0.44 | 1.32 | 2026-07-31 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1000000 | 393216 | text | yes | yes | 0.85 | 2.65 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1000000 | 393216 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `google/gemma-4-26B-A4B-it-TEE` | Gemma 4 26B A4B IT TEE | 262144 | 65536 | text, image | yes | yes | 0.04 | 0.15 | 2026-04-02 |
| `google/gemma-4-31B-turbo-TEE` | gemma 4 31B turbo TEE | 131072 | 65536 | text, image | yes | yes | 0.12 | 0.37 | 2026-04-02 |
| `zai-org/GLM-5.1-TEE` | GLM 5.1 TEE | 202752 | 65535 | text | yes | yes | 0.85 | 2.75 | 2026-04-07 |
| `zai-org/GLM-5.2-Fast` | GLM 5.2 Fast | 1048576 | 131072 | text | yes | yes | 2.45 | 7.7 | 2026-06-13 |
| `zai-org/GLM-5.3` | GLM 5.3 | 1048576 | 131072 | text | yes | yes | 1.225 | 3.85 | 2026-08-14 |
| `zai-org/GLM-5.2-W4AFP8-TEE` | GLM 5.2 W4AFP8 TEE | 1048576 | 65535 | text | yes | yes | 0.3 | 1 | 2026-06-13 |
| `zai-org/GLM-5.2-TEE` | GLM 5.2 TEE | 1048576 | 65535 | text | yes | yes | 1.25 | 3.95 | 2026-06-13 |
| `dealignai/GLM-5.3-Flash-UNCENSORED-TEE` | GLM 5.3 Flash UNCENSORED TEE | 1048576 | 131072 | text | yes | yes | 0.12 | 0.45 | 2026-08-26 |
| `dealignai/DeepSeek-V4.1-Flash-1017-UNCENSORED-TEE` | DeepSeek V4.1 Flash 1017 UNCENSORED TEE | 1048576 | 393216 | text, image | yes | yes | 0.25 | 1.07 | 2026-10-17 |
| `coder3101/gemma-4-31B-it-heretic-TEE` | Gemma 4 31B IT Heretic TEE | 131072 | 65536 | text, image | yes | yes | 0.12 | 0.37 | 2026-04-02 |
| `Qwen/Qwen3.8-2.4T-A95B` | Qwen3.8 2.4T A95B | 1000000 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `Qwen/Qwen3.5-397B-A17B-TEE` | Qwen3.5 397B A17B TEE | 262144 | 65536 | text, image | yes | yes | 0.45 | 3 | 2026-02-15 |
| `Qwen/Qwen3.8-27B-TEE` | Qwen3.8 27B TEE | 262144 | 65536 | text, image | yes | yes | 0.039 | 1.25 | 2026-08-14 |
| `Qwen/Qwen3.5-27B-TEE` | Qwen3.5 27B TEE | 262144 | 262144 | text, image | yes | yes | 0.18 | 1.5 | 2026-02-23 |
| `Qwen/Qwen3.8-Max-0902` | Qwen3.8 Max 0902 | 1000000 | 131072 | text, image, video | yes | yes | 2 | 6 | 2026-09-02 |
| `Qwen/Qwen3.6-27B-TEE` | Qwen3.6 27B TEE | 262144 | 65536 | text, image | yes | yes | 0.25 | 2 | 2026-04-22 |
| `Qwen/Qwen4-Max` | Qwen4 Max | 1000000 | 131072 | text, image, video | yes | yes | 1.5 | 4.5 | 2026-11-16 |
| `Qwen/Qwen4-35B-A3B-TEE` | Qwen4 35B A3B TEE | 1048576 | 65536 | text, image | yes | yes | 0.04 | 0.25 | 2026-12-04 |
| `orcarouter/Qwen3.8-27B-Uncensored-TEE` | Qwen3.8 27B Uncensored TEE | 262144 | 65536 | text, image | yes | yes | 0.039 | 1.25 | 2026-08-14 |
| `thinkingmachines/Inkling-2-Mini-TEE` | Inkling 2 Mini TEE | 262144 | 65536 | text, image | yes | yes | 0.025 | 0.1 | 2026-11-20 |
| `deepseek-ai/DeepSeek-V3-0324` | deepseek-ai/DeepSeek-V3-0324 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `CHUTES_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://llm.chutes.ai/v1`; `CHUTES_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
