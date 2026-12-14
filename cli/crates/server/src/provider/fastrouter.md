# FastRouter

- **id** `fastrouter`
- **kind** `openai` — `POST https://go.fastrouter.ai/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://go.fastrouter.ai/api/v1`
- **base override** `FASTROUTER_BASE_URL`
- **models endpoint** `GET /models`
- **key** `FASTROUTER_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 44 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `x-ai/grok-build-0.1` | Grok Build 0.1 | 256000 | 256000 | text, image, pdf | yes | yes | 1 | 2 | 2026-04-16 |
| `x-ai/grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `x-ai/grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `x-ai/grok-4.3` | Grok 4.3 | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `moonshotai/kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.75 | 3.5 | 2026-04-20 |
| `z-ai/glm-5.1` | GLM-5.1 | 202752 | 131072 | text | yes | yes | 1.05 | 3.5 | 2026-04-07 |
| `z-ai/glm-5` | GLM-5 | 202752 | 131072 | text | yes | yes | 0.6 | 2.08 | 2026-02-12 |
| `z-ai/glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0.075 | 0.25 | 2026-08-26 |
| `google/gemini-2.5-flash` | Gemini 2.5 Flash | 1048576 | 65536 | text, image, audio, pdf | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `google/gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.3 | 2026-04-02 |
| `google/gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `google/gemini-2.5-pro` | Gemini 2.5 Pro | 1048576 | 65536 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-06-17 |
| `openai/gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 131072 | text | yes | yes | 0.07 | 0.25 | 2025-08-05 |
| `openai/gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image | yes | no | 2 | 8 | 2025-04-14 |
| `openai/gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `openai/gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `openai/gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `openai/gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.09 | 0.36 | 2025-08-05 |
| `openai/gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `openai/gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `openai/gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `openai/gpt-6-luna` | GPT-6 Luna | 400000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `openai/gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `openai/gpt-6-sol` | GPT-6 Sol | 400000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `sarvam/sarvam-105b` | Sarvam 105B | 131072 | 131072 | text | yes | yes | 0.04 | 0.16 | 2026-02-18 |
| `minimax/minimax-m2.7` | MiniMax-M2.7 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `minimax/minimax-m2.7-highspeed` | MiniMax-M2.7-highspeed | 204800 | 131072 | text | yes | yes | 0.6 | 2.4 | 2026-03-18 |
| `deepseek/deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 1.74 | 3.48 | 2026-04-24 |
| `anthropic/claude-sonnet-5.5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `anthropic/claude-opus-4.8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-opus-4.1` | Claude Opus 4.1 | 200000 | 32000 | text, image, pdf | yes | yes | 15 | 75 | 2025-08-05 |
| `anthropic/claude-opus-4.7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `anthropic/claude-sonnet-4.6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `anthropic/claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `anthropic/claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `FASTROUTER_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://go.fastrouter.ai/api/v1`; `FASTROUTER_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
