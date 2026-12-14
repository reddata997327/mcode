# Cortecs

- **id** `cortecs`
- **kind** `openai` — `POST https://api.cortecs.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.cortecs.ai/v1`
- **base override** `CORTECS_BASE_URL`
- **models endpoint** `GET /models`
- **key** `CORTECS_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 111 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 384000 | text | yes | yes | 0.082 | 0.413 | 2026-07-31 |
| `qwen3.6-27b` | Qwen3.6 27B | 262000 | 262000 | text, image | yes | yes | 0.446 | 3.008 | 2026-04-22 |
| `gpt-4.1-nano` | GPT-4.1 nano | 1047576 | 32768 | text, image, pdf | yes | no | 0.114 | 0.455 | 2025-04-14 |
| `qwen3.8-27b` | Qwen3.8 27B | 1000000 | 500000 | text, image | yes | yes | 0.1 | 0.4 | 2026-08-14 |
| `llama-3.3-70b-instruct` | Llama-3.3-70B-Instruct | 131000 | 131000 | text | yes | no | 0.724 | 0.724 | 2024-12-06 |
| `qwen3.5-397b-a17b` | Qwen3.5 397B-A17B | 262000 | 65536 | text | yes | yes | 0.668 | 4.01 | 2026-02-15 |
| `claude-4-5-sonnet` | Claude Sonnet 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 3.411 | 17.058 | 2025-09-29 |
| `nvidia-nemotron-3-nano-30b-a3b` | nvidia-nemotron-3-nano-30b-a3b | 256000 | 256000 | text | yes | yes | 0.06 | 0.24 | 2025-12-15 |
| `gemini-4-argon` | Gemini 4 Argon | 1048576 | 65535 | text, image, audio, pdf | yes | yes | 4.6 | 22.999 | 2026-10-13 |
| `claude-sonnet-5.5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2.275 | 11.372 | 2026-09-28 |
| `minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1048576 | 500000 | text, image | yes | yes | 0.153 | 0.613 | 2026-10-19 |
| `gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1.241 | 6.204 | 2026-10-26 |
| `qwen3-vl-235b-a22b` | qwen3-vl-235b-a22b | 256000 | 32768 | text, image | yes | no | 0.617 | 3.119 | 2025-09-23 |
| `gpt-oss-20b` | GPT OSS 20B | 131000 | 131000 | text | yes | yes | 0.045 | 0.167 | 2025-08-05 |
| `nova-micro-v1` | Nova Micro 1.0 | 128000 | 10000 | text, image | yes | no | 0.04 | 0.159 | 2024-12-05 |
| `gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65535 | text, image, audio, pdf | yes | yes | 0.272 | 1.631 | 2026-05-07 |
| `kimi-k2.7-code` | Kimi K2.7 Code | 256000 | 256000 | text, image, pdf | yes | yes | 0.656 | 3.3 | 2026-06-12 |
| `gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2.275 | 9.097 | 2025-04-14 |
| `codestral-2508` | Codestral 25.08 | 256000 | 256000 | text | yes | no | 0.368 | 1.103 | 2025-07-30 |
| `claude-opus4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5.687 | 28.436 | 2026-04-16 |
| `orion-plus` | Orion Plus | 262144 | 32768 | text, image | yes | yes | 0.104 | 0.613 | 2026-09-22 |
| `gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 12.408 | 62.041 | 2026-09-04 |
| `gemini-2.5-flash` | Gemini 2.5 Flash | 1048576 | 65535 | text, image, audio, pdf | yes | yes | 0.299 | 2.491 | 2025-06-17 |
| `gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2.482 | 12.408 | 2026-11-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65535 | text, image, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4.548 | 22.743 | 2026-07-09 |
| `gemma-4-31b-it` | Gemma 4 31B IT | 262000 | 262000 | text, image | yes | yes | 0.223 | 0.39 | 2026-04-02 |
| `deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 64000 | text | yes | yes | 2 | 3.999 | 2026-08-13 |
| `gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65535 | text, image, audio, pdf | yes | yes | 0.825 | 4.125 | 2026-09-02 |
| `mixtral-8x7B-instruct-v0.1` | Mixtral 8x7B Instruct v0.1 | 32000 | 4096 | text, pdf | no | yes | 0.488 | 0.758 | 2023-12-11 |
| `gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image, pdf | yes | yes | 1.427 | 11.372 | 2025-11-13 |
| `inkling-2-small` | Inkling 2 Small | 1048000 | 262144 | text, image | yes | yes | 0.306 | 1.023 | 2026-11-05 |
| `pixtral-large-2502` | Pixtral Large (25.02) | 128000 | 128000 | text, image, pdf | yes | yes | 1.993 | 5.978 | 2025-04-08 |
| `claude-opus4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5.687 | 28.436 | 2026-05-28 |
| `kolibri-1` | kolibri-1 | 262144 | 81920 | text | yes | yes | 0.167 | 0.613 | 2026-10-03 |
| `qwen3-30b-a3b-instruct-2507` | qwen3-30b-a3b-instruct-2507 | 262000 | 262000 | text | yes | yes | 0.099 | 0.299 | 2025-07-28 |
| `nova-lite-v1` | Nova Lite 1.0 | 300000 | 10000 | text, image, pdf | yes | no | 0.069 | 0.275 | 2024-12-05 |
| `qwen3-coder-30b-a3b-instruct` | Qwen3-Coder 30B-A3B Instruct | 262144 | 262144 | text | yes | no | 0.179 | 0.697 | 2025-07-31 |
| `gpt-4o-mini` | GPT-4o mini | 128000 | 16000 | text, image, pdf | yes | no | 0.17 | 0.683 | 2024-07-18 |
| `nova-2-lite` | Nova 2 Lite | 1000000 | 65535 | text, image, pdf | yes | yes | 0.373 | 3.144 | 2025-12-02 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image | yes | yes | 0.1 | 0.35 | 2026-08-26 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 65536 | text, image, audio, pdf | yes | yes | 4.6 | 22.999 | 2026-11-10 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 1.7 | 3.4 | 2026-04-24 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.227 | 1.364 | 2026-07-09 |
| `gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.427 | 11.372 | 2025-08-07 |
| `claude-haiku-5.5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.114 | 0.569 | 2026-10-07 |
| `qwen3-235b-a22b-instruct-2507` | Qwen3 235B-A22B Instruct 2507 | 250000 | 8192 | text | yes | no | 0.836 | 2.507 | 2025-07-21 |
| `qwen4-35b-a3b` | Qwen4 35B-A3B | 1048576 | 65536 | text, image | yes | yes | 0.061 | 0.368 | 2026-12-04 |
| `kimi-k3` | Kimi K3 | 1024000 | 1024000 | text, image | yes | yes | 3 | 14.999 | 2026-07-16 |
| `nemotron-3.5-super-vl` | Nemotron 3.5 Super VL 120B A12B | 1000000 | 500000 | text, image | yes | yes | 0.204 | 0.51 | 2026-10-15 |
| `mistral-small-3.2-24b-instruct-2506` | mistral-small-3.2-24b-instruct-2506 | 131000 | 131000 | image, text | yes | no | 0.1 | 0.312 | 2025-06-20 |
| `gpt-oss-120b` | GPT OSS 120B | 131000 | 131000 | text | yes | yes | 0.089 | 0.446 | 2025-08-05 |
| `qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 262144 | 262144 | text | yes | yes | 2.5 | 6 | 2026-08-12 |
| `glm-4.7-flash` | GLM-4.7-Flash | 203000 | 203000 | text | yes | yes | 0.08 | 0.478 | 2026-01-19 |
| `mistral-small-2503` | mistral-small-2503 | 128000 | 128000 | text, image | yes | no | 0.111 | 0.334 | 2025-03-17 |
| `deepseek-v3.2` | DeepSeek V3.2 | 163840 | 65536 | text | yes | yes | 0.5 | 1.499 | 2025-12-01 |
| `ministral-14b-2512` | Ministral 3 14B 2512 | 256000 | 256000 | text, image | yes | no | 0.24 | 0.24 | 2025-12-02 |
| `mistral-medium-3.5` | mistral-medium-3.5 | 256000 | 256000 | text, image | yes | yes | 1.532 | 7.843 | 2026-04-28 |
| `minimax-m2.1` | MiniMax-M2.1 | 196000 | 196000 | text | yes | yes | 0.359 | 1.435 | 2025-12-23 |
| `gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.844 | 17.058 | 2026-03-05 |
| `nova-pro-v1` | Nova Pro 1.0 | 300000 | 10000 | text, image, pdf | yes | no | 0.918 | 3.671 | 2024-12-05 |
| `glm-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 0.511 | 2.045 | 2026-08-14 |
| `gpt-4.1-mini` | GPT-4.1 mini | 1047576 | 32768 | text, image, pdf | yes | no | 0.455 | 1.819 | 2025-04-14 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5.687 | 28.436 | 2026-07-24 |
| `ministral-3b-2512` | Ministral 3 3B 2512 | 256000 | 256000 | text, image | yes | no | 0.123 | 0.123 | 2025-12-02 |
| `gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.29 | 2.275 | 2025-08-07 |
| `voxtral-small-2507` | voxtral-small-2507 | 32000 | 32000 | text, audio | yes | no | 0.123 | 0.368 | 2025-07-15 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2.275 | 11.372 | 2026-06-30 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65535 | text, image, audio, pdf | yes | yes | 0.33 | 2.749 | 2026-07-21 |
| `mistral-7b-instruct-v0.2` | mistral-7b-instruct-v0.2 | 32000 | 8192 | text, pdf | no | no | 0.159 | 0.219 | 2025-05-26 |
| `mistral-small-2603` | Mistral Small 4 | 262144 | 256000 | text, image | yes | yes | 0.156 | 0.625 | 2026-03-16 |
| `ministral-8b-2512` | Ministral 3 8B 2512 | 256000 | 256000 | text, image | yes | no | 0.179 | 0.179 | 2025-12-02 |
| `gemma-3-27b-it` | Gemma 3 27B IT | 131000 | 110000 | text, image | no | yes | 0.099 | 0.299 | 2025-03-12 |
| `claude-haiku-4-5` | Claude Haiku 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 1.137 | 5.687 | 2025-10-15 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 500000 | text, image | yes | yes | 2.042 | 10.209 | 2026-10-23 |
| `mistral-large-4-0` | Mistral Large 4 | 1000000 | 262144 | text, image | yes | yes | 0.765 | 2.351 | 2026-10-05 |
| `glm-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 1.3 | 4.2 | 2026-06-13 |
| `gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 9.925 | 49.622 | 2026-11-17 |
| `minimax-m2` | MiniMax-M2 | 400000 | 196000 | text | yes | yes | 0.349 | 1.405 | 2025-10-27 |
| `nemotron-nano-v2-12b` | nemotron-nano-v2-12b | 128000 | 128000 | text, image | yes | yes | 0.24 | 0.707 | 2025-10-28 |
| `qwen3-32b` | Qwen3 32B | 16384 | 16384 | text | yes | yes | 0.179 | 0.697 | 2025-04-28 |
| `devstral-2512` | Devstral 2 | 256000 | 256000 | text | yes | no | 0.478 | 2.392 | 2025-12-09 |
| `claude-opus4-5` | Claude Opus 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 5.687 | 28.436 | 2025-11-24 |
| `gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.124 | 0.62 | 2026-09-22 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65535 | text, image, audio | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.062 | 0.455 | 2025-08-07 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, audio, pdf | yes | yes | 1.688 | 8.437 | 2026-11-12 |
| `gpt-4o` | GPT-4o | 128000 | 16000 | text, image, pdf | yes | no | 2.844 | 11.372 | 2024-05-13 |
| `orion-pro` | Orion Pro | 262144 | 32768 | text, image | yes | yes | 0.147 | 1.532 | 2026-09-22 |
| `mistral-large-2402` | mistral-large-2402 | 32000 | 8192 | text, pdf | yes | yes | 4.284 | 12.952 | 2025-05-26 |
| `glm-5.4` | GLM-5.4 | 1000000 | 128000 | text, image | yes | yes | 1.61 | 5.06 | 2026-11-23 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65535 | text, image, audio | yes | yes | 1.649 | 9.899 | 2026-05-19 |
| `minimax-m2.5` | MiniMax-M2.5 | 196000 | 196000 | text | yes | yes | 0.348 | 1.39 | 2026-02-12 |
| `gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2.482 | 12.408 | 2026-09-29 |
| `kimi-k2.6` | Kimi K2.6 | 256000 | 256000 | text, image, pdf | yes | yes | 0.475 | 2.97 | 2026-04-20 |
| `deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.102 | 0.613 | 2026-10-17 |
| `gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262000 | 81920 | text, image | yes | yes | 0.1 | 0.39 | 2026-04-02 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 393216 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `minimax-m3` | MiniMax-M3 | 1000000 | 500000 | text, image | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `qwen3-coder-next` | Qwen3 Coder Next | 256000 | 256000 | text | yes | no | 0.167 | 0.891 | 2026-02-03 |
| `qwen3.5-9b` | Qwen3.5 9B | 262000 | 262000 | text, image | yes | yes | 0.111 | 0.167 | 2026-02-23 |
| `gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2.482 | 12.408 | 2026-09-22 |
| `claude-4-6-sonnet` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3.411 | 17.058 | 2026-02-17 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2.275 | 13.64 | 2026-07-09 |
| `qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 64000 | text, image | yes | yes | 0.104 | 0.613 | 2026-04-17 |
| `claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4.548 | 22.743 | 2026-09-22 |
| `claude-opus4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5.687 | 28.436 | 2026-02-05 |
| `gemini-2.5-pro` | Gemini 2.5 Pro | 1048576 | 65535 | text, image, audio | yes | yes | 1.495 | 9.964 | 2025-06-17 |
| `gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, audio, pdf | yes | yes | 3.412 | 17.061 | 2026-11-18 |
| `hermes-4-405b` | Hermes 4 405B | 128000 | 128000 | text | yes | no | 0.996 | 2.989 | 2025-08-26 |
| `qwen2.5-vl-72b-instruct` | qwen2.5-vl-72b-instruct | 32000 | 32000 | text, image | no | no | 1.014 | 1.014 | 2025-01-26 |

## Requirements

- A key from the provider's console, exported as `CORTECS_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.cortecs.ai/v1`; `CORTECS_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
