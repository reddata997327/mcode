# Poe

- **id** `poe`
- **kind** `openai` — `POST https://api.poe.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.poe.com/v1`
- **base override** `POE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `POE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 107 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `trytako/tako` | Tako | 2048 | 8192 | text | yes | no | - | - | 2024-08-15 |
| `google/gemini-3.1-pro` | Gemini-3.1-Pro | 1048576 | 65536 | text, image, video, audio | yes | yes | 2.0202 | 12.1212 | 2026-02-19 |
| `google/gemini-2.0-flash-lite` | Gemini-2.0-Flash-Lite | 990000 | 8192 | text, image, video, audio | yes | no | 0.052 | 0.21 | 2025-02-25 |
| `google/gemini-3.1-flash-lite` | Gemini-3.1-Flash-Lite | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.2525 | 1.5152 | 2026-05-07 |
| `google/gemini-2.5-flash` | Gemini-2.5-Flash | 1065535 | 65535 | text, image, video, audio | yes | yes | 0.21 | 1.8 | 2025-06-17 |
| `google/gemini-3.7-flash` | Gemini-3.7-Flash | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.7576 | 3.7879 | 2026-08-13 |
| `google/gemini-3.8-flash` | Gemini-3.8-Flash | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.7576 | 3.7879 | 2026-09-02 |
| `google/gemini-2.5-flash-lite` | Gemini-2.5-Flash-Lite | 1024000 | 64000 | text, image, video, audio | yes | yes | 0.07 | 0.28 | 2025-07-22 |
| `google/nano-banana` | Nano-Banana | 65536 | 8192 | text, image | yes | no | 0.21 | 1.8 | 2025-10-02 |
| `google/gemini-2.0-flash` | Gemini-2.0-Flash | 990000 | 8192 | text, image, video, audio | yes | no | 0.1 | 0.42 | 2025-02-05 |
| `google/gemini-deep-research` | gemini-deep-research | 1048576 | 8192 | text, image, video | yes | yes | 1.6 | 9.6 | 2025-12-11 |
| `google/gemini-3.5-flash-lite` | Gemini-3.5-Flash-Lite | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.303 | 2.5253 | 2026-07-21 |
| `google/gemini-3-flash` | Gemini-3-Flash | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.404 | 2.4242 | 2025-12-17 |
| `google/gemini-3.6-flash` | Gemini-3.6-Flash | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.7576 | 3.7879 | 2026-07-21 |
| `google/gemini-3.5-flash` | Gemini-3.5-Flash | 1048576 | 65536 | text, image, video | yes | yes | 1.5152 | 9.0909 | 2026-05-19 |
| `google/gemma-4-31b` | Gemma-4-31B | 262144 | 8192 | text, image | yes | no | 0 | 0 | 2026-04-02 |
| `google/gemini-2.5-pro` | Gemini-2.5-Pro | 1065535 | 65535 | text, image, video, audio | yes | yes | 0.87 | 7 | 2025-06-17 |
| `xai/grok-4` | Grok-4 | 256000 | 128000 | text, image | yes | yes | 3 | 15 | 2025-07-10 |
| `xai/grok-3-mini` | Grok 3 Mini | 131072 | 8192 | text | yes | yes | 0.3 | 0.5 | 2025-04-11 |
| `xai/grok-4.1-fast-non-reasoning` | Grok-4.1-Fast-Non-Reasoning | 2000000 | 30000 | text, image | yes | no | - | - | 2025-11-19 |
| `xai/grok-4.20-multi-agent` | Grok-4.20-Multi-Agent | 128000 | 8192 | text, image | yes | yes | 1.2626 | 2.5253 | 2026-03-13 |
| `xai/grok-4-fast-non-reasoning` | Grok-4-Fast-Non-Reasoning | 2000000 | 128000 | text, image | yes | no | 0.2 | 0.5 | 2025-09-19 |
| `xai/grok-4.1-fast-reasoning` | Grok-4.1-Fast-Reasoning | 2000000 | 30000 | text, image | yes | yes | - | - | 2025-11-19 |
| `xai/grok-code-fast-1` | Grok Code Fast 1 | 256000 | 128000 | text | yes | yes | 0.2 | 1.5 | 2025-08-28 |
| `xai/grok-4-fast-reasoning` | Grok-4-Fast-Reasoning | 2000000 | 128000 | text, image | yes | yes | 0.2 | 0.5 | 2025-09-19 |
| `xai/grok-3` | Grok 3 | 131072 | 8192 | text | yes | no | 3 | 15 | 2025-04-11 |
| `cerebras/gpt-oss-120b-cs` | GPT-OSS-120B-CS | 128000 | 8192 | text | yes | yes | 0.3535 | 0.7576 | 2025-08-05 |
| `cerebras/qwen3-235b-2507-cs` | qwen3-235b-2507-cs | 131072 | 8192 | text | yes | yes | - | - | 2025-07-21 |
| `cerebras/llama-3.1-8b-cs` | Llama-3.1-8B-CS | 128000 | 8192 | text | yes | no | 0.1 | 0.1 | 2024-07-23 |
| `cerebras/qwen3-32b-cs` | qwen3-32b-cs | 131072 | 8192 | text | yes | yes | - | - | 2025-04-28 |
| `cerebras/llama-3.3-70b-cs` | llama-3.3-70b-cs | 131072 | 8192 | text | no | no | - | - | 2024-12-06 |
| `openai/gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.5909 | 12.7273 | 2025-12-11 |
| `openai/gpt-5.2-codex` | GPT-5.2-Codex | 400000 | 128000 | text, image | yes | yes | 1.6 | 13 | 2025-12-11 |
| `openai/gpt-4.1-nano` | GPT-4.1-nano | 1047576 | 32768 | text, image | yes | no | 0.09 | 0.36 | 2025-04-14 |
| `openai/gpt-3.5-turbo-instruct` | GPT-3.5-Turbo-Instruct | 3500 | 1024 | text, image | yes | no | 1.4 | 1.8 | 2023-09-20 |
| `openai/gpt-3.5-turbo` | GPT-3.5-Turbo | 16384 | 2048 | text, image | yes | no | 0.45 | 1.4 | 2023-03-01 |
| `openai/gpt-5.4-nano` | GPT-5.4-Nano | 400000 | 128000 | text, image | yes | yes | 0.1818 | 1.1364 | 2026-03-17 |
| `openai/gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image | yes | no | 1.8182 | 7.2727 | 2025-04-14 |
| `openai/gpt-5.3-codex` | GPT-5.3-Codex | 400000 | 128000 | text, image | yes | yes | 1.5909 | 12.7273 | 2026-02-05 |
| `openai/gpt-4o-mini-search` | GPT-4o-mini-Search | 128000 | 8192 | text | yes | no | 0.14 | 0.54 | 2025-03-11 |
| `openai/o3-mini` | o3-mini | 200000 | 100000 | text, image | yes | yes | 0.99 | 4 | 2024-12-20 |
| `openai/gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.1364 | 9.0909 | 2025-11-13 |
| `openai/gpt-5-pro` | GPT-5-Pro | 400000 | 128000 | text, image | yes | yes | 13.6364 | 109.091 | 2025-10-06 |
| `openai/gpt-5.1-codex-max` | GPT-5.1-Codex-Max | 400000 | 128000 | text, image | yes | yes | 1.1 | 9 | 2025-11-13 |
| `openai/o3-mini-high` | o3-mini-high | 200000 | 100000 | text, image | yes | yes | 0.99 | 4 | 2024-12-20 |
| `openai/gpt-5.1-codex` | GPT-5.1-Codex | 400000 | 128000 | text, image | yes | yes | 1.1 | 9 | 2025-11-13 |
| `openai/o3-pro` | o3-pro | 200000 | 100000 | text, image | yes | yes | 18.1818 | 72.7273 | 2025-06-10 |
| `openai/gpt-4o-mini` | GPT-4o-mini | 124096 | 4096 | text, image | yes | no | 0.1364 | 0.5455 | 2024-07-18 |
| `openai/gpt-5.4-pro` | GPT-5.4-Pro | 1050000 | 128000 | text, image | yes | yes | 27.2727 | 163.636 | 2026-03-05 |
| `openai/gpt-4-turbo` | GPT-4-Turbo | 128000 | 4096 | text, image | yes | no | 9 | 27 | 2023-11-06 |
| `openai/gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.1364 | 9.0909 | 2025-08-07 |
| `openai/gpt-5.5` | GPT-5.5 | 400000 | 128000 | text, image | yes | yes | 4.5455 | 27.2727 | 2026-04-23 |
| `openai/gpt-5-codex` | GPT-5-Codex | 400000 | 128000 | text, image | yes | yes | 1.1 | 9 | 2025-09-15 |
| `openai/o3-deep-research` | o3-deep-research | 200000 | 100000 | text | yes | yes | 9 | 36 | 2025-06-26 |
| `openai/gpt-5.4-mini` | GPT-5.4-Mini | 400000 | 128000 | text, image | yes | yes | 0.6818 | 4.0909 | 2026-03-17 |
| `openai/o1` | o1 | 200000 | 100000 | text, image | yes | yes | 14 | 54 | 2024-12-05 |
| `openai/gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.2727 | 13.6364 | 2026-03-05 |
| `openai/gpt-4.1-mini` | GPT-4.1-mini | 1047576 | 32768 | text, image | yes | no | 0.3636 | 1.4545 | 2025-04-14 |
| `openai/chatgpt-4o-latest` | ChatGPT-4o-Latest | 128000 | 8192 | text, image | yes | no | 4.5 | 14 | 2024-08-14 |
| `openai/gpt-5.1-codex-mini` | GPT-5.1-Codex-Mini | 400000 | 128000 | text | yes | yes | 0.22 | 1.8 | 2025-11-13 |
| `openai/gpt-5-mini` | GPT-5-mini | 400000 | 128000 | text, image | yes | yes | 0.2273 | 1.8182 | 2025-08-07 |
| `openai/o3` | o3 | 200000 | 100000 | text, image | yes | yes | 1.8182 | 7.2727 | 2025-04-16 |
| `openai/o4-mini` | o4-mini | 200000 | 100000 | text, image | yes | yes | 0.99 | 4 | 2025-04-16 |
| `openai/gpt-4o-search` | GPT-4o-Search | 128000 | 8192 | text | yes | no | 2.2727 | 9.0909 | 2025-03-11 |
| `openai/gpt-5.2-instant` | GPT-5.2-Instant | 128000 | 16384 | text, image | yes | no | 1.6 | 13 | 2025-12-11 |
| `openai/o4-mini-deep-research` | o4-mini-deep-research | 200000 | 100000 | text | yes | yes | 1.8 | 7.2 | 2025-06-26 |
| `openai/gpt-3.5-turbo-raw` | GPT-3.5-Turbo-Raw | 4524 | 2048 | text, image | yes | no | 0.45 | 1.4 | 2023-03-01 |
| `openai/gpt-5.2-pro` | GPT-5.2-Pro | 400000 | 128000 | text, image | yes | yes | 19.0909 | 152.727 | 2025-12-11 |
| `openai/gpt-5.3-instant` | GPT-5.3-Instant | 128000 | 16384 | text, image | yes | no | 1.6 | 13 | 2026-03-03 |
| `openai/gpt-5-nano` | GPT-5-nano | 400000 | 128000 | text, image | yes | yes | 0.0455 | 0.3636 | 2025-08-07 |
| `openai/gpt-4o` | GPT-4o | 128000 | 8192 | text, image | yes | no | - | - | 2024-05-13 |
| `openai/gpt-5-chat` | GPT-5-Chat | 128000 | 16384 | text, image | yes | no | 1.1 | 9 | 2025-08-07 |
| `openai/gpt-5.3-codex-spark` | GPT-5.3-Codex-Spark | 128000 | 16384 | text | yes | yes | 0 | 0 | 2026-02-05 |
| `openai/gpt-5.5-pro` | GPT-5.5-Pro | 400000 | 128000 | text, image | yes | yes | 27.2727 | 163.636 | 2026-04-23 |
| `openai/gpt-4o-aug` | GPT-4o-Aug | 128000 | 8192 | text, image | yes | no | 2.2727 | 9.0909 | 2024-08-06 |
| `openai/o1-pro` | o1-pro | 200000 | 100000 | text, image | yes | yes | 140 | 540 | 2025-03-19 |
| `openai/gpt-5.1-instant` | GPT-5.1-Instant | 128000 | 16384 | text, image | yes | yes | 1.1 | 9 | 2025-11-13 |
| `poetools/claude-code` | claude-code | 200000 | 8192 | text | yes | yes | - | - | 2025-11-27 |
| `empiriolabs/deepseek-v4-pro-el` | DeepSeek-V4-Pro-EL | 1000000 | 384000 | text | yes | yes | 1.67 | 3.33 | 2026-04-24 |
| `empiriolabs/deepseek-v4-flash-el` | DeepSeek-V4-Flash-EL | 1000000 | 384000 | text | yes | yes | 0.14 | 0.28 | 2026-04-24 |
| `fireworks-ai/kimi-k2.5-fw` | Kimi-K2.5-FW | 262144 | 16384 | text, image | yes | no | 0 | 0 | 2026-01-27 |
| `anthropic/claude-opus-4.5` | Claude-Opus-4.5 | 196608 | 64000 | text, image, pdf | yes | yes | 4.2929 | 21.4646 | 2025-11-24 |
| `anthropic/claude-opus-4.8` | Claude-Opus-4.8 | 1048576 | 128000 | text, image, pdf | yes | yes | 4.2929 | 21.4646 | 2026-05-28 |
| `anthropic/claude-opus-4.1` | Claude-Opus-4.1 | 196608 | 32000 | text, image, pdf | yes | yes | 13 | 64 | 2025-08-05 |
| `anthropic/claude-haiku-3.5` | Claude-Haiku-3.5 | 189096 | 8192 | text, image, pdf | yes | no | 0.68 | 3.4 | 2024-10-22 |
| `anthropic/claude-opus-4.7` | Claude-Opus-4.7 | 1048576 | 128000 | text, image, pdf | yes | yes | 4.2929 | 21.4646 | 2026-04-16 |
| `anthropic/claude-haiku-3` | Claude-Haiku-3 | 189096 | 8192 | text, image, pdf | yes | no | 0.21 | 1.1 | 2024-03-13 |
| `anthropic/claude-sonnet-4.6` | Claude-Sonnet-4.6 | 983040 | 128000 | text, image, pdf | yes | yes | 2.5758 | 12.8788 | 2026-02-17 |
| `anthropic/claude-sonnet-3.5-june` | Claude-Sonnet-3.5-June | 189096 | 8192 | text, image, pdf | yes | no | 2.6 | 13 | 2024-11-18 |
| `anthropic/claude-sonnet-3.5` | Claude-Sonnet-3.5 | 189096 | 8192 | text, image, pdf | yes | no | 2.6 | 13 | 2024-10-22 |
| `anthropic/claude-sonnet-4` | Claude-Sonnet-4 | 983040 | 64000 | text, image, pdf | yes | yes | 2.6 | 13 | 2025-05-22 |
| `anthropic/claude-sonnet-4.5` | Claude-Sonnet-4.5 | 983040 | 32768 | text, image, pdf | yes | yes | 2.5758 | 12.8788 | 2025-09-29 |
| `anthropic/claude-opus-4.6` | Claude-Opus-4.6 | 983040 | 128000 | text, image, pdf | yes | yes | 4.2929 | 21.4646 | 2026-02-05 |
| `anthropic/claude-opus-4` | Claude-Opus-4 | 192512 | 28672 | text, image, pdf | yes | yes | 13 | 64 | 2025-05-22 |
| `anthropic/claude-sonnet-3.7` | Claude-Sonnet-3.7 | 196608 | 128000 | text, image, pdf | yes | yes | 2.6 | 13 | 2025-02-19 |
| `anthropic/claude-haiku-4.5` | Claude-Haiku-4.5 | 192000 | 64000 | text, image, pdf | yes | yes | 0.8586 | 4.2929 | 2025-10-15 |
| `novita/glm-5` | GLM-5 | 205000 | 131072 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `novita/glm-4.6` | GLM-4.6 | 131072 | 8192 | text | yes | yes | 0.6061 | 2.2222 | 2025-09-30 |
| `novita/glm-4.7-flash` | glm-4.7-flash | 202752 | 65500 | text | yes | yes | 0.0707 | 0.404 | 2026-01-19 |
| `novita/deepseek-v3.2` | DeepSeek-V3.2 | 128000 | 8192 | text | yes | yes | 0.2626 | 0.3838 | 2025-12-01 |
| `novita/minimax-m2.1` | minimax-m2.1 | 205000 | 131072 | text | yes | yes | 0.303 | 1.2121 | 2025-12-23 |
| `novita/kimi-k2-thinking` | kimi-k2-thinking | 256000 | 8192 | text | yes | yes | - | - | 2025-11-06 |
| `novita/kimi-k2.5` | Kimi-K2.5 | 128000 | 128000 | text, image, video | yes | yes | 0.6 | 3 | 2026-01-27 |
| `novita/glm-4.6v` | glm-4.6v | 131000 | 32768 | text, image | yes | yes | - | - | 2025-12-08 |
| `novita/glm-4.7-n` | glm-4.7-n | 205000 | 131072 | text | yes | yes | - | - | 2025-12-22 |
| `novita/kimi-k2.6` | Kimi-K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.9596 | 4.0404 | 2026-04-20 |
| `novita/glm-4.7` | glm-4.7 | 205000 | 131072 | text | yes | yes | - | - | 2025-12-22 |

## Requirements

- A key from the provider's console, exported as `POE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.poe.com/v1`; `POE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
