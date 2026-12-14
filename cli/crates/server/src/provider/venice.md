# Venice AI

- **id** `venice`
- **kind** `openai` — `POST https://api.venice.ai/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.venice.ai/api/v1`
- **base override** `VENICE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `VENICE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 128 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `openai-gpt-62-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-11-17 |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1000000 | 262144 | text | yes | yes | 0.13 | 0.26 | 2026-07-31 |
| `abliteration-abliterated-model-large-flash` | Abliterated Large Flash | 1000000 | 131072 | text, image | yes | yes | 1.25 | 2.5 | 2026-10-23 |
| `grok-4-20-multi-agent` | Grok 4.20 Multi-Agent | 2000000 | 128000 | text, image | no | yes | 1.42 | 2.83 | 2026-03-12 |
| `z-ai-glm-5-turbo` | GLM 5 Turbo | 200000 | 32768 | text | yes | yes | 1.2 | 4 | 2026-03-16 |
| `zai-org-glm-5-2` | GLM 5.2 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `gemini-4-argon` | Gemini 4 Argon | 1000000 | 65536 | text, image, audio, video | yes | yes | 5 | 25 | 2026-10-13 |
| `openai-gpt-56-terra` | GPT-5.6 Terra | 1000000 | 128000 | text, image | yes | yes | 2 | 12 | 2026-07-09 |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-05-28 |
| `qwen-3-8-27b` | Qwen 3.8 27B | 262144 | 65536 | text, image, video | yes | yes | 0.45 | 3.2 | 2026-08-14 |
| `venice-uncensored-role-play` | Venice Role Play Uncensored | 128000 | 4096 | text, image | yes | no | 0.5 | 2 | 2026-02-20 |
| `deepseek-v4-1-flash-1017-uncensored` | DeepSeek V4.1 Flash 1017 Uncensored | 1000000 | 131072 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-27 |
| `qwen3-vl-235b-a22b` | Qwen3 VL 235B | 128000 | 16384 | text, image | yes | no | 0.21 | 1.9 | 2026-01-16 |
| `claude-opus-5-fast` | Claude Opus 5 Fast | 1000000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-07-24 |
| `openai-gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-09-04 |
| `google-gemma-4-26b-a4b-it` | Google Gemma 4 26B A4B Instruct | 256000 | 16384 | text, image, video | yes | yes | 0.13 | 0.4 | 2026-04-02 |
| `qwen3-6-35b-a3b` | Qwen 3.6 35B A3B | 256000 | 65536 | text, image | yes | yes | 0.1 | 1 | 2026-04-17 |
| `gemini-3-5-flash-lite` | Gemini 3.5 Flash-Lite | 1000000 | 65536 | text, image, audio, video | yes | yes | 0.375 | 3.125 | 2026-07-21 |
| `qwen-3-7-max` | Qwen 3.7 Max | 1000000 | 65536 | text, image, video | yes | yes | 2.7 | 8.05 | 2026-05-21 |
| `qwen-3-6-plus` | Qwen 3.6 Plus Uncensored | 1000000 | 65536 | text, image, video | yes | yes | 0.625 | 3.75 | 2026-04-06 |
| `qwen-3-8-max` | Qwen 3.8 Max | 1000000 | 131072 | text, image, video | yes | yes | 2.5 | 7.5 | 2026-07-19 |
| `llama-3.2-3b` | Llama 3.2 3B | 128000 | 4096 | text | yes | no | 0.15 | 0.6 | 2024-09-25 |
| `gemini-3-6-flash` | Gemini 3.6 Flash | 1000000 | 65536 | text, image, audio, video | yes | yes | 0.9375 | 4.6875 | 2026-07-21 |
| `deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1000000 | 262144 | text | yes | yes | 1.65 | 4.95 | 2026-08-13 |
| `kimi-k3-1-pro` | Kimi K3.1 Pro | 1000000 | 131072 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `openai-gpt-52` | GPT-5.2 | 256000 | 65536 | text | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai-gpt-61-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-09-29 |
| `openai-gpt-56-terra-pro` | GPT-5.6 Terra Pro | 1000000 | 128000 | text, image | yes | yes | 2 | 12 | 2026-07-09 |
| `mistral-small-3-2-24b-instruct` | Mistral Small 3.2 24B Instruct | 256000 | 16384 | image, text | yes | no | 0.075 | 0.2 | 2025-06-20 |
| `venice-uncensored-1-2` | Venice Uncensored 1.2 | 128000 | 8192 | text, image | yes | no | 0.2 | 0.9 | 2026-04-01 |
| `claude-opus-5-5` | Claude Opus 5.5 | 1000000 | 128000 | text, image | yes | yes | 4 | 20 | 2026-09-22 |
| `openai-gpt-61-sol-ultrafast` | GPT-6.1 Sol Ultrafast | 1050000 | 128000 | text, image | yes | yes | 12 | 60 | 2026-09-29 |
| `glm-5-3-flash-uncensored` | GLM 5.3 Flash Uncensored | 1048576 | 131072 | text, image | yes | yes | 0.165 | 0.55 | 2026-11-13 |
| `deepseek-v4-flash` | DeepSeek V4 Flash 0423 | 1000000 | 262144 | text | yes | yes | 0.138 | 0.275 | 2026-04-24 |
| `openai-gpt-56-sol-pro` | GPT-5.6 Sol Pro | 1000000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-07-09 |
| `openai-gpt-54` | GPT-5.4 | 1000000 | 131072 | text, image | yes | yes | 2.5 | 15 | 2026-03-05 |
| `kimi-k3-fast-api` | Kimi K3 Fast | 1000000 | 131072 | text, image | yes | yes | 4.5 | 22.5 | 2026-07-16 |
| `openai-gpt-55` | GPT-5.5 | 1000000 | 131072 | text, image | yes | yes | 5 | 30 | 2026-04-23 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-04-16 |
| `seed-2-1-turbo` | Seed 2.1 Turbo | 256000 | 65536 | text, image, video | yes | yes | 0.625 | 3.125 | 2026-06-23 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1000000 | 65536 | text, image, audio, video | yes | yes | 5 | 25 | 2026-11-10 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 262144 | text | yes | yes | 1.65 | 3.301 | 2026-04-24 |
| `openai-gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `qwen3-235b-a22b-instruct-2507` | Qwen 3 235B A22B Instruct 2507 | 128000 | 16384 | text | yes | no | 0.15 | 0.75 | 2025-07-21 |
| `kimi-k3` | Kimi K3 | 1000000 | 131072 | text, image | yes | yes | 3.75 | 18.75 | 2026-07-16 |
| `amazon-ergo-1-0` | Amazon Ergo 1.0 | 1048568 | 131072 | text | yes | yes | 1 | 3 | 2026-12-01 |
| `qwen3-next-80b` | Qwen 3 Next 80b | 256000 | 16384 | text | yes | no | 0.35 | 1.9 | 2025-09 |
| `kimi-k2-6` | Kimi K2.6 | 256000 | 65536 | text, image | yes | yes | 0.75 | 3.5 | 2026-04-20 |
| `aion-labs-aion-3-0` | Aion 3.0 | 128000 | 32768 | text | yes | yes | 3.75 | 7.5 | 2026-05-05 |
| `gemini-3-5-flash` | Gemini 3.5 Flash | 1000000 | 65536 | text, image, audio, video | yes | yes | 1.55 | 9.45 | 2026-05-19 |
| `openai-gpt-54-mini` | GPT-5.4 Mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `olafangensan-glm-4.7-flash-heretic` | GLM 4.7 Flash Heretic | 200000 | 24000 | text | yes | yes | 0.07 | 0.4 | 2026-02-04 |
| `claude-fable-5-1` | Claude Fable 5.1 | 1000000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-09-01 |
| `gemini-3-flash-preview` | Gemini 3 Flash Preview | 256000 | 65536 | text, image, video, audio, pdf | yes | yes | 0.7 | 3.75 | 2025-12-17 |
| `muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image | yes | yes | 1.5625 | 5.3125 | 2026-10-15 |
| `gemini-3-7-flash` | Gemini 3.7 Flash | 1000000 | 65536 | text, image, audio, video | yes | yes | 0.9375 | 4.6875 | 2026-08-13 |
| `qwen-3-8-flash` | Qwen 3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.14 | 0.49 | 2026-08-26 |
| `qwen3-6-27b` | Qwen 3.6 27B | 256000 | 65536 | text, image, video | yes | yes | 0.32 | 3.2 | 2026-04-22 |
| `deepseek-v3.2` | DeepSeek V3.2 | 160000 | 32768 | text | yes | yes | 0.26 | 0.38 | 2025-12-01 |
| `grok-4-7` | Grok 4.7 | 500000 | 200000 | text, image | yes | yes | 2.27 | 6.8 | 2026-09-21 |
| `openai-gpt-4o-mini-2024-07-18` | GPT-4o Mini | 128000 | 16384 | text, image | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `abliteration-abliterated-model-large-v2` | Abliterated Large V2 | 1000000 | 32768 | text | yes | yes | 3 | 5 | 2026-10-01 |
| `deepseek-v4-1-flash-1017` | DeepSeek v4.1 Flash (1017) | 1000000 | 262144 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `grok-4-3` | Grok 4.3 | 1000000 | 32000 | text, image | yes | yes | 1.42 | 2.83 | 2026-04-17 |
| `aion-labs-aion-3-0-mini` | Aion 3.0 Mini | 128000 | 32768 | text | yes | yes | 0.875 | 1.75 | 2026-05-14 |
| `openai-gpt-56-luna` | GPT-5.6 Luna | 1000000 | 128000 | text, image | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai-gpt-61-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image | yes | yes | 1 | 5 | 2026-10-26 |
| `qwen-3-7-plus` | Qwen 3.7 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.5 | 2 | 2026-06-02 |
| `zai-org-glm-4.7` | GLM 4.7 | 198000 | 16384 | text | yes | yes | 0.4 | 1.75 | 2025-12-22 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-07-24 |
| `claude-opus-5-5-fast` | Claude Opus 5.5 Fast | 1000000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-09-22 |
| `openai-gpt-oss-120b` | OpenAI GPT OSS 120B | 128000 | 16384 | text | yes | yes | 0.07 | 0.3 | 2025-08-05 |
| `xiaomi-mimo-v2-6-flash` | MiMo-V2.6-Flash | 1000000 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 64000 | text, image | yes | yes | 2 | 10 | 2026-06-30 |
| `z-ai-glm-5v-turbo` | GLM 5V Turbo | 200000 | 32768 | text, image | yes | yes | 1.5 | 5 | 2026-04-01 |
| `kimi-k3-1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1000000 | 131072 | text, image | yes | yes | 5 | 25 | 2026-10-23 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-02-05 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 64000 | text, image | yes | yes | 3 | 15 | 2026-02-17 |
| `qwen3-5-35b-a3b` | Qwen 3.5 35B A3B | 256000 | 16384 | text, image, video | yes | yes | 0.15 | 1 | 2026-02-23 |
| `inkling-2-mini` | Inkling 2 Mini | 524288 | 131072 | text, image | yes | yes | 0.12 | 0.5 | 2026-11-20 |
| `qwen3-coder-480b-a35b-instruct-turbo` | Qwen 3 Coder 480B Turbo | 256000 | 65536 | text | yes | no | 0.35 | 1.5 | 2026-01-27 |
| `llama-3.3-70b` | Llama 3.3 70B | 128000 | 4096 | text | yes | no | 0.7 | 2.8 | 2024-12-06 |
| `openai-gpt-53-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2026-02-05 |
| `openai-gpt-56-luna-pro` | GPT-5.6 Luna Pro | 1000000 | 128000 | text, image | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai-gpt-62-astra-pro` | GPT-6.2 Astra Pro | 1050000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-17 |
| `nvidia-nemotron-3-5-lightning-30b-a3b` | NVIDIA Nemotron 3.5 Lightning 30B | 262144 | 32768 | text | yes | yes | 0.075 | 0.3 | 2026-11-28 |
| `aion-labs-aion-3-5-mini` | Aion 3.5 Mini | 262144 | 32768 | text | yes | yes | 0.875 | 1.75 | 2026-09-23 |
| `qwen3-5-397b-a17b` | Qwen 3.5 397B | 128000 | 32768 | text, image, video | yes | yes | 0.75 | 4.5 | 2026-02-15 |
| `google-gemma-4-31b-it` | Google Gemma 4 31B Instruct | 256000 | 16384 | text, image, video | yes | yes | 0.12 | 0.36 | 2026-04-02 |
| `openai-gpt-55-pro` | GPT-5.5 Pro | 1000000 | 128000 | text, image | yes | yes | 30 | 180 | 2026-04-23 |
| `grok-4-20` | Grok 4.20 | 2000000 | 128000 | text, image | yes | yes | 1.42 | 2.83 | 2026-03-12 |
| `google-gemma-3-27b-it` | Google Gemma 3 27B Instruct | 198000 | 16384 | text, image | yes | no | 0.12 | 0.2 | 2025-03-12 |
| `openai-gpt-4o-2024-11-20` | GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-11-20 |
| `minimax-m3-preview` | MiniMax M3 Preview | 524288 | 131072 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-12 |
| `openai-gpt-6-astra-pro` | GPT-6 Astra Pro | 1050000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-09-04 |
| `aion-labs-aion-3-5` | Aion 3.5 | 262144 | 32768 | text | yes | yes | 3.75 | 7.5 | 2026-09-23 |
| `deepseek-v4-1-flash` | DeepSeek V4.1 Flash | 1000000 | 262144 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `qwen-4-max` | Qwen 4 Max | 262144 | 65536 | text, image | yes | yes | 1.875 | 5.625 | 2026-11-16 |
| `openai-gpt-54-pro` | GPT-5.4 Pro | 1000000 | 128000 | text, image | yes | yes | 30 | 180 | 2026-03-05 |
| `hy4` | Hy4 | 1048576 | 64000 | text | yes | yes | 1.0425 | 3.12625 | 2026-11-04 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1000000 | 65536 | text, image, audio, video | yes | yes | 1.875 | 9.375 | 2026-11-12 |
| `zai-org-glm-4.6` | GLM 4.6 | 198000 | 16384 | text | yes | yes | 0.43 | 1.75 | 2025-09-30 |
| `minimax-m3-1-flash` | MiniMax M3.1 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.1875 | 0.75 | 2026-10-19 |
| `openai-gpt-62-sol-pro` | GPT-6.2 Sol Pro | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-11-17 |
| `deepseek-v4-1-flash-uncensored` | DeepSeek V4.1 Flash Uncensored | 1000000 | 131072 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-23 |
| `z-ai-glm-5-3` | GLM 5.3 | 1000000 | 131072 | text | yes | yes | 1.75 | 5.5 | 2026-08-14 |
| `grok-4-5` | Grok 4.5 | 500000 | 32000 | text, image | yes | yes | 2.27 | 6.8 | 2026-07-08 |
| `z-ai-glm-5-3-flash` | GLM 5.3 Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `claude-haiku-5-5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `qwen-3-8-2-4t-a95b` | Qwen 3.8 2.4T | 262144 | 65536 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `claude-sonnet-5-5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-09-28 |
| `gemini-3-8-flash` | Gemini 3.8 Flash | 1000000 | 65536 | text, image, audio, video | yes | yes | 0.9375 | 4.6875 | 2026-09-02 |
| `claude-opus-4-5` | Claude Opus 4.5 | 198000 | 32768 | text, image | yes | yes | 5 | 25 | 2025-11-24 |
| `nvidia-nemotron-3-ultra-550b-a55b` | NVIDIA Nemotron 3 Ultra | 256000 | 32768 | text | yes | yes | 0.5 | 2.2 | 2026-06-04 |
| `minimax-m4` | MiniMax M4 | 1000000 | 131072 | text, image, video | yes | yes | 1 | 3.875 | 2026-12-03 |
| `openai-gpt-56-sol` | GPT-5.6 Sol | 1000000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-07-09 |
| `nvidia-nemotron-3-5-super-vl-120b-a12b` | NVIDIA Nemotron 3.5 Super VL 120B | 262144 | 102400 | text, image, video | yes | yes | 0.2 | 0.5 | 2026-10-15 |
| `claude-fable-5-2` | Claude Fable 5.2 | 1000000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-09 |
| `qwen-4-35b-a3b` | Qwen 4 35B A3B | 500000 | 65536 | text, image, video | yes | yes | 0.04 | 0.3 | 2026-12-04 |
| `gemini-3-1-pro-preview` | Gemini 3.1 Pro Preview | 1000000 | 32768 | text, image, audio, video | yes | yes | 2.5 | 15 | 2026-02-19 |
| `openai-gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-09-22 |
| `deepseek-v4-flash-0731-fast` | DeepSeek V4 Flash 0731 Fast | 1000000 | 32768 | text | yes | yes | 0.35 | 0.7 | 2026-07-31 |
| `muse-wonder` | Muse Wonder | 1048576 | 131072 | text, image, audio, video | yes | yes | 5 | 25 | 2026-10-12 |
| `openai-gpt-62-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-17 |
| `deepseek-v4-1-flash-1017-ultrafast` | DeepSeek V4.1 Flash 1017 Ultrafast | 1000000 | 131072 | text, image | yes | yes | 1.5 | 6 | 2026-10-23 |
| `gemini-4-neon` | Gemini 4 Neon | 1000000 | 65536 | text, image, audio, video | yes | yes | 3.75 | 18.75 | 2026-11-18 |
| `grok-4-6` | Grok 4.6 | 500000 | 200000 | text, image | yes | yes | 2.27 | 6.8 | 2026-08-12 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `VENICE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.venice.ai/api/v1`; `VENICE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
