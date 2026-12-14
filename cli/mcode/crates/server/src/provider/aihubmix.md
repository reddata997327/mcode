# AIHubMix

- **id** `aihubmix`
- **kind** `openai` — `POST https://aihubmix.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://aihubmix.com/v1`
- **base override** `AIHUBMIX_BASE_URL`
- **models endpoint** `GET /models`
- **key** `AIHUBMIX_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 139 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `coding-minimax-m2.7-free` | Coding MiniMax M2.7 (Free) | 204800 | 128100 | text | yes | yes | 0 | 0 | 2026-03-18 |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1000000 | 384000 | text | yes | yes | 0.142 | 0.284 | 2026-07-31 |
| `gpt-5.2-codex` | GPT-5.2 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `gpt-4.1-nano` | GPT-4.1 nano | 1047576 | 32768 | text, image | yes | no | 0.1 | 0.4 | 2025-04-14 |
| `claude-opus-4-5-think` | Claude Opus 4.5 Thinking | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `qwen3.5-397b-a17b` | Qwen3.5 397B-A17B | 262144 | 65536 | text, image, video | yes | yes | 0.1644 | 0.9864 | 2026-02-15 |
| `coding-minimax-m2.7` | Coding MiniMax M2.7 | 204800 | 128100 | text | yes | yes | 0.2 | 0.2 | 2026-03-18 |
| `gemini-4-argon` | Gemini 4 Argon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 10 | 2026-10-13 |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.48 | 0.96 | 2026-09-22 |
| `gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `qwen3.7-plus` | Qwen3.7 Plus | 991000 | 131072 | text, image, video | yes | yes | 0.282 | 1.128 | 2026-06-02 |
| `gemma-4-31b-it-free` | Gemma 4 31B IT (free) | 262144 | 32768 | text, image | yes | yes | 0 | 0 | 2026-04-02 |
| `gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 32768 | text, image, video | yes | yes | 0.95 | 3.9995 | 2026-06-12 |
| `gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `nemotron-3-nano-omni-30b-a3b-reasoning-free` | Nemotron 3 Nano Omni 30B A3B Reasoning (free) | 256000 | 65536 | text, image, video, audio | yes | yes | 0 | 0 | 2026-04-28 |
| `claude-sonnet-4-5` | Claude Sonnet 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 3.3 | 16.5 | 2025-09-29 |
| `minimax-m2.7` | MiniMax M2.7 | 204800 | 128000 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `mimo-v2.6-pro-ultraspeed` | MiMo-V2.6-Pro-UltraSpeed | 1048576 | 131072 | text, image, audio, video | yes | yes | 4.8 | 9.6 | 2026-09-22 |
| `gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `doubao-seed-2-0-lite-260428` | Doubao Seed 2.0 Lite 260428 | 256000 | 128000 | text, image, video, audio, pdf | yes | yes | 0.09041 | 0.54246 | 2026-04-28 |
| `gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image | yes | yes | 4 | 20 | 2026-07-09 |
| `glm-4.5v` | GLM-4.5V | 64000 | 16384 | text, image, video, pdf | yes | yes | 0.274 | 1.096 | 2025-08-11 |
| `deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1000000 | 384000 | text | yes | yes | 0.6918 | 2.0754 | 2026-08-13 |
| `gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.375 | 4.675 | 2026-09-02 |
| `gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `gemini-3.1-pro-preview-customtools` | Gemini 3.1 Pro Preview Custom Tools | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `claude-opus-5-5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `coding-glm-5.1` | Coding GLM 5.1 | 202752 | 131072 | text | yes | yes | 0.06 | 0.22 | 2026-04-07 |
| `nemotron-3-super-120b-a12b-free` | Nemotron 3 Super 120B A12B (free) | 262144 | 262144 | text | yes | yes | 0 | 0 | 2026-03-11 |
| `qwen3-vl-plus` | Qwen3-VL Plus | 262144 | 32768 | text, image, video | yes | yes | 0.137 | 1.37 | 2025-09-23 |
| `qwen3.5-plus` | Qwen3.5 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.1096 | 0.6576 | 2026-02-16 |
| `hy4-preview` | Hy4 preview | 1048576 | 65536 | text | yes | yes | 0.845 | 2.535 | 2026-08-28 |
| `qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.0564 | 0.4512 | 2026-02-23 |
| `gpt-5.1-codex` | GPT-5.1 Codex | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `qwen3.7-max` | Qwen3.7 Max | 991000 | 131072 | text | yes | yes | 1.69 | 5.07 | 2026-05-21 |
| `doubao-seed-2-0-pro` | Doubao Seed 2.0 Pro | 256000 | 128000 | text, image, video, pdf | yes | yes | 0.4958 | 2.479 | 2026-02-14 |
| `claude-opus-4-7-think` | Claude Opus 4.7 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `step-3.7-flash` | Step 3.7 Flash | 256000 | 256000 | text, image, video | yes | yes | 0.22 | 1.32 | 2026-05-29 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.11268 | 0.39438 | 2026-08-26 |
| `qwen3.8-max-free` | Qwen3.8 Max (free) | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0 | 0 | 2026-08-03 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2.2 | 11 | 2026-11-10 |
| `qwen3.6-plus` | Qwen3.6 Plus | 991000 | 65536 | text, image, video | yes | yes | 0.282 | 1.692 | 2026-04-02 |
| `claude-opus-4-8-think` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `coding-glm-5.3-free` | GLM-5.3 (Coding, free) | 1000000 | 131072 | text | yes | yes | 0 | 0 | 2026-08-14 |
| `nemotron-3.5-lightning-free` | Nemotron 3.5 Lightning 30B A3B (free) | 262144 | 262144 | text | yes | yes | 0 | 0 | 2026-08-11 |
| `qwen3.8-omni-flash` | Qwen3.8 Omni Flash | 1000000 | 131072 | text, image, audio, video | yes | yes | 0.1126 | 0.380025 | 2026-09-17 |
| `gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `qwen3.5-27b` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.0846 | 0.6768 | 2026-02-23 |
| `glm-4.6` | GLM-4.6 | 200000 | 131072 | text | yes | yes | 0.273974 | 1.0959 | 2025-09-30 |
| `claude-fable-5-1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 11 | 55 | 2026-09-01 |
| `gemini-3-flash-preview` | Gemini 3 Flash Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 262000 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `hy3` | Hy3 | 256000 | 128000 | text | yes | yes | 0.1562 | 0.6248 | 2026-07-06 |
| `gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `coding-minimax-m2.7-highspeed` | Coding MiniMax M2.7 Highspeed | 204800 | 128100 | text | yes | yes | 0.2 | 0.2 | 2026-03-18 |
| `claude-opus-4-6-think` | Claude Opus 4.6 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `step-5-preview` | Step 5 Preview | 1000000 | 64000 | text, image, video | yes | yes | 1.08 | 3.0888 | 2026-09-16 |
| `gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `glm-5.3` | GLM-5.3 | 1000000 | 131072 | text | yes | yes | 1.1268 | 3.9438 | 2026-08-14 |
| `gpt-4.1-mini` | GPT-4.1 mini | 1047576 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `kimi-k2.5` | Kimi K2.5 | 262144 | 32768 | text, image, video | yes | yes | 0.6 | 3 | 2026-01-27 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `grok-build-0.1` | Grok Build 0.1 | 256000 | 256000 | text, image | yes | yes | 1 | 2 | 2026-04-16 |
| `gpt-5.1-codex-mini` | GPT-5.1 Codex mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-11-13 |
| `o3` | o3 | 200000 | 100000 | text, image, pdf | yes | yes | 2 | 8 | 2025-04-16 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `o4-mini` | o4-mini | 200000 | 100000 | text, image, pdf | yes | yes | 1.1 | 4.4 | 2025-04-16 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `qwen3.5-122b-a10b` | Qwen3.5 122B-A10B | 262144 | 65536 | text, image, video | yes | yes | 0.1126 | 0.9008 | 2026-02-23 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `coding-glm-5.2-free` | GLM-5.2 (Coding, free) | 1000000 | 131072 | text | yes | yes | 0 | 0 | 2026-06-13 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1000000 | 384000 | text, image | yes | yes | 0.155 | 0.62 | 2026-08-21 |
| `claude-haiku-4-5` | Claude Haiku 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 1.1 | 5.5 | 2025-10-15 |
| `glm-4.6v` | GLM-4.6V | 131072 | 32768 | text, image, video, pdf | yes | yes | 0.137 | 0.411 | 2025-12-08 |
| `gemma-4-26b-a4b-it-free` | Gemma 4 26B A4B IT (free) | 262144 | 32768 | text, image | yes | yes | 0 | 0 | 2026-04-02 |
| `glm-5.2` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 1.1268 | 3.9438 | 2026-06-13 |
| `kimi-k2.7-code-highspeed` | Kimi K2.7 Code Highspeed | 262144 | 32768 | text, image, video | yes | yes | 1.9 | 7.999 | 2026-06-12 |
| `longcat-2.0` | LongCat-2.0 | 1000000 | 131072 | text | yes | yes | 0.7746 | 3.0984 | 2026-06-30 |
| `muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.375 | 4.675 | 2026-08-05 |
| `qwen3.8-max` | Qwen3.8 Max | 991000 | 131072 | text, image, video | yes | yes | 1.69 | 5.07 | 2026-08-03 |
| `qwen3.5-flash` | Qwen3.5 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.0282 | 0.282 | 2026-02-23 |
| `gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `nemotron-3-ultra-550b-a55b-free` | Nemotron 3 Ultra 550B A55B (free) | 1000000 | 128000 | text | yes | yes | 0 | 0 | 2026-06-04 |
| `qwen3.6-flash` | Qwen3.6 Flash | 991000 | 65536 | text, image, video | yes | yes | 0.169 | 1.014 | 2026-04-27 |
| `gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image | yes | yes | 2.2 | 6.6 | 2026-07-08 |
| `mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.155 | 0.31 | 2026-09-22 |
| `qwen3.7-flash` | Qwen3.7 Flash | 991000 | 131072 | text, image, video | yes | yes | 0.0282 | 0.1128 | 2026-07-15 |
| `qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.1126 | 0.380025 | 2026-08-26 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `gpt-4o` | GPT-4o | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-05-13 |
| `grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `muse-spark-1.1` | Muse Spark 1.1 | 1048576 | 131072 | text, image, video, audio, pdf | yes | yes | 1.375 | 4.675 | 2026-04-08 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1000000 | 64000 | text, image, audio, video | yes | yes | 0.75 | 3.75 | 2026-05-19 |
| `coding-glm-5.1-free` | Coding GLM 5.1 (free) | 202752 | 131072 | text | yes | yes | 0 | 0 | 2026-04-07 |
| `glm-4.7-flash-free` | GLM-4.7-Flash (free) | 202752 | 131072 | text | yes | yes | 0 | 0 | 2026-01-19 |
| `gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `claude-sonnet-4-6-think` | Claude Sonnet 4.6 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `ling-3.0-flash-free` | Ling 3.0 Flash (free) | 262144 | 32768 | text | yes | yes | 0 | 0 | 2026-07-23 |
| `doubao-seed-2-0-mini-260428` | Doubao Seed 2.0 Mini 260428 | 256000 | 128000 | text, image, video, audio, pdf | yes | yes | 0.030136 | 0.30136 | 2026-04-28 |
| `claude-haiku-5-5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 32768 | text, image, video | yes | yes | 0.95 | 4 | 2026-04-20 |
| `gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `claude-sonnet-4-5-think` | Claude Sonnet 4.5 Thinking | 200000 | 64000 | text, image, pdf | yes | yes | 3.3 | 16.5 | 2025-09-29 |
| `qwen3.8-flash-free` | Qwen3.8 Flash (free) | 1000000 | 131072 | text, image, video | yes | yes | 0 | 0 | 2026-08-26 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1000000 | 384000 | text, image | yes | yes | 0.155 | 0.62 | 2026-09-10 |
| `minimax-m3` | MiniMax-M3 | 1000000 | 524288 | text, image, video | yes | yes | 0.288 | 1.152 | 2026-06-01 |
| `claude-sonnet-5-5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `qwen3-coder-next` | Qwen3 Coder Next | 262144 | 65536 | text | yes | no | 0.137 | 0.548 | 2026-02-03 |
| `claude-opus-4-5` | Claude Opus 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `doubao-seed-2-0-code-preview` | Doubao Seed 2.0 Code Preview | 256000 | 128000 | text, image, video, pdf | yes | yes | 0.4822 | 2.411 | 2026-02-14 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image | yes | yes | 2 | 12 | 2026-07-09 |
| `qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.254 | 1.524 | 2026-04-17 |
| `claude-fable-5-2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8.8 | 44 | 2026-11-09 |
| `glm-4.7` | GLM-4.7 | 200000 | 131072 | text | yes | yes | 0.273974 | 1.0959 | 2025-12-22 |
| `deepseek-v4-flash-0731-fast` | DeepSeek V4 Flash 0731 Fast | 1000000 | 384000 | text | yes | yes | 0.28 | 1.4 | 2026-07-31 |
| `glm-5v-turbo` | GLM 5 Vision Turbo | 202752 | 131072 | text, image, video, pdf | yes | yes | 0.7042 | 3.09848 | 2026-04-01 |
| `gemini-2.5-pro` | Gemini 2.5 Pro | 1048576 | 65536 | text, image, audio, video, pdf | yes | yes | 1.25 | 10 | 2025-06-17 |
| `gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3.3 | 16.5 | 2026-11-18 |
| `grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `grok-4.3` | Grok 4.3 | 1000000 | 30000 | text, image | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `coding-glm-5.3-flash-free` | GLM-5.3-Flash (Coding, free) | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0 | 0 | 2026-08-26 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 11 | 55 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `AIHUBMIX_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://aihubmix.com/v1`; `AIHUBMIX_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
