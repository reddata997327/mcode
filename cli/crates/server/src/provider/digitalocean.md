# DigitalOcean Gradient

- **id** `digitalocean`
- **kind** `openai` — `POST https://inference.do-ai.run/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://inference.do-ai.run/v1`
- **base override** `DIGITALOCEAN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `MODEL_ACCESS_KEY`, `DIGITALOCEAN_ACCESS_TOKEN` (environment), or `<state dir>/auth.json`
- **catalog** 75 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek-3.2` | Deepseek 3.2 | 163840 | 163840 | text | yes | yes | 0.5 | 1.6 | 2025-12-01 |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 1048576 | text | yes | yes | 0.14 | 0.28 | 2026-07-31 |
| `anthropic-claude-5.5-haiku` | Anthropic Claude 5.5 Haiku | 1000000 | 128000 | text, image | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `nemotron-nano-12b-v2-vl` | Nemotron-nano 12b v2-vl | 128000 | 16384 | text, image, video | yes | yes | 0.2 | 0.6 | 2025-10-28 |
| `qwen3.5-397b-a17b` | Qwen 3.5 397B A17B | 131072 | 131072 | text, image, video | yes | yes | 0.55 | 3.5 | 2026-02-15 |
| `openai-gpt-5.2-pro` | OpenAI GPT-5.2 Pro | 400000 | 128000 | text, image | yes | yes | 21 | 168 | 2025-12-11 |
| `openai-gpt-5.4` | OpenAI GPT-5.4 | 400000 | 128000 | text, image | yes | yes | 2.5 | 15 | 2026-03-05 |
| `minimax-m3.1-flash` | MiniMax M3.1-Flash (Public Preview) | 1048576 | 1048576 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `openai-o3` | OpenAI o3 | 200000 | 100000 | text, image | yes | yes | 2 | 8 | 2025-04-16 |
| `multi-qa-mpnet-base-dot-v1` | Multi-QA-mpnet-base-dot-v1 | 512 | 768 | text | no | no | 0.009 | 0 | 2021-08-23 |
| `openai-gpt-oss-20b` | OpenAI GPT-oss-20b | 128000 | 4096 | text | yes | yes | 0.05 | 0.45 | 2025-08-05 |
| `openai-gpt-5-mini` | OpenAI GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `openai-gpt-6-astra` | OpenAI GPT-6 Astra | 1050000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-09-04 |
| `anthropic-claude-fable-5` | Anthropic Claude Fable 5 | 1000000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-06-09 |
| `reflection-beam` | Beam | 1048576 | 1048576 | text | yes | yes | 0.4 | 1.2 | 2026-10-21 |
| `openai-o3-mini` | OpenAI o3 mini | 200000 | 100000 | text, image | yes | yes | 1.1 | 4.4 | 2024-12-20 |
| `deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 1048576 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `nemotron-3-nano-omni` | Nemotron 3 Nano Omni | 65536 | 65536 | text, image, video | yes | yes | 0.5 | 0.9 | 2026-04-28 |
| `openai-gpt-5.6-sol` | OpenAI GPT-5.6 Sol | 1050000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-07-09 |
| `anthropic-claude-4.6-sonnet` | Anthropic Claude Sonnet 4.6 | 200000 | 8192 | text, image | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic-claude-fable-5.2` | Anthropic Claude Fable 5.2 | 1000000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-09 |
| `anthropic-claude-opus-4.7` | Anthropic Claude Opus 4.7 | 200000 | 8192 | text, image | yes | yes | 5 | 25 | 2026-04-16 |
| `openai-gpt-6.2-astra` | OpenAI GPT-6.2 Astra | 1050000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-17 |
| `glm-5.3-flash` | GLM5.3 Flash | 1048576 | 1048576 | text | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `openai-gpt-5.6-terra` | OpenAI GPT-5.6 Terra | 1050000 | 128000 | text, image | yes | yes | 2 | 12 | 2026-07-09 |
| `deepseek-v4-pro` | Deepseek V4 Pro | 1048576 | 384000 | text | yes | yes | 1.74 | 3.48 | 2026-04-24 |
| `anthropic-claude-opus-5` | Anthropic Claude Opus 5 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-07-24 |
| `openai-gpt-6-luna` | OpenAI GPT-6 Luna | 1050000 | 128000 | text, image | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai-gpt-5.4-pro` | OpenAI GPT-5.4 Pro | 1050000 | 128000 | text, image | yes | yes | 30 | 180 | 2026-03-05 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `anthropic-claude-4.5-sonnet` | Anthropic Claude 4.5 Sonnet | 200000 | 64000 | text, image | yes | yes | 3 | 15 | 2025-09-29 |
| `nemotron-3.5-super-vl` | NVIDIA Nemotron 3.5 Super VL | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 0.65 | 2026-10-15 |
| `anthropic-claude-sonnet-5.5` | Anthropic Claude Sonnet 5.5 | 1000000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-09-28 |
| `openai-gpt-4o` | OpenAI GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-05-13 |
| `openai-gpt-6.2-sol` | OpenAI GPT-6.2 Sol | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-11-17 |
| `openai-gpt-5.3-codex` | OpenAI GPT-5.3 Codex | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2026-02-05 |
| `anthropic-claude-opus-4.6` | Anthropic Claude Opus 4.6 | 200000 | 8192 | text, image | yes | yes | 5 | 25 | 2026-02-05 |
| `openai-gpt-5.6-luna` | OpenAI GPT-5.6 Luna | 1050000 | 128000 | text, image | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai-gpt-6-1-sol` | OpenAI GPT-6.1 Sol | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-09-29 |
| `glm-5.3` | GLM5.3 | 1048576 | 1048576 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `openai-gpt-5.5` | OpenAI GPT-5.5 | 1000000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-04-23 |
| `llama-4-maverick` | Llama 4 Maverick | 128000 | 16384 | text, image | yes | no | 0.25 | 0.87 | 2025-04-05 |
| `mimo-v2.5-pro` | MiMo V2.5 Pro | 262144 | 262144 | text | yes | yes | 0.8 | 3 | 2026-04-22 |
| `openai-gpt-5.2` | OpenAI GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai-gpt-oss-120b` | OpenAI GPT-oss-120b | 128000 | 4096 | text | yes | yes | 0.1 | 0.7 | 2025-08-05 |
| `anthropic-claude-opus-5.5` | Anthropic Claude Opus 5.5 | 1000000 | 128000 | text, image | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic-claude-opus-4.5` | Anthropic Claude Opus 4.5 | 200000 | 8192 | text, image | yes | yes | 5 | 25 | 2025-11-24 |
| `all-mini-lm-l6-v2` | All-MiniLM-L6-v2 | 256 | 384 | text | no | no | 0.009 | 0 | 2021-08-30 |
| `anthropic-claude-5-sonnet` | Anthropic Claude Sonnet 5 | 1000000 | 128000 | text | yes | yes | 2 | 10 | 2026-06-30 |
| `openai-gpt-4.1` | OpenAI GPT-4.1 | 1047576 | 32768 | text, image | yes | no | 2 | 8 | 2025-04-14 |
| `nemotron-3-ultra-550b` | Nemotron 3 Ultra | 131072 | 131072 | text | yes | no | 0.9 | 1.7 | 2026-06-04 |
| `openai-gpt-5` | OpenAI GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `e5-large-v2` | E5 Large v2 | 512 | 1024 | text | no | no | 0.02 | 0 | 2023-05 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `bge-m3` | BGE M3 | 8192 | 1024 | text | no | no | 0.02 | 0 | 2024-01-30 |
| `glm-5.2` | GLM-5.2 | 262144 | 262144 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `anthropic-claude-opus-4.8` | Anthropic Claude Opus 4.8 | 1000000 | 128000 | text, image | yes | yes | 5 | 25 | 2026-05-28 |
| `qwen3.8-max` | Qwen3.8-Max | 1000000 | 1000000 | text, image, video | yes | yes | 2 | 6 | 2026-08-03 |
| `openai-gpt-5.4-nano` | OpenAI GPT-5.4 Nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `openai-gpt-5-nano` | OpenAI GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `openai-gpt-5.4-mini` | OpenAI GPT-5.4 Mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `arcee-trinity-large-thinking` | Arcee Trinity Large Thinking (Public Preview) | 128000 | 32000 | text | yes | yes | 0.25 | 0.9 | 2026-04-01 |
| `deepseek-4-flash` | Deepseek V4 Flash | 1048576 | 384000 | text | yes | no | 0.14 | 0.28 | 2026-04-24 |
| `minimax-m2.5` | MiniMax M2.5 (Public Preview) | 65536 | 65536 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `openai-o1` | OpenAI o1 | 200000 | 100000 | text, image | yes | yes | 15 | 60 | 2024-12-05 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image | yes | yes | 0.95 | 4 | 2026-04-20 |
| `deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `openai-gpt-6-sol` | OpenAI GPT-6 Sol | 1050000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-09-22 |
| `anthropic-claude-haiku-4.5` | Anthropic Claude Haiku 4.5 | 200000 | 8192 | text, image | yes | yes | 1 | 5 | 2025-10-15 |
| `mistral-3-14B` | Ministral 3 14B | 262144 | 128000 | text | yes | no | 0.2 | 0.2 | 2025-12-02 |
| `gemma-4-31B-it` | Gemma 4 | 256000 | 8192 | text, image, video | yes | no | 0.18 | 0.5 | 2026-04-02 |
| `openai-gpt-6.1-terra` | OpenAI GPT-6.1 Terra | 1050000 | 128000 | text, image | yes | yes | 1 | 5 | 2026-10-26 |
| `anthropic-claude-fable-5.1` | Anthropic Claude Fable 5.1 | 1000000 | 128000 | text, image | yes | yes | 10 | 50 | 2026-09-01 |
| `openai-gpt-4o-mini` | OpenAI GPT-4o mini | 128000 | 16384 | text, image | yes | yes | 0.15 | 0.6 | 2024-07-18 |

## Requirements

- A key from the provider's console, exported as `MODEL_ACCESS_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://inference.do-ai.run/v1`; `DIGITALOCEAN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
