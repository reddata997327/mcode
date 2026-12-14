# Requesty

- **id** `requesty`
- **kind** `openai` — `POST https://router.requesty.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://router.requesty.ai/v1`
- **base override** `REQUESTY_BASE_URL`
- **models endpoint** `GET /models`
- **key** `REQUESTY_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 210 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `claude-opus-4-8@apac` | Claude Opus 4.8 (APAC) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-05-28 |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 131072 | text | yes | yes | 0.28 | 0.56 | 2026-07-31 |
| `gpt-5.6-terra@eu` | GPT-5.6 Terra (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 2.2 | 13.2 | 2026-07-09 |
| `claude-opus-5-5@apac` | Claude Opus 5.5 (APAC) | 1000000 | 128000 | text, image, pdf | yes | yes | 4.4 | 22 | 2026-09-22 |
| `gemini-2.5-flash@eu` | Gemini 2.5 Flash (EU) | 1048576 | 65535 | text, image, audio, video, pdf | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `gemini-4-argon` | Gemini 4 Argon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-10-13 |
| `nemotron-3-ultra-nvfp4` | nemotron-3-ultra-nvfp4 | 262144 | 262144 | text | yes | yes | 0.6 | 2.4 | 2026-06-13 |
| `gpt-6.2-astra@us` | GPT-6.2 Astra (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `hy4-flash` | Hy4 flash | 1048576 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1048576 | 1048576 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-10-19 |
| `mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.43 | 0.87 | 2026-09-22 |
| `glm-5.1` | GLM-5.1 | 200000 | 128000 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `devstral-latest@eu` | devstral-latest@eu | 256000 | 256000 | text, image | yes | yes | 0.44 | 2.2 | 2026-05-27 |
| `claude-opus-4-8@eu` | Claude Opus 4.8 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-05-28 |
| `gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `glm-5.4@eu` | GLM-5.4 (EU) | 1000000 | 128000 | text, image, video, pdf | yes | yes | 1.54 | 4.84 | 2026-11-23 |
| `gemini-3.5-flash@eu` | Gemini 3.5 Flash (EU) | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 1.65 | 9.9 | 2026-05-19 |
| `qwen3.7-plus` | Qwen3.7 Plus | 1048576 | 131072 | text, image, video | yes | yes | 0.32 | 1.28 | 2026-06-02 |
| `claude-sonnet-5-5@eu` | Claude Sonnet 5.5 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 2.2 | 11 | 2026-09-28 |
| `gpt-5.6-sol@eu` | GPT-5.6 Sol (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 4.4 | 22 | 2026-07-09 |
| `gpt-6.2-sol@eu` | GPT-6.2 Sol (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 2.4 | 12 | 2026-11-17 |
| `gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.95 | 4 | 2026-06-12 |
| `claude-opus-5@apac` | Claude Opus 5 (APAC) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-07-24 |
| `qwen4-max` | Qwen4 Max | 262144 | 262144 | text, image, video, pdf | yes | yes | 1.5 | 4.5 | 2026-11-16 |
| `gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `deepseek-v4.1-flash@eu` | DeepSeek V4.1 Flash (EU) | 1048576 | 393216 | text, image | yes | yes | 0.5 | 1.5 | 2026-09-10 |
| `gpt-6-sol@eu` | GPT-6 Sol (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 2.4 | 12 | 2026-09-22 |
| `claude-sonnet-4-5` | Claude Sonnet 4.5 (latest) | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `gpt-5@eu` | GPT-5 (EU) | 400000 | 128000 | text, image | yes | yes | 1.375 | 11 | 2025-08-07 |
| `glm-5.2@eu` | GLM-5.2 (EU) | 1048576 | 131072 | text | yes | yes | 1.2 | 4.2 | 2026-06-13 |
| `gpt-6.1-terra@eu` | GPT-6.1 Terra (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 1.2 | 6 | 2026-10-26 |
| `gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `claude-sonnet-5@eu` | Claude Sonnet 5 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 2.2 | 11 | 2026-06-30 |
| `kimi-k3@eu` | Kimi K3 (EU) | 1048576 | 262144 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `gpt-6.2-sol@us` | GPT-6.2 Sol (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-07-09 |
| `muse-wonder-1.0` | Muse Wonder | 1048576 | 943718 | text, image, video, pdf, audio | yes | yes | 4 | 20 | 2026-10-12 |
| `gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 8192 | text, image | yes | yes | 0 | 0 | 2026-04-02 |
| `deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1000000 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image, video | yes | yes | 4 | 20 | 2026-10-23 |
| `claude-sonnet-4-5@eu` | Claude Sonnet 4.5 (latest) (EU) | 1000000 | 64000 | text, image, pdf | yes | yes | 3.3 | 16.5 | 2025-09-29 |
| `gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 943718 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `claude-haiku-5-5@us` | Claude Haiku 5.5 (US) | 1000000 | 128000 | text, image, pdf | yes | yes | 0.11 | 0.55 | 2026-10-07 |
| `claude-opus-5-5@us` | Claude Opus 5.5 (US) | 1000000 | 128000 | text, image, pdf | yes | yes | 4.4 | 22 | 2026-09-22 |
| `gpt-5.5@eu` | GPT-5.5 (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 5.5 | 33 | 2026-04-23 |
| `nemotron-lightning-3.5-30b-a3b` | nemotron-lightning-3.5-30b-a3b | 262144 | 262144 | text | yes | yes | 0.05 | 0.2 | 2026-08-11 |
| `gpt-4.1-mini@eu` | GPT-4.1 mini (EU) | 1047576 | 32768 | text, image, pdf | yes | no | 0.44 | 1.76 | 2025-04-14 |
| `claude-opus-5-5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `glm-5.3@apac` | GLM-5.3 (APAC) | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `claude-sonnet-5@apac` | Claude Sonnet 5 (APAC) | 1000000 | 128000 | text, image, pdf | yes | yes | 2.2 | 11 | 2026-06-30 |
| `devstral-latest` | devstral-latest | 256000 | 256000 | text, image | yes | yes | 0.44 | 2.2 | 2026-05-27 |
| `claude-fable-5.2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `deepseek-v4-flash` | DeepSeek V4 Flash | 1048576 | 131072 | text | yes | yes | 0.28 | 0.56 | 2026-04-24 |
| `gpt-6.1-sol@eu` | GPT-6.1 Sol (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 2.4 | 12 | 2026-09-29 |
| `qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.14 | 1 | 2026-02-23 |
| `qwen3.7-max` | Qwen3.7 Max | 1048576 | 131072 | text | yes | yes | 2.5 | 7.5 | 2026-05-21 |
| `gemini-4-hydrogen@us` | Gemini 4 Hydrogen (US) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.65 | 8.25 | 2026-11-12 |
| `gemini-4-hydrogen@eu` | Gemini 4 Hydrogen (EU) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.65 | 8.25 | 2026-11-12 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image | yes | yes | 30 | 180 | 2026-03-05 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 262144 | text, image, video, pdf | yes | yes | 0.2 | 0.6 | 2026-08-26 |
| `qwen3.5-2b` | Qwen3.5 2B | 262144 | 81920 | text, image, video | yes | yes | 0.02 | 0.1 | 2026-03-02 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-04-24 |
| `inkling` | Inkling | 65536 | 32768 | text, image, audio | yes | yes | 1.87 | 4.68 | 2026-07-15 |
| `qwen3.6-plus` | Qwen3.6 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.5 | 3 | 2026-04-02 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `gpt-6.1-sol@us` | GPT-6.1 Sol (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `claude-haiku-4-5@eu` | Claude Haiku 4.5 (latest) (EU) | 200000 | 64000 | text, image, pdf | yes | yes | 1.1 | 5.5 | 2025-10-15 |
| `claude-sonnet-5-5@us` | Claude Sonnet 5.5 (US) | 1000000 | 128000 | text, image, pdf | yes | yes | 2.2 | 11 | 2026-09-28 |
| `grok-4.2-beta` | Grok 4.20 (Reasoning) | 2000000 | 30000 | text, image, pdf | yes | yes | 2 | 6 | 2026-03-09 |
| `claude-sonnet-4-6@eu` | Claude Sonnet 4.6 (EU) | 1000000 | 64000 | text, image, pdf | yes | yes | 3.3 | 16.5 | 2026-02-17 |
| `gpt-6-luna@eu` | GPT-6 Luna (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 0.12 | 0.6 | 2026-09-22 |
| `gpt-4o-mini@eu` | GPT-4o mini (EU) | 128000 | 16000 | text, image, pdf | yes | no | 0.165 | 0.66 | 2024-07-18 |
| `ergo-1.0@us` | Ergo 1.0 (US) | 1048568 | 131072 | text | yes | yes | 1.1 | 3.3 | 2026-12-01 |
| `gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5.5 | 33 | 2026-04-23 |
| `mistral-medium-latest@eu` | Mistral Medium (latest) (EU) | 131072 | 131072 | text, image, pdf | yes | yes | 0.44 | 2.2 | 2026-04-28 |
| `gemini-3.1-flash-lite@eu` | Gemini 3.1 Flash Lite (EU) | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.275 | 1.65 | 2026-05-07 |
| `kimi-k3` | Kimi K3 | 1000000 | 131072 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `kimi-k3.1-pro@eu` | Kimi K3.1 Pro (EU) | 1048576 | 262144 | text, image, video | yes | yes | 2 | 10 | 2026-10-23 |
| `seed-2.0-code` | Seed 2.0 Code | 256000 | 131072 | text, image, video | yes | yes | 0.5 | 3 | 2026-02-14 |
| `glm-5.3@us` | GLM-5.3 (US) | 1048576 | 943718 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `qwen3.5-27b` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.26 | 2.6 | 2026-02-23 |
| `deepseek-v4-pro@eu` | DeepSeek V4 Pro (EU) | 1048576 | 1048576 | text | yes | yes | 1.75 | 3.5 | 2026-04-24 |
| `claude-haiku-4-5@us` | Claude Haiku 4.5 (latest) (US) | 200000 | 64000 | text, image, pdf | yes | yes | 1.1 | 5.5 | 2025-10-15 |
| `gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image, video, audio | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `gemini-2.5-flash-lite@eu` | Gemini 2.5 Flash-Lite (EU) | 1048576 | 65535 | text, image, audio, video, pdf | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `gpt-6-luna@us` | GPT-6 Luna (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `claude-haiku-5-5@eu` | Claude Haiku 5.5 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 0.11 | 0.55 | 2026-10-07 |
| `gpt-6.2-astra@eu` | GPT-6.2 Astra (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 9.6 | 48 | 2026-11-17 |
| `step-5-preview` | Step 5 Preview | 1048576 | 65536 | text, image, video | yes | yes | 1 | 2.7 | 2026-09-16 |
| `gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.75 | 16.5 | 2026-03-05 |
| `nvidia-nemotron-3-super-120b-a12b` | Nemotron 3 Super 120B A12B | 262144 | 262144 | text | yes | yes | 0.1 | 0.5 | 2026-03-11 |
| `glm-5.3` | GLM-5.3 | 1048576 | 1048576 | text | yes | yes | 1.2 | 4.2 | 2026-08-14 |
| `gpt-5-mini@eu` | GPT-5 Mini (EU) | 200000 | 100000 | text, image | yes | yes | 0.275 | 2.2 | 2025-08-07 |
| `claude-haiku-5-5@apac` | Claude Haiku 5.5 (APAC) | 1000000 | 128000 | text, image, pdf | yes | yes | 0.11 | 0.55 | 2026-10-07 |
| `mistral-small-2603@eu` | Mistral Small 4 (EU) | 256000 | 256000 | text, image | yes | yes | 0.165 | 0.66 | 2026-03-16 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `kimi-k3@apac` | Kimi K3 (APAC) | 1048576 | 1048576 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `glm-5.3-flash@apac` | GLM-5.3-Flash (APAC) | 1048576 | 131072 | text, image, video, pdf | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `claude-sonnet-4-6@us` | Claude Sonnet 4.6 (US) | 1000000 | 64000 | text, image, pdf | yes | yes | 3.3 | 16.5 | 2026-02-17 |
| `kimi-k2.6@eu` | Kimi K2.6 (EU) | 262144 | 262144 | text, image, video | yes | yes | 0.8 | 3.5 | 2026-04-20 |
| `gpt-5.6-sol@us` | GPT-5.6 Sol (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `gemini-4-argon@eu` | Gemini 4 Argon (EU) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4.4 | 22 | 2026-10-13 |
| `mimo-v2.5-pro` | MiMo-V2.5-Pro | 1048576 | 131072 | text | yes | yes | 1 | 3 | 2026-04-22 |
| `nvidia-nemotron-3-ultra` | Nemotron 3 Ultra 550B A55B | 262144 | 131072 | text | no | yes | 0.5 | 2.5 | 2026-06-04 |
| `minimax-m3@eu` | MiniMax-M3 (EU) | 1048576 | 1048576 | text, image, video | yes | yes | 0.4 | 2 | 2026-06-01 |
| `deepseek-v4-pro-0813@eu` | DeepSeek V4 Pro 0813 (EU) | 1048576 | 1048576 | text | yes | yes | 1.75 | 3.5 | 2026-08-13 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `claude-opus-4-5@us` | Claude Opus 4.5 (latest) (US) | 200000 | 64000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2025-11-24 |
| `claude-opus-5@eu` | Claude Opus 5 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-07-24 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `mimo-v2.5` | MiMo-V2.5 | 262144 | 131072 | text, image, audio, video | yes | yes | 0.4 | 2 | 2026-04-22 |
| `gemini-4-carbon@eu` | Gemini 4 Carbon (EU) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4.4 | 22 | 2026-11-10 |
| `claude-opus-5@us` | Claude Opus 5 (US) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-07-24 |
| `gemini-2.5-pro@eu` | Gemini 2.5 Pro (EU) | 1048576 | 65535 | text, image, audio, video, pdf | yes | yes | 1.25 | 10 | 2025-06-17 |
| `deepseek-v4.1-flash-1017@eu` | DeepSeek V4.1 Flash 1017 (EU) | 1048576 | 393216 | text, image | yes | yes | 0.35 | 1.32 | 2026-10-17 |
| `seed-2.0-pro` | Seed 2.0 Pro | 256000 | 128000 | text, image, video | yes | yes | 0.5 | 3 | 2026-02-14 |
| `mistral-small-2603` | Mistral Small 4 | 256000 | 256000 | text, image | yes | yes | 0.165 | 0.66 | 2026-03-16 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `kimi-k2.7-code@eu` | Kimi K2.7 Code (EU) | 262144 | 262144 | text, image, video | yes | yes | 1.25 | 4.5 | 2026-06-12 |
| `gemini-3.5-flash-lite@eu` | Gemini 3.5 Flash Lite (EU) | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.33 | 2.75 | 2026-07-21 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `claude-haiku-4-5` | Claude Haiku 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `qwen3.8-flash-next` | Qwen3.8 Flash Next | 262144 | 262144 | text, image, video | yes | yes | 0.2 | 0.5 | 2026-08-27 |
| `deepseek-v4-flash-0731@eu` | DeepSeek V4 Flash 0731 (EU) | 1048576 | 131072 | text | yes | yes | 0.28 | 0.56 | 2026-07-31 |
| `gpt-6-sol@us` | GPT-6 Sol (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `inkling-256k` | Inkling 256K | 262144 | 32768 | text, image, audio | yes | yes | 1.87 | 4.68 | 2026-07-15 |
| `gpt-5.5@us` | GPT-5.5 (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `claude-opus-4-5@eu` | Claude Opus 4.5 (latest) (EU) | 200000 | 64000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2025-11-24 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 2 | 10 | 2026-10-23 |
| `minimax-m3.1-flash@eu` | MiniMax-M3.1-Flash (EU) | 1048576 | 1048576 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-10-19 |
| `claude-sonnet-4-5@us` | Claude Sonnet 4.5 (latest) (US) | 1000000 | 64000 | text, image, pdf | yes | yes | 3.3 | 16.5 | 2025-09-29 |
| `glm-5.3@eu` | GLM-5.3 (EU) | 1048576 | 1048576 | text | yes | yes | 1.2 | 4.2 | 2026-08-14 |
| `glm-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 1.2 | 4.2 | 2026-06-13 |
| `gemini-3.7-flash@eu` | Gemini 3.7 Flash (EU) | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.825 | 4.125 | 2026-08-13 |
| `gemini-4-neon@us` | Gemini 4 Neon (US) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3.3 | 16.5 | 2026-11-18 |
| `qwen3.8-flash-next@eu` | Qwen3.8 Flash Next (EU) | 262144 | 262144 | text, image, video | yes | yes | 0.2 | 0.5 | 2026-08-27 |
| `kimi-k2.5@eu` | Kimi K2.5 (EU) | 128000 | 16000 | text, image, video | yes | yes | 0.72 | 3.6 | 2026-01-27 |
| `gemini-3.8-flash@eu` | Gemini 3.8 Flash (EU) | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 0.825 | 4.125 | 2026-09-02 |
| `qwen3.8-max` | Qwen3.8 Max | 1048576 | 131072 | text, image, video, pdf | yes | yes | 2 | 6 | 2026-08-03 |
| `gpt-4.1@eu` | GPT-4.1 (EU) | 1047576 | 32768 | text, image, pdf | yes | no | 2.2 | 8.8 | 2025-04-14 |
| `gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `gpt-6-astra@us` | GPT-6 Astra (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `kimi-k3@us` | Kimi K3 (US) | 1048576 | 128000 | text, image, video | yes | yes | 3.3 | 16.5 | 2026-07-16 |
| `kimi-k3.1-pro-highspeed@us` | Kimi K3.1 Pro Highspeed (US) | 1048576 | 1048576 | text, image, video | yes | yes | 4.4 | 22 | 2026-10-23 |
| `claude-opus-5-5@eu` | Claude Opus 5.5 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 4.4 | 22 | 2026-09-22 |
| `gpt-4.1-nano@eu` | GPT-4.1 nano (EU) | 1047576 | 32768 | text, image | yes | no | 0.11 | 0.44 | 2025-04-14 |
| `gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 1.5 | 7 | 2026-07-21 |
| `glm-5.3-flash@eu` | GLM-5.3-Flash (EU) | 1000000 | 262144 | text, image, video, pdf | yes | yes | 0.2 | 0.6 | 2026-08-26 |
| `gpt-5.4@eu` | GPT-5.4 (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 2.75 | 16.5 | 2026-03-05 |
| `grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-07-08 |
| `fugu-ultra` | Fugu Ultra | 1048576 | 131072 | text, image | yes | yes | 5 | 30 | 2026-06-15 |
| `gpt-5.6-luna@eu` | GPT-5.6 Luna (EU) | 1050000 | 128000 | text, image, pdf | yes | yes | 0.22 | 1.32 | 2026-07-09 |
| `hy4` | Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `qwen3.8-flash` | Qwen3.8 Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.16 | 0.47 | 2026-08-26 |
| `claude-opus-4-6@eu` | Claude Opus 4.6 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-02-05 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `gpt-5.6-sol@apac` | GPT-5.6 Sol (APAC) | 1050000 | 128000 | text, image, pdf | yes | yes | 4.4 | 22 | 2026-07-09 |
| `glm-5.4` | GLM-5.4 | 1000000 | 128000 | text, image, video, pdf | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65535 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `mistral-medium-latest` | Mistral Medium (latest) | 131072 | 131072 | text, image, pdf | yes | yes | 0.44 | 2.2 | 2026-04-28 |
| `claude-fable-5.1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `gpt-5.1@eu` | GPT-5.1 (EU) | 400000 | 128000 | text, image | yes | yes | 1.375 | 11 | 2025-11-13 |
| `gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `gpt-5-nano@eu` | GPT-5 Nano (EU) | 200000 | 100000 | text, image | yes | yes | 0.055 | 0.44 | 2025-08-07 |
| `claude-haiku-5-5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.95 | 4 | 2026-04-20 |
| `gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `claude-fable-5@eu` | Claude Fable 5 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 11 | 55 | 2026-06-09 |
| `deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 393216 | text, image | yes | yes | 0.35 | 1.32 | 2026-10-17 |
| `gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262144 | 32768 | text, image | yes | yes | 0.07 | 0.34 | 2026-04-02 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 393216 | text, image | yes | yes | 0.5 | 1.5 | 2026-09-10 |
| `minimax-m3` | MiniMax-M3 | 512000 | 512000 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `claude-sonnet-5-5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `claude-opus-4-5` | Claude Opus 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `nemotron-3-ultra-550b-a55b` | Nemotron 3 Ultra 550B A55B | 1048576 | 65536 | text | yes | yes | 0 | 0 | 2026-06-04 |
| `mistral-large-4` | Mistral Large 4 | 524288 | 262144 | text, image | yes | yes | 0.68 | 2.09 | 2026-10-05 |
| `gpt-6.1-terra@us` | GPT-6.1 Terra (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `claude-opus-4-7@eu` | Claude Opus 4.7 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 5.5 | 27.5 | 2026-04-16 |
| `gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `claude-sonnet-5-5@apac` | Claude Sonnet 5.5 (APAC) | 1000000 | 128000 | text, image, pdf | yes | yes | 2.2 | 11 | 2026-09-28 |
| `gpt-5.4@us` | GPT-5.4 (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `gemini-4-neon@eu` | Gemini 4 Neon (EU) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3.3 | 16.5 | 2026-11-18 |
| `qwen3.8-2.4T-A95B` | Qwen3.8 2.4T A95B | 262144 | 262144 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `mistral-large-4@eu` | Mistral Large 4 (EU) | 524288 | 262144 | text, image | yes | yes | 0.68 | 2.09 | 2026-10-05 |
| `gpt-5.6-luna@us` | GPT-5.6 Luna (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `nemotron-3.5-lightning-30b-a3b` | Nemotron 3.5 Lightning 30B A3B | 1048576 | 65536 | text | yes | yes | 0 | 0 | 2026-08-11 |
| `qwen3.8-2.4T-A95B@eu` | Qwen3.8 2.4T A95B (EU) | 1000000 | 262144 | text | yes | yes | 2.5 | 6 | 2026-08-12 |
| `claude-fable-5.1@eu` | Claude Fable 5.1 (EU) | 1000000 | 128000 | text, image, pdf | yes | yes | 11 | 55 | 2026-09-01 |
| `nemotron-3-nano-omni-30b-a3b-reasoning` | Nemotron 3 Nano Omni 30B A3B Reasoning | 131072 | 20480 | text, image, video, audio | yes | yes | 0 | 0 | 2026-04-28 |
| `gpt-5.6-terra@us` | GPT-5.6 Terra (US) | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `claude-sonnet-5@us` | Claude Sonnet 5 (US) | 1000000 | 128000 | text, image, pdf | yes | yes | 2.2 | 11 | 2026-06-30 |
| `gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3 | 15 | 2026-11-18 |
| `grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `grok-4.3` | Grok 4.3 | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `ergo-1.0` | Ergo 1.0 | 1048568 | 131072 | text | yes | yes | 1 | 3 | 2026-12-01 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 11 | 55 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `REQUESTY_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://router.requesty.ai/v1`; `REQUESTY_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
