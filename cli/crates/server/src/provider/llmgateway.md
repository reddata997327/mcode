# LLM Gateway

- **id** `llmgateway`
- **kind** `openai` — `POST https://api.llmgateway.io/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.llmgateway.io/v1`
- **base override** `LLMGATEWAY_BASE_URL`
- **models endpoint** `GET /models`
- **key** `LLMGATEWAY_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 217 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `deepseek-v4-flash-0731` | deepseek-v4-flash-0731 | 1050000 | 384000 | text | yes | yes | 0.08 | 0.18 | 2026-07-31 |
| `qwen3.6-27b` | Qwen3.6 27B | 16384 | 16384 | text, image, video | yes | yes | 0.12 | 1.08 | 2026-04-22 |
| `gpt-5.2-codex` | GPT-5.2 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `gpt-4.1-nano` | GPT-4.1 Nano | 1000000 | 32768 | text, image | yes | no | 0.1 | 0.4 | 2025-04-14 |
| `muse-spark-1.2-contributor` | Muse Spark 1.2 Contributor | 1048576 | 1048576 | text, image | yes | yes | 0.1 | 0.2 | 2026-08-06 |
| `qwen3.8-27b` | Qwen3.8 27B | 1000000 | 131072 | text, image, video | yes | yes | 0.08 | 0.35 | 2026-08-14 |
| `qwen3-vl-235b-a22b-instruct` | Qwen3 VL 235B A22B Instruct | 262144 | 8192 | text, image | yes | no | 0.2 | 0.88 | 2025-09-23 |
| `qwen3-vl-30b-a3b-instruct` | Qwen3 VL 30B A3B Instruct | 262144 | 8192 | text, image | yes | no | 0.15 | 0.6 | 2025-10-04 |
| `ling-3.0-flash-vl` | Ling 3.0 Flash VL | 131072 | 131072 | text, image | yes | yes | 0.06 | 0.18 | 2026-09-10 |
| `gemini-4-argon` | Gemini 4 Argon | 1048576 | 1048576 | text, image, audio | yes | yes | 4 | 20 | 2026-10-13 |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `deepseek-v4.1-flash-abliterated` | DeepSeek V4.1 Flash Abliterated | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1.2 | 2026-12-05 |
| `hy4-flash` | Hy4 Flash | 1048576 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1048576 | 524288 | text, image, video | yes | yes | 0.1 | 0.5 | 2026-10-19 |
| `mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `glm-5.1` | GLM-5.1 | 204800 | 131072 | text | yes | yes | 1.38 | 4.4 | 2026-04-07 |
| `gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `fugu-max` | Fugu Max | 1000000 | 1000000 | text, image | yes | yes | 2 | 6 | 2026-09-11 |
| `qwen3.7-plus` | Qwen3.7 Plus | 983616 | 131072 | text, image, video | yes | yes | 0.4 | 1.6 | 2026-06-02 |
| `gpt-oss-20b` | GPT OSS 20B | 131072 | 32766 | text | yes | yes | 0.04 | 0.19 | 2025-08-05 |
| `grok-4` | Grok 4 | 256000 | 256000 | text, image | yes | no | 3 | 15 | 2025-07-09 |
| `gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.737 | 3.08 | 2026-06-12 |
| `minimax-m2.5-highspeed` | MiniMax-M2.5-highspeed | 204800 | 131072 | text | yes | yes | 0.6 | 2.4 | 2026-02-13 |
| `deepseek-v4.1-flash-1017-ultrafast` | DeepSeek V4.1 Flash 1017 Ultra-fast | 1048576 | 1048576 | text, image | yes | yes | 1.2 | 4.8 | 2026-12-03 |
| `muse-ember-1.0` | Muse Ember 1.0 | 1048576 | 524288 | text, image, video, pdf, audio | yes | yes | 0.1 | 0.5 | 2026-11-09 |
| `gpt-4.1` | GPT-4.1 | 1000000 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `kimi-k3-fast` | Kimi K3 | 1048576 | 1040384 | text, image, video | yes | yes | 4.5 | 22.5 | 2026-07-16 |
| `codestral-2508` | Codestral | 256000 | 16384 | text | no | no | 0.3 | 0.9 | 2025-07-30 |
| `qwen4-max` | Qwen4 Max | 1000000 | 262144 | text, image, video, pdf | yes | yes | 1.45 | 4.25 | 2026-11-16 |
| `gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `kimi-k3.1-pro-abliterated` | Kimi K3.1 Pro Abliterated | 1048576 | 1048576 | text | yes | yes | 5 | 28 | 2026-12-05 |
| `claude-sonnet-4-5` | Claude Sonnet 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `minimax-m2.7` | MiniMax-M2.7 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `glm-4.7-flashx` | GLM-4.7-FlashX | 200000 | 131072 | text | yes | yes | 0.07 | 0.4 | 2026-01-19 |
| `mimo-v2.6-pro-ultraspeed` | MiMo V2.6 Pro UltraSpeed | 1000000 | 131072 | text, image, audio, video | yes | yes | 4.35 | 8.7 | 2026-09-22 |
| `gpt-6-astra` | GPT-6 Astra | 1050000 | 1050000 | text, image | yes | yes | 10 | 50 | 2026-09-04 |
| `gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-07-09 |
| `glm-4.5v` | GLM-4.5V | 128000 | 16384 | text, image, video | yes | yes | 0.6 | 1.8 | 2025-08-11 |
| `muse-wonder-1.0` | Muse Wonder | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 4 | 20 | 2026-10-12 |
| `gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.25 | 2026-04-02 |
| `auto` | Auto Route | 128000 | 16384 | text, image | yes | no | 0 | 0 | 2024-01-01 |
| `glm-5.3-flashx` | GLM-5.3 FlashX | 1048576 | 1000000 | text, image | yes | yes | 0.37 | 1.25 | 2026-09-18 |
| `deepseek-v4-pro-0813` | deepseek-v4-pro-0813 | 1000000 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image | yes | yes | 3.8 | 19 | 2026-10-23 |
| `gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 1048576 | text, image, audio | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `grok-4-20-beta-0309-reasoning` | Grok 4.20 (Reasoning) | 2000000 | 30000 | text, image, pdf | yes | yes | 2 | 6 | 2026-03-09 |
| `gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `glm-4.6v-flashx` | GLM-4.6V FlashX | 128000 | 16000 | text, image | yes | yes | 0.04 | 0.4 | 2025-12-08 |
| `gpt-5-pro` | GPT-5 Pro | 400000 | 272000 | text, image | yes | yes | 15 | 120 | 2025-10-06 |
| `ling-3.1-flash` | Ling 3.1 Flash | 1000000 | 32768 | text | yes | yes | 0.3 | 0.9 | 2026-09-29 |
| `claude-opus-5-5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `glm-5.2-fast` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 2.1256 | 6.776 | 2026-06-13 |
| `qwen35-397b-a17b` | Qwen3.5 397B-A17B | 262144 | 65536 | text, image, video | yes | yes | 0.6 | 3.6 | 2026-02-15 |
| `qwen3-vl-plus` | Qwen3-VL Plus | 262144 | 32768 | text, image, video | yes | yes | 0.2 | 1.6 | 2025-09-23 |
| `minimax-m2.7-highspeed` | MiniMax-M2.7-highspeed | 204800 | 131072 | text | yes | yes | 0.6 | 2.4 | 2026-03-18 |
| `pixtral-large-2502` | Pixtral Large 25.02 | 131072 | 8192 | text, image | yes | no | 2 | 6 | 2025-04-08 |
| `glm-5` | GLM-5 | 202800 | 131072 | text | yes | yes | 0.573 | 2.58 | 2026-02-12 |
| `glm-5.3-prime` | GLM-5.3 Prime | 1048576 | 1048576 | text | yes | yes | 2.8 | 8.8 | 2026-09-23 |
| `deepseek-v4-flash` | DeepSeek V4 Flash | 1048576 | 384000 | text | yes | yes | 0.076 | 0.153 | 2026-04-24 |
| `hy4-preview` | Hy4 preview | 1048576 | 65536 | text | yes | yes | 0.834 | 2.501 | 2026-08-28 |
| `ling-3.0-flash` | InclusionAI Ling 3.0 Flash | 262144 | 262144 | text | yes | yes | 0.06 | 0.18 | 2026-07-23 |
| `qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.25 | 2 | 2026-02-23 |
| `gpt-5.1-codex` | GPT-5.1 Codex | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `grok-4-20-non-reasoning` | Grok 4.20 (Non-Reasoning) | 2000000 | 30000 | text, image, pdf | yes | no | 1.25 | 2.5 | 2026-03-09 |
| `qwen3.7-max` | Qwen3.7 Max | 983616 | 131072 | text | yes | yes | 2.5 | 7.5 | 2026-05-21 |
| `kimi-k2` | Kimi K2 | 131072 | 16384 | text | yes | no | 0.57 | 2.3 | 2025-07-11 |
| `kolibri-1` | Kolibri 1 | 262144 | 262144 | text | yes | yes | 0.08 | 0.33 | 2026-10-03 |
| `glm-4.5-air` | GLM-4.5-Air | 128000 | 98304 | text | yes | yes | 0.2 | 1.1 | 2025-07-28 |
| `grok-4-20-beta-0309-non-reasoning` | Grok 4.20 (Non-Reasoning) | 2000000 | 30000 | text, image, pdf | yes | no | 2 | 6 | 2026-03-09 |
| `kimi-k2.8-preview` | Kimi K2.8 Preview | 1000000 | 1000000 | text, image, video | yes | yes | 1 | 4 | 2026-09-11 |
| `gpt-4o-mini` | GPT-4o mini | 128000 | 16384 | text, image, pdf | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `mistral-medium-3-5` | Mistral Medium 3.5 | 262144 | 262144 | text, image | yes | no | 1.5 | 7.5 | 2026-04-28 |
| `step-3.7-flash` | Step 3.7 Flash | 262144 | 256000 | text, image, video | yes | yes | 0.2 | 1.15 | 2026-05-29 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image | yes | yes | 30 | 180 | 2026-03-05 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video, pdf | yes | yes | 0.07 | 0.245 | 2026-08-26 |
| `glm-4.5-airx` | GLM-4.5 AirX | 128000 | 16384 | text | yes | no | 1.1 | 4.5 | 2025-07-28 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1050000 | 384000 | text | yes | yes | 0.66 | 1.98 | 2026-04-24 |
| `mistral-large-latest` | Mistral Large (latest) | 128000 | 128000 | text, image | yes | no | 4 | 12 | 2024-11-01 |
| `qwen3.6-plus` | Qwen3.6 Plus | 983616 | 65536 | text, image, video | yes | yes | 0.5 | 3 | 2026-04-02 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `qwen3-30b-a3b` | Qwen3 30B A3B | 8192 | 8192 | text | yes | yes | 0.076 | 0.228 | 2025-04-28 |
| `qwen4-35b-a3b` | Qwen4 35B A3B | 1048576 | 262144 | text, image, video | yes | yes | 0.05 | 0.3 | 2026-12-04 |
| `qwen3.8-omni-flash` | Qwen3.8 Omni Flash | 983616 | 131072 | text, image, audio, video | yes | yes | 0.15 | 0.47 | 2026-09-17 |
| `gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 2.7 | 13.5 | 2026-07-16 |
| `seed-2-0-mini-260428` | Seed 2.0 Mini (260428) | 262144 | 262144 | text, image | yes | yes | 0.1 | 0.4 | 2026-04-28 |
| `gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `qwen3.5-27b` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.3 | 2.4 | 2026-02-23 |
| `glm-4.6` | GLM-4.6 | 204800 | 131072 | text | yes | yes | 0.55 | 2.2 | 2025-09-30 |
| `claude-fable-5-1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `gemini-3-flash-preview` | Gemini 3 Flash Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `gpt-oss-120b` | GPT OSS 120B | 131072 | 32766 | text | yes | yes | 0.0291 | 0.1455 | 2025-08-05 |
| `qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 1009981 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `hy3` | Hy3 | 262144 | 128000 | text | yes | yes | 0.132 | 0.528 | 2026-07-06 |
| `reka-edge-2603` | Reka Edge 2603 | 16384 | 16384 | text, image | yes | no | 0.1 | 0.1 | 2026-10-09 |
| `gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image, video, audio | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `deepseek-v4.1-flash-cyber` | DeepSeek V4.1 Flash Cyber | 1040000 | 1040000 | text, image | yes | yes | 0.3 | 1 | 2026-10-29 |
| `minimax-m2.1-lightning` | MiniMax M2.1 Lightning | 196608 | 131072 | text | no | yes | 0.12 | 0.48 | 2025-12-23 |
| `deepseek-v3.2` | DeepSeek V3.2 | 160000 | 16384 | text, image | yes | yes | 0.26 | 0.38 | 2025-12-01 |
| `grok-4-7` | Grok 4.7 | 524288 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `ministral-14b-2512` | Ministral 14B | 262144 | 8192 | text, image | no | no | 0.2 | 0.2 | 2025-12-02 |
| `seed-2-0-code-preview-260328` | Seed 2.0 Code Preview (260328) | 262144 | 262144 | text, image | yes | yes | 0.5 | 3 | 2026-03-28 |
| `step-5-preview` | Step 5 Preview | 1000000 | 65536 | text, image, video | yes | yes | 1 | 2.7 | 2026-09-16 |
| `grok-4-1-fast-reasoning` | Grok 4.1 Fast Reasoning | 128000 | 30000 | text, image | yes | yes | 0.2 | 0.5 | 2025-11-19 |
| `minimax-m2.1` | MiniMax-M2.1 | 196608 | 131072 | text | yes | yes | 0.27 | 1.1 | 2025-12-23 |
| `grok-4-3` | Grok 4.3 | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `glm-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 0.45 | 1.8 | 2026-08-14 |
| `gpt-4.1-mini` | GPT-4.1 mini | 1000000 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `kimi-k2.5` | Kimi K2.5 | 262144 | 262144 | text, image, video | yes | yes | 0.574 | 3.011 | 2026-01-27 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `qwen-plus-latest` | Qwen Plus Latest | 1000000 | 8192 | text, image | yes | no | 0.4 | 1.2 | 2025-01-25 |
| `gpt-5.1-codex-mini` | GPT-5.1 Codex mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-11-13 |
| `ministral-3b-2512` | Ministral 3B | 131072 | 8192 | text, image | no | no | 0.1 | 0.1 | 2025-12-02 |
| `gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `o3` | o3 | 200000 | 100000 | text, image, pdf | yes | yes | 2 | 8 | 2025-04-16 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 1000000 | text, image | no | yes | 2 | 10 | 2026-06-30 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `glm-4.5` | GLM-4.5 | 128000 | 98304 | text | yes | yes | 0.6 | 2.2 | 2025-07-28 |
| `glm-4-32b-0414-128k` | GLM-4-32B-0414-128K | 128000 | 16384 | text | yes | no | 0.1 | 0.1 | 2025-04-14 |
| `glm-5-turbo` | GLM-5-Turbo | 200000 | 131072 | text | yes | yes | 1.2 | 4 | 2026-03-16 |
| `qwen3.5-122b-a10b` | Qwen3.5 122B-A10B | 262144 | 65536 | text, image, video | yes | yes | 0.4 | 3.2 | 2026-02-23 |
| `sonar` | Sonar | 130000 | 4096 | text | no | no | 0.25 | 2.5 | 2025-01-21 |
| `qwen-flash` | Qwen Flash | 1000000 | 32768 | text | yes | yes | 0.05 | 0.4 | 2025-07-28 |
| `mistral-small-2603` | Mistral Small 4 | 262144 | 256000 | text, image | yes | yes | 0.15 | 0.6 | 2026-03-16 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `ministral-8b-2512` | Ministral 8B | 262144 | 8192 | text, image | no | no | 0.15 | 0.15 | 2025-12-02 |
| `claude-haiku-4-5-20251001` | Claude Haiku 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `grok-4-20-reasoning` | Grok 4.20 (Reasoning) | 2000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-09 |
| `nemotron-3-ultra-550b` | Nemotron 3 Ultra 550B A55B | 262144 | 128000 | text | yes | yes | 0.5 | 2.2 | 2026-06-04 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 384000 | text, image | yes | yes | 0.44 | 1.32 | 2026-08-21 |
| `claude-haiku-4-5` | Claude Haiku 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `deepseek-v4.1-flash-latest` | deepseek-v4.1-flash-latest | 1050000 | 1050000 | text, image | yes | yes | 0.0776 | 0.58685 | 2026-10-17 |
| `inkling-2-mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.075 | 0.3 | 2026-11-20 |
| `kimi-k3.1-pro-prime` | Kimi K3.1 Pro Prime | 1048576 | 1048576 | text, image | yes | yes | 4 | 20 | 2026-11-20 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 1.9 | 9.5 | 2026-10-23 |
| `hy-mt2-plus` | Hy-MT2 Plus | 8192 | 8192 | text | yes | no | 0.074 | 0.295 | 2026-05-21 |
| `glm-4.6v` | GLM-4.6V | 128000 | 32768 | text, image, video | yes | yes | 0.3 | 0.9 | 2025-12-08 |
| `sakana-namazu` | Sakana Namazu | 262144 | 65536 | text, image, pdf | yes | yes | 1.9 | 6 | 2026-08-03 |
| `glm-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 0.582 | 1.94 | 2026-06-13 |
| `gpt-5.2-pro` | GPT-5.2 Pro | 400000 | 128000 | text, image | yes | yes | 21 | 168 | 2025-12-11 |
| `kimi-k2.7-code-highspeed` | Kimi K2.7 Code Highspeed | 262144 | 262144 | text, image, video | yes | yes | 1.9 | 8 | 2026-06-12 |
| `muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `qwen3.8-max` | Qwen3.8 Max Preview | 1000000 | 1000000 | text, image | yes | yes | 1.54 | 4.631 | 2026-07-19 |
| `seed-2-0-pro-260328` | Seed 2.0 Pro (260328) | 262144 | 262144 | text, image | yes | yes | 0.5 | 3 | 2026-03-28 |
| `gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `beam-1.0-501b-a23b` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | 0.4 | 1.2 | 2026-10-05 |
| `minimax-m2` | MiniMax-M2 | 196608 | 131072 | text | yes | yes | 0.2 | 1 | 2025-10-27 |
| `muse-spark-1.3-contributor` | Muse Spark 1.3 Contributor | 1048576 | 1048576 | text, image | yes | yes | 0.1 | 0.2 | 2026-09-02 |
| `qwen3-32b` | Qwen3 32B | 32768 | 16384 | text | yes | yes | 0.36 | 0.87 | 2025-04-28 |
| `devstral-2512` | Devstral 2 | 262144 | 262144 | text | yes | no | 0.4 | 2 | 2025-12-09 |
| `qwen3.6-flash` | Qwen3.6 Flash | 983616 | 65536 | text, image, video | yes | yes | 0.25 | 1.5 | 2026-04-27 |
| `gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `mistral-small-2506` | Mistral Small 3.2 | 128000 | 16384 | text, image | yes | no | 0.1 | 0.3 | 2025-06-20 |
| `fugu-ultra` | Fugu Ultra | 1000000 | 1000000 | text, image | yes | yes | 5 | 30 | 2026-06-15 |
| `gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `hy4` | Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `qwen3-14b` | Qwen3 14B | 16384 | 16384 | text | yes | no | 0.0608 | 0.1824 | 2025-04-28 |
| `mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.1358 | 0.2716 | 2026-09-22 |
| `qwen3.7-flash` | Qwen3.7 Flash | 983616 | 983616 | text, image | yes | yes | 0.03 | 0.13 | 2026-07-15 |
| `qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `gpt-4o` | GPT-4o | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-05-13 |
| `muse-spark-1.1` | Muse Spark 1.1 | 1048576 | 131072 | text, image, pdf, video, audio | yes | yes | 1.25 | 4.25 | 2026-04-08 |
| `glm-5.4` | GLM-5.4 | 1048576 | 131072 | text, image, video, pdf | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `mistral-large-2512` | Mistral Large 3 | 262144 | 262144 | text, image | yes | no | 0.5 | 1.5 | 2025-12-02 |
| `minimax-m2.5` | MiniMax-M2.5 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `grok-4-5` | Grok 4.5 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-07-08 |
| `seed-2-0-lite-260428` | Seed 2.0 Lite (260428) | 262144 | 262144 | text, image | yes | yes | 0.25 | 2 | 2026-04-28 |
| `gemini-pro-latest` | Gemini Pro Latest | 1048576 | 65536 | text, image | yes | yes | 2 | 12 | 2026-02-27 |
| `gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `fugu-ultra-v2.0` | Fugu Ultra v2.0 | 1000000 | 1000000 | text, image | yes | yes | 5 | 30 | 2026-09-11 |
| `qwen-max` | Qwen Max | 32768 | 8192 | text | yes | no | 1.6 | 6.4 | 2024-04-03 |
| `claude-haiku-5-5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.8 | 3.4 | 2026-04-20 |
| `gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `qwen-plus` | Qwen Plus | 131072 | 32768 | text | yes | yes | 0.4 | 1.2 | 2024-01-25 |
| `deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1050000 | 1050000 | text, image | yes | yes | 0.0776 | 0.58685 | 2026-10-17 |
| `qwen3-coder-flash` | Qwen3 Coder Flash | 997952 | 65536 | text | yes | no | 0.3 | 1.5 | 2025-07-28 |
| `gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262144 | 32768 | text, image | yes | yes | 0.06499 | 0.2813 | 2026-04-02 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.135 | 0.54 | 2026-09-10 |
| `minimax-m3` | MiniMax-M3 | 1000000 | 524288 | text, image, video | yes | yes | 0.28 | 1.1 | 2026-06-01 |
| `claude-sonnet-5-5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `mistral-large-4` | Mistral Large 4 | 1000000 | 262144 | text, image | yes | yes | 1.36 | 4.18 | 2026-10-05 |
| `qwen3.5-9b` | Qwen3.5 9B | 262144 | 65536 | text, image, video | yes | yes | 0.1 | 0.15 | 2026-02-23 |
| `muse-glimmer-30b` | Muse Glimmer 30B | 131072 | 131072 | text, image | yes | yes | 0.3 | 1.2 | 2026-08-10 |
| `gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.375 | 2.25 | 2026-04-17 |
| `glm-5.3-fast` | GLM-5.3 | 1000000 | 131072 | text | yes | yes | 2.8 | 8.8 | 2026-08-14 |
| `claude-fable-5-2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `deepseek-v4.1-flash-uncensored` | DeepSeek V4.1 Flash 1017 Uncensored (HeimdaLLM) | 1048576 | 1048576 | text, image | yes | yes | 0.18 | 0.65 | 2026-11-09 |
| `glm-4.7` | GLM-4.7 | 204800 | 131072 | text | yes | yes | 0.45 | 2 | 2025-12-22 |
| `glm-4.5-x` | GLM-4.5 X | 128000 | 16384 | text | yes | yes | 2.2 | 8.9 | 2025-07-28 |
| `claude-opus-4-5-20251101` | Claude Opus 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `glm-5v-turbo` | GLM-5V-Turbo | 200000 | 131072 | text, image, video, pdf | yes | yes | 1.2 | 4 | 2026-04-01 |
| `claude-sonnet-4-5-20250929` | Claude Sonnet 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `custom` | Custom Model | 128000 | 16384 | text, image | yes | no | 0 | 0 | 2024-01-01 |
| `gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3 | 15 | 2026-11-18 |
| `ergo-1.0` | Ergo 1.0 | 1048576 | 131072 | text | yes | yes | 0.9 | 2.7 | 2026-12-01 |
| `grok-4-6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `ergo-1.0-abliterated` | Amazon Ergo Abliterated | 1048576 | 1048576 | text | yes | yes | 2 | 6 | 2026-12-05 |
| `step-5` | Step 5 | 1048576 | 65536 | text, image, video | yes | yes | 1 | 2.7 | 2026-12-01 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `LLMGATEWAY_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.llmgateway.io/v1`; `LLMGATEWAY_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
