# Abacus.AI RouteLLM

- **id** `abacus`
- **kind** `openai` — `POST https://routellm.abacus.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://routellm.abacus.ai/v1`
- **base override** `ABACUS_BASE_URL`
- **models endpoint** `GET /models`
- **key** `ABACUS_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 48 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-05-28 |
| `gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, audio | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image | yes | no | 2 | 8 | 2025-04-14 |
| `gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2026-02-05 |
| `gemini-2.5-flash` | Gemini 2.5 Flash | 1048576 | 65536 | text, image, audio | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, audio, video | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1000000 | 128000 | text, image | yes | yes | 4 | 20 | 2026-07-09 |
| `gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `gpt-4o-mini` | GPT-4o mini | 128000 | 16384 | text, image | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-04-16 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1000000 | 128000 | text, image | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `gpt-5.5` | GPT-5.5 | 1000000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-04-23 |
| `gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, audio | yes | yes | 2 | 12 | 2026-02-19 |
| `gemini-3-flash-preview` | Gemini 3 Flash Preview | 1048576 | 65536 | text, image, audio | yes | yes | 0.5 | 3 | 2025-12-17 |
| `gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `gpt-5.4` | GPT-5.4 | 400000 | 128000 | text, image | yes | yes | 2.5 | 15 | 2026-03-05 |
| `gpt-4.1-mini` | GPT-4.1 mini | 1047576 | 32768 | text, image | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-07-24 |
| `gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 64000 | text, image | yes | yes | 2 | 10 | 2026-06-30 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, audio | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-02-05 |
| `claude-haiku-4-5-20251001` | Claude Haiku 4.5 | 200000 | 64000 | text, image | yes | yes | 1 | 5 | 2025-10-15 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image | yes | yes | 3 | 15 | 2026-02-17 |
| `muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, audio, video | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `qwen3.8-max` | Qwen3.8 Max | 1000000 | 131072 | text, image, video | yes | yes | 2 | 6 | 2026-08-03 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, audio | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `grok-4.5` | Grok 4.5 | 500000 | 32768 | text, image | yes | yes | 2 | 6 | 2026-07-08 |
| `gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `gpt-4o` | GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-05-13 |
| `grok-4.6` | Grok 4.6 | 500000 | 32768 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, audio | yes | yes | 1.5 | 9 | 2026-05-19 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1000000 | 128000 | text, image | yes | yes | 2 | 12 | 2026-07-09 |
| `claude-opus-4-5-20251101` | Claude Opus 4.5 | 200000 | 64000 | text, image | yes | yes | 5 | 25 | 2025-11-24 |
| `route-llm` | RouteLLM | 128000 | 64000 | text, image | yes | no | 2 | 10 | 2024-01-01 |
| `gemini-2.5-pro` | Gemini 2.5 Pro | 1048576 | 65536 | text, image, audio | yes | yes | 1.25 | 10 | 2025-06-17 |
| `grok-4.3` | Grok 4.3 | 1000000 | 32768 | text, image | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-06-09 |
| `moonshotai/Kimi-K2.7-Code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.95 | 4 | 2026-06-12 |
| `moonshotai/Kimi-K3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/Kimi-K2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.95 | 4 | 2026-04-20 |
| `google/gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 131072 | text, image | yes | yes | 0.14 | 0.4 | 2026-04-02 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 128000 | 16384 | text | yes | yes | 0.037 | 0.17 | 2025-08-05 |
| `MiniMaxAI/MiniMax-M3` | MiniMax-M3 | 1000000 | 131072 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `thinkingmachines/Inkling` | Inkling | 262144 | 131072 | text, image | yes | yes | 3.74 | 9.36 | 2026-07-15 |

## Requirements

- A key from the provider's console, exported as `ABACUS_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://routellm.abacus.ai/v1`; `ABACUS_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
