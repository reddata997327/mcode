# GMI Cloud

- **id** `gmi`
- **kind** `openai` — `POST https://api.gmi-serving.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.gmi-serving.com/v1`
- **base override** `GMI_BASE_URL`
- **models endpoint** `GET /models`
- **key** `GMI_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 17 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `moonshotai/kimi-k2.7-code-highspeed` | Kimi K2.7 Code Highspeed | 262144 | 262144 | text | yes | yes | 1.9 | 8 | 2026-06-12 |
| `moonshotai/Kimi-K2.6` | Kimi K2.6 | 65536 | 65536 | text | yes | yes | 0.855 | 3.6 | 2026-04-20 |
| `deepseek-ai/DeepSeek-V4-Flash` | DeepSeek V4 Flash | 1048575 | 384000 | text | yes | yes | 0.091 | 0.182 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V4-Pro` | DeepSeek V4 Pro | 1048576 | 384000 | text | yes | yes | 1.392 | 2.784 | 2026-04-24 |
| `zai-org/GLM-5-FP8` | GLM-5 | 202752 | 131072 | text | yes | yes | 0.6 | 1.92 | 2026-02-12 |
| `zai-org/GLM-5.1-FP8` | GLM-5.1 | 202752 | 131072 | text | yes | yes | 0.98 | 3.08 | 2026-04-07 |
| `zai-org/GLM-5.2-FP8` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 0.979 | 3.08 | 2026-06-13 |
| `openai/gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `MiniMaxAI/MiniMax-M2.7` | MiniMax-M2.7 | 196608 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `MiniMaxAI/MiniMax-M3` | MiniMax-M3 | 1048576 | 524288 | text, image, video | yes | yes | 0.6 | 2.4 | 2026-06-01 |
| `Qwen/Qwen3.8-Max` | Qwen3.8 Max | 262144 | 131072 | text, image, video, pdf | yes | yes | 2 | 6 | 2026-08-03 |
| `Qwen/Qwen3.8-Flash` | Qwen3.8 Flash | 1048575 | 131072 | text, image, video | yes | yes | 0.16 | 0.47 | 2026-08-26 |
| `Qwen/Qwen3.7-Max` | Qwen3.7 Max | 1000000 | 131072 | text | yes | yes | 2.5 | 7.5 | 2026-05-21 |
| `anthropic/claude-opus-4.8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-opus-4.7` | Claude Opus 4.7 | 409600 | 128000 | text, image | yes | yes | 4.5 | 22.5 | 2026-04-16 |
| `anthropic/claude-sonnet-4.6` | Claude Sonnet 4.6 | 409600 | 128000 | text, image | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-opus-4.6` | Claude Opus 4.6 | 409600 | 128000 | text, image | yes | yes | 5 | 25 | 2026-02-05 |

## Requirements

- A key from the provider's console, exported as `GMI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.gmi-serving.com/v1`; `GMI_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
