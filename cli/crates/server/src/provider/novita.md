# Novita AI

- **id** `novita`
- **kind** `openai` — `POST https://api.novita.ai/v3/openai/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.novita.ai/v3/openai`
- **base override** `NOVITA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `NOVITA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 72 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nousresearch/hermes-2-pro-llama-3-8b` | Hermes 2 Pro Llama 3 8B | 8192 | 8192 | text | no | no | 0.14 | 0.14 | 2024-04-30 |
| `meta-llama/llama-3.1-8b-instruct` | Llama-3.1-8B-Instruct | 16384 | 16384 | text | no | no | 0.02 | 0.05 | 2024-07-23 |
| `meta-llama/llama-4-scout-17b-16e-instruct` | Llama 4 Scout 17B Instruct | 131072 | 131072 | text, image | no | no | 0.18 | 0.59 | 2025-04-05 |
| `moonshotai/kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.95 | 4 | 2026-06-12 |
| `moonshotai/kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image, video | yes | yes | 4 | 20 | 2026-10-23 |
| `moonshotai/kimi-k2-0905` | Kimi K2 Instruct 0905 | 262144 | 98304 | text | yes | no | 0.6 | 2.5 | 2025-09-05 |
| `moonshotai/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/kimi-k2-thinking` | Kimi K2 Thinking | 262144 | 98304 | text | yes | yes | 0.6 | 2.5 | 2025-11-06 |
| `moonshotai/kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 2 | 10 | 2026-10-23 |
| `moonshotai/kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.8 | 3.4 | 2026-04-20 |
| `moonshotai/kimi-k2-instruct` | Kimi K2 Instruct | 131072 | 98304 | text | yes | no | 0.57 | 2.3 | 2025-07-11 |
| `stepfun/step-3.7-flash` | Step 3.7 Flash | 262144 | 256000 | text, image, video | yes | yes | 0.2 | 1.15 | 2026-05-29 |
| `stepfun/step-5-preview` | Step 5 Preview | 1000000 | 64000 | text, image, video | yes | yes | 1 | 2.7 | 2026-09-16 |
| `gryphe/mythomax-l2-13b` | MythoMax L2 13B | 4096 | 3200 | text | no | no | 0.09 | 0.09 | 2023-08-10 |
| `google/gemma-3-12b-it` | Gemma 3 12B IT | 131072 | 8192 | text, image | no | no | 0.05 | 0.1 | 2025-03-12 |
| `zai-org/glm-5.1` | GLM-5.1 | 204800 | 131072 | text | yes | yes | 1.38 | 4.4 | 2026-04-07 |
| `zai-org/glm-5` | GLM-5 | 202800 | 131072 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `zai-org/glm-4.5-air` | GLM-4.5-Air | 131072 | 98304 | text | yes | yes | 0.13 | 0.85 | 2025-07-28 |
| `zai-org/glm-5.3-flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/glm-4.6` | GLM-4.6 | 204800 | 131072 | text | yes | yes | 0.55 | 2.2 | 2025-09-30 |
| `zai-org/glm-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zai-org/glm-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `zai-org/glm-5.3-flashX` | GLM 5.3 FlashX | 1048576 | 131072 | text, image, video | yes | yes | 0.37 | 1.25 | 2026-09-18 |
| `zai-org/glm-4.7` | GLM-4.7 | 204800 | 131072 | text | yes | yes | 0.6 | 2.2 | 2025-12-22 |
| `baichuan/baichuan-m2-32b` | Baichuan M2 32B | 131072 | 131072 | text | no | yes | 0.07 | 0.07 | 2025-08-13 |
| `microsoft/wizardlm-2-8x22b` | WizardLM 2 8x22B | 65535 | 8000 | text | no | no | 0.62 | 0.62 | 2024-04-15 |
| `openai/gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `openai/gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `minimax/minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1000000 | 524288 | text, image, video | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `minimax/minimax-m2.7` | MiniMax-M2.7 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `minimax/minimax-m2.7-highspeed` | MiniMax-M2.7-highspeed | 204800 | 131072 | text | yes | yes | 0.6 | 2.4 | 2026-03-18 |
| `minimax/minimax-m2.5` | MiniMax-M2.5 | 204800 | 131100 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `minimax/minimax-m3` | MiniMax-M3 | 1000000 | 131072 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `xiaomimimo/mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `xiaomimimo/mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `inclusionai/ling-3.0-flash-vl` | Ling 3.0 Flash VL | 262144 | 32768 | text, image, video | yes | yes | 0.075 | 0.22 | 2026-09-10 |
| `inclusionai/ling-3.0-flash-sante` | Ling 3.0 Flash Sante | 262144 | 32768 | text | yes | yes | 0.075 | 0.22 | 2026-09-04 |
| `inclusionai/ling-3.0-flash-fin` | Ling 3.0 Flash Fin | 262144 | 32768 | text | yes | yes | 0.075 | 0.22 | 2026-08-27 |
| `inclusionai/ling-3.1-flash` | Ling 3.1 Flash | 1000000 | 262144 | text | yes | yes | 0.3 | 0.9 | 2026-09-29 |
| `inclusionai/ling-3.0-flash` | Ling 3.0 Flash | 262144 | 32768 | text | yes | yes | 0.06 | 0.18 | 2026-07-23 |
| `baidu/cobuddy` | CoBuddy | 131072 | 65536 | text | yes | yes | 0.28 | 1.13 | 2026-05-06 |
| `baai/bge-m3` | BGE M3 | 8192 | 8192 | text | no | no | 0.01 | 0 | 2024-01-30 |
| `tencent/hy4-flash` | Hy4 flash | 1000000 | 64000 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `tencent/hy4-preview` | Hy4 preview | 1000000 | 64000 | text | yes | yes | 0.834 | 2.501 | 2026-08-28 |
| `tencent/hy3` | Hy3 | 262144 | 262144 | text | yes | yes | 0.14 | 0.58 | 2026-07-06 |
| `tencent/hy4` | Hy4 | 1000000 | 64000 | text, image | yes | yes | 0.417 | 1.2505 | 2026-11-04 |
| `mindai/macaron-v1-tall` | Macaron V1 Tall | 262144 | 32768 | text | yes | yes | 0.2475 | 1.43 | 2026-07-21 |
| `mindai/macaron-v1-venti` | Macaron V1 Venti | 1048576 | 131072 | text | yes | yes | 0.825 | 2.475 | 2026-07-21 |
| `deepseek/deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 393216 | text | yes | yes | 0.44 | 1.32 | 2026-07-31 |
| `deepseek/deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 393216 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `deepseek/deepseek-r1-0528-qwen3-8b` | DeepSeek R1 0528 Qwen3 8B | 128000 | 32000 | text | no | yes | 0.06 | 0.09 | 2025-05-29 |
| `deepseek/deepseek-v4-pro` | DeepSeek V4 Pro | 1048576 | 393216 | text | yes | yes | 1.6 | 3.2 | 2026-04-24 |
| `deepseek/deepseek-r1-turbo` | DeepSeek R1 (Turbo) | 64000 | 16000 | text | yes | yes | 0.7 | 2.5 | 2025-01-20 |
| `deepseek/deepseek-r1-0528` | DeepSeek R1 0528 | 163840 | 32768 | text | yes | yes | 0.7 | 2.5 | 2025-05-28 |
| `deepseek/deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 393216 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `deepseek/deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 393216 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `qwen/qwen3.8-27b` | Qwen3.8 27B | 1000000 | 131072 | text, image, video | yes | yes | 0.42 | 3 | 2026-08-14 |
| `qwen/qwen3.5-397b-a17b` | Qwen3.5 397B-A17B | 262144 | 65536 | text, image, video | yes | yes | 0.6 | 3.6 | 2026-02-15 |
| `qwen/qwen3-vl-30b-a3b-instruct` | Qwen3 VL 30B A3B Instruct | 131072 | 32768 | text, image, video | yes | no | 0.2 | 0.7 | 2025-10-04 |
| `qwen/qwen4-max` | Qwen4 Max | 1000000 | 131072 | text, image, video | yes | yes | 1.413 | 4.24 | 2026-11-16 |
| `qwen/qwen3-vl-plus` | Qwen3-VL Plus | 262000 | 32000 | text, image, video | yes | yes | 0.144 | 1.434 | 2025-09-23 |
| `qwen/qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.25 | 2 | 2026-02-23 |
| `qwen/qwen3.7-max` | Qwen3.7 Max | 1000000 | 65536 | text | yes | yes | 1.65 | 4.951 | 2026-05-21 |
| `qwen/qwen-mt-plus` | Qwen MT Plus | 16384 | 8192 | text | no | no | 0.259 | 0.775 | 2025-07-24 |
| `qwen/qwen3.5-27b` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.3 | 2.4 | 2026-02-23 |
| `qwen/qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 1000000 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `qwen/qwen3.5-122b-a10b` | Qwen3.5 122B-A10B | 262144 | 65536 | text, image, video | yes | yes | 0.4 | 3.2 | 2026-02-23 |
| `qwen/qwen3.8-max` | Qwen3.8 Max | 1000000 | 131072 | text, image, video | yes | yes | 2 | 6 | 2026-08-03 |
| `qwen/qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `qwen/qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.248 | 1.485 | 2026-04-17 |
| `meta-llama/llama-3.3-70b-instruct` | meta-llama/llama-3.3-70b-instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `NOVITA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.novita.ai/v3/openai`; `NOVITA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
