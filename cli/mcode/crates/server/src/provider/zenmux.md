# ZenMux

- **id** `zenmux`
- **kind** `openai` — `POST https://zenmux.ai/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://zenmux.ai/api/v1`
- **base override** `ZENMUX_BASE_URL`
- **models endpoint** `GET /models`
- **key** `ZENMUX_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 96 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `x-ai/grok-4.2-fast-non-reasoning` | Grok 4.2 Fast Non Reasoning | 2000000 | 30000 | text, image | yes | no | 2 | 6 | 2026-03-09 |
| `x-ai/grok-4.2-fast` | Grok 4.2 Fast | 2000000 | 30000 | text, image | yes | no | 2 | 6 | 2026-03-09 |
| `x-ai/grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-07-08 |
| `x-ai/grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `x-ai/grok-4.3` | Grok 4.3 | 1000000 | 1000000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `moonshotai/kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.95 | 4 | 2026-06-12 |
| `moonshotai/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/kimi-k2.7-code-highspeed` | Kimi K2.7 Code HighSpeed | 262144 | 262144 | text, image, video | yes | yes | 1.9 | 8 | 2026-06-12 |
| `moonshotai/kimi-k2.6` | Kimi K2.6 | 262140 | 262140 | text, image, video | yes | yes | 0.95 | 4 | 2026-04-20 |
| `z-ai/glm-5.1` | GLM 5.1 | 202752 | 128000 | text | yes | yes | 0.8781 | 3.5126 | 2026-04-07 |
| `z-ai/glm-4.7-flashx` | GLM 4.7 FlashX | 202752 | 128000 | text | yes | yes | 0.0728 | 0.4367 | 2026-01-19 |
| `z-ai/glm-5.3-flashx` | GLM 5.3 FlashX | 1000000 | 128000 | text, image, video, pdf | yes | yes | 0.375 | 1.25 | 2026-09-18 |
| `z-ai/glm-4.6v-flash-free` | GLM 4.6V Flash (Free) | 200000 | 128000 | text, image, video, pdf | yes | yes | 0 | 0 | 2025-12-08 |
| `z-ai/glm-5` | GLM 5 | 200000 | 128000 | text | yes | yes | 0.58 | 2.6 | 2026-02-12 |
| `z-ai/glm-4.5-air` | GLM 4.5 Air | 128000 | 96000 | text | yes | yes | 0.1165 | 0.2911 | 2025-07-28 |
| `z-ai/glm-5.3-flash` | GLM 5.3 Flash | 1000000 | 128000 | text, image, video, pdf | yes | yes | 0.075 | 0.25 | 2026-08-26 |
| `z-ai/glm-4.6` | GLM 4.6 | 200000 | 128000 | text | yes | yes | 0.2911 | 1.1645 | 2025-09-30 |
| `z-ai/glm-5.3` | GLM 5.3 | 1000000 | 128000 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `z-ai/glm-4.5` | GLM 4.5 | 128000 | 96000 | text | yes | yes | 0.2911 | 1.1645 | 2025-07-28 |
| `z-ai/glm-5-turbo` | GLM 5 Turbo | 202752 | 128000 | text | yes | yes | 0.73 | 3.19 | 2026-03-16 |
| `z-ai/glm-4.6v` | GLM 4.6V | 200000 | 128000 | text, image, video | yes | yes | 0.1456 | 0.4367 | 2025-12-08 |
| `z-ai/glm-5.2` | GLM 5.2 | 1000000 | 128000 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `z-ai/glm-4.6v-flash` | GLM 4.6V FlashX | 200000 | 128000 | text, image, video | yes | yes | 0.0218 | 0.2184 | 2025-12-08 |
| `z-ai/glm-4.7-flash-free` | GLM 4.7 Flash (Free) | 202752 | 128000 | text | yes | yes | 0 | 0 | 2026-01-19 |
| `z-ai/glm-4.7` | GLM 4.7 | 200000 | 128000 | text | yes | yes | 0.2911 | 1.1645 | 2025-12-22 |
| `z-ai/glm-5v-turbo` | GLM 5V Turbo | 202752 | 128000 | text, image, video, pdf | yes | yes | 0.726 | 3.1946 | 2026-04-01 |
| `xiaomi/mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `stepfun/step-3.7-flash` | Step 3.7 Flash | 256000 | 256000 | text, image, video | yes | yes | 0.2 | 1.15 | 2026-05-29 |
| `stepfun/step-3.5-flash` | Step 3.5 Flash | 256000 | 256000 | text | yes | yes | 0.1 | 0.3 | 2026-01-29 |
| `google/gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `google/gemini-2.5-flash` | Gemini 2.5 Flash | 1048000 | 65535 | text, image, audio, video, pdf | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `google/gemini-2.5-flash-lite` | Gemini 2.5 Flash Lite | 1048000 | 65535 | text, image, audio, video, pdf | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `google/gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048000 | 65535 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-3-flash-preview` | Gemini 3 Flash Preview | 1048000 | 65535 | text, image, audio, video, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `google/gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `openai/gpt-5.2` | GPT-5.2 | 400000 | 128000 | image, text, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-5.2-codex` | GPT-5.2-Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-5.4-nano` | GPT-5.4 Nano | 400000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `openai/gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `openai/gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `openai/gpt-5.1` | GPT-5.1 | 400000 | 128000 | image, text, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.1-codex` | GPT-5.1-Codex | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-03-05 |
| `openai/gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-5` | GPT-5 | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-08-07 |
| `openai/gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `openai/gpt-5-codex` | GPT-5 Codex | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-09-15 |
| `openai/gpt-5.4-mini` | GPT-5.4 Mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `openai/gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `openai/chat-latest` | Chat Latest (GPT-5.5 Instant) | 400000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-05-05 |
| `openai/gpt-5.1-codex-mini` | GPT-5.1-Codex-Mini | 400000 | 100000 | text, image | yes | yes | 0.25 | 2 | 2025-11-13 |
| `openai/gpt-5.2-pro` | GPT-5.2-Pro | 400000 | 128000 | text, image, pdf | yes | yes | 21 | 168 | 2025-12-11 |
| `openai/gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `openai/gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `openai/gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `minimax/minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1000000 | 524288 | text, image, video | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `minimax/minimax-m2.7` | MiniMax M2.7 | 204800 | 131070 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `minimax/minimax-m2.7-highspeed` | MiniMax M2.7 highspeed | 204800 | 131070 | text | yes | yes | 0.611 | 2.4439 | 2026-03-18 |
| `minimax/minimax-m2.5-lightning` | MiniMax M2.5 highspeed | 204800 | 131072 | text | yes | yes | 0.6 | 2.4 | 2026-02-13 |
| `minimax/minimax-m2.1` | MiniMax M2.1 | 204000 | 131072 | text | yes | yes | 0.3 | 1.2 | 2025-12-23 |
| `minimax/minimax-m2` | MiniMax M2 | 204000 | 128000 | text | yes | yes | 0.3 | 1.2 | 2025-10-27 |
| `minimax/minimax-m2.5` | MiniMax M2.5 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `minimax/minimax-m3` | MiniMax-M3 | 1000000 | 524288 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `bytedance/doubao-seed-2.0-lite` | Doubao-Seed-2.0-lite | 256000 | 131072 | text, image, audio, video | yes | yes | 0.09 | 0.51 | 2026-02-14 |
| `bytedance/doubao-seed-2.0-mini` | Doubao-Seed-2.0-mini | 256000 | 131072 | text, image, audio, video | yes | yes | 0.03 | 0.28 | 2026-02-14 |
| `bytedance/doubao-seed-1.8` | Doubao-Seed-1.8 | 256000 | 32000 | text, image, video | yes | yes | 0.11 | 0.28 | 2025-12-28 |
| `bytedance/doubao-seed-code` | Doubao-Seed-Code | 256000 | 32000 | text, image | yes | yes | 0.17 | 1.12 | 2025-11-11 |
| `bytedance/doubao-seed-2.0-pro` | Doubao-Seed-2.0-pro | 256000 | 32000 | text, image, video | yes | yes | 0.45 | 2.24 | 2026-02-14 |
| `bytedance/doubao-seed-2.0-code` | Doubao Seed 2.0 Code | 256000 | 32000 | text, image, video | yes | yes | 0.45 | 2.24 | 2026-02-14 |
| `volcengine/doubao-seed-2.0-lite` | Doubao-Seed-2.0-lite | 256000 | 64000 | text, image, audio, video | yes | yes | 0.09 | 0.51 | 2026-02-14 |
| `volcengine/doubao-seed-2.0-mini` | Doubao-Seed-2.0-mini | 256000 | 64000 | text, image, audio, video | yes | yes | 0.03 | 0.28 | 2026-02-14 |
| `volcengine/doubao-seed-1.8` | Doubao-Seed-1.8 | 256000 | 64000 | text, image, video | yes | yes | 0.11 | 0.28 | 2025-12-28 |
| `volcengine/doubao-seed-code` | Doubao-Seed-Code | 256000 | 64000 | text, image | yes | yes | 0.17 | 1.12 | 2025-11-11 |
| `volcengine/doubao-seed-2.0-pro` | Doubao-Seed-2.0-pro | 256000 | 64000 | text, image, video | yes | yes | 0.45 | 2.24 | 2026-02-14 |
| `volcengine/doubao-seed-2.0-code` | Doubao Seed 2.0 Code | 256000 | 32000 | text, image, video | yes | no | 0.9 | 4.48 | 2026-02-14 |
| `deepseek/deepseek-v4-flash` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.22 | 0.66 | 2026-04-24 |
| `deepseek/deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 0.66 | 1.98 | 2026-04-24 |
| `deepseek/deepseek-v3.2` | DeepSeek V3.2 | 128000 | 8000 | text | yes | yes | 0.293 | 0.4395 | 2025-12-01 |
| `deepseek/deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1000000 | 384000 | text, image | yes | yes | 0.075 | 0.3 | 2026-09-10 |
| `qwen/qwen3.7-plus` | Qwen3.7 Plus | 1000000 | 131072 | text, image, video | yes | yes | 0.4 | 1.6 | 2026-06-02 |
| `qwen/qwen3.5-plus` | Qwen3.5 Plus | 1000000 | 64000 | text, image, video | yes | yes | 0.4 | 2.4 | 2026-02-16 |
| `qwen/qwen3.7-max` | Qwen3.7 Max | 1000000 | 64000 | text | yes | yes | 1.25 | 3.75 | 2026-05-21 |
| `qwen/qwen3.6-plus` | Qwen3.6-Plus | 1000000 | 64000 | text, image, video, pdf | yes | yes | 0.5 | 3 | 2026-04-02 |
| `qwen/qwen3.5-flash` | Qwen3.5 Flash | 1020000 | 1020000 | text, image, video | yes | yes | 0.1 | 0.4 | 2026-02-23 |
| `anthropic/claude-opus-4.5` | Claude Opus 4.5 | 200000 | 32000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `anthropic/claude-opus-4.8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-opus-4.7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `anthropic/claude-sonnet-4.6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 64000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `anthropic/claude-sonnet-4.5` | Claude Sonnet 4.5 | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `anthropic/claude-opus-4.6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-fable-5.1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `anthropic/claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic/claude-haiku-4.5` | Claude Haiku 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `ZENMUX_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://zenmux.ai/api/v1`; `ZENMUX_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
