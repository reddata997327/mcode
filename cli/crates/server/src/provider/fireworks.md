# Fireworks AI

- **id** `fireworks`
- **kind** `openai` — `POST https://api.fireworks.ai/inference/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.fireworks.ai/inference/v1`
- **base override** `FIREWORKS_BASE_URL`
- **models endpoint** `GET /models`
- **key** `FIREWORKS_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 45 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `accounts/fireworks/routers/glm-5p3-flex` | GLM 5.3 Flex | 1048573 | 262144 | text | yes | yes | 0.7 | 2.2 | 2026-08-14 |
| `accounts/fireworks/routers/deepseek-v4p1-flash-spot` | DeepSeek V4.1 Flash Spot | 1000000 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-09-10 |
| `accounts/fireworks/routers/glm-5p3-flash-us` | GLM 5.3 Flash (US) | 1048573 | 131072 | text, image | yes | yes | 0.225 | 0.75 | 2026-08-26 |
| `accounts/fireworks/routers/kimi-k3-fast` | Kimi K3 Fast | 1048576 | 1048576 | text, image | yes | yes | 4.5 | 22.5 | 2026-07-16 |
| `accounts/fireworks/routers/deepseek-v4p1-flash-1017-spot` | DeepSeek V4.1 Flash 1017 Spot | 1000000 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-17 |
| `accounts/fireworks/routers/glm-5p3-fast` | GLM 5.3 Fast | 1048572 | 262144 | text | yes | yes | 2.1 | 6.6 | 2026-08-14 |
| `accounts/fireworks/routers/glm-flash-latest` | GLM Flash Latest (GLM 5.3 Flash) | 1048573 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `accounts/fireworks/routers/deepseek-flash-latest` | DeepSeek Flash Latest | 1000000 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `accounts/fireworks/routers/glm-5p3-spot` | GLM 5.3 Spot | 1048573 | 262144 | text | yes | yes | 0.7 | 2.2 | 2026-08-14 |
| `accounts/fireworks/routers/glm-fast-latest` | GLM 5.3 Fast (Latest) | 1048572 | 262144 | text | yes | yes | 2.1 | 6.6 | 2026-08-14 |
| `accounts/fireworks/routers/kimi-fast-latest` | Kimi Fast Latest | 1048576 | 1048576 | text, image | yes | yes | 4.5 | 22.5 | 2026-07-16 |
| `accounts/fireworks/routers/deepseek-v4p1-flash-1017-flex` | DeepSeek V4.1 Flash 1017 Flex | 1048576 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-17 |
| `accounts/fireworks/routers/glm-5p3-us` | GLM 5.3 (US) | 1048573 | 262144 | text | yes | yes | 2.1 | 6.6 | 2026-08-14 |
| `accounts/fireworks/routers/glm-latest` | GLM Latest | 1048573 | 262144 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `accounts/fireworks/routers/deepseek-v4p1-flash-us` | DeepSeek V4.1 Flash (US) | 1048576 | 384000 | text, image | yes | yes | 0.45 | 1.8 | 2026-09-10 |
| `accounts/fireworks/routers/qwen-max-latest` | Qwen Max Latest (Qwen3.8 Max) | 262144 | 131072 | text, image | yes | yes | 2 | 6 | 2026-08-03 |
| `accounts/fireworks/routers/kimi-k3p1-pro-us` | Kimi K3.1 Pro (US) | 1048576 | 1048576 | text, image | yes | yes | 2.5 | 12.5 | 2026-10-23 |
| `accounts/fireworks/routers/minimax-latest` | MiniMax Latest | 512000 | 512000 | text | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `accounts/fireworks/routers/kimi-latest` | Kimi Latest (Kimi K3.1 Pro) | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `accounts/fireworks/routers/deepseek-v4p1-flash-1017-us` | DeepSeek V4.1 Flash 1017 (US) | 1048576 | 384000 | text, image | yes | yes | 0.45 | 1.8 | 2026-10-17 |
| `accounts/fireworks/routers/kimi-k3-us` | Kimi K3 (US) | 1048576 | 1048576 | text, image | yes | yes | 4.5 | 22.5 | 2026-07-16 |
| `accounts/fireworks/routers/glm-5p3-flash-flex` | GLM 5.3 Flash Flex | 1048573 | 131072 | text, image | yes | yes | 0.075 | 0.25 | 2026-08-26 |
| `accounts/fireworks/routers/kimi-k3p1-pro-ultrafast` | Kimi K3.1 Pro Ultra-fast | 1048576 | 1048576 | text, image | yes | yes | 5 | 25 | 2026-10-23 |
| `accounts/fireworks/routers/kimi-k3-spot` | Kimi K3 Spot | 1048576 | 1048576 | text, image | yes | yes | 2.1 | 10.5 | 2026-07-16 |
| `accounts/fireworks/routers/deepseek-v4p1-flash-1017-ultrafast` | DeepSeek V4.1 Flash 1017 Ultra-fast | 1000000 | 384000 | text, image | yes | yes | 1.2 | 4.8 | 2026-10-17 |
| `accounts/fireworks/models/ultramarine-1-flash-us` | Ultramarine 1 Flash | 1048576 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-12 |
| `accounts/fireworks/models/glm-5p3-flash` | GLM 5.3 Flash | 1048573 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `accounts/fireworks/models/nemotron-3-ultra-nvfp4` | Nemotron 3 Ultra 550B A55B | 262144 | 128000 | text | yes | yes | 0.6 | 2.4 | 2026-06-04 |
| `accounts/fireworks/models/hy4-flash` | Hy4 flash | 524288 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `accounts/fireworks/models/qwen4-max` | Qwen4 Max | 262144 | 262144 | text, image | yes | yes | 1.5 | 4.5 | 2026-11-16 |
| `accounts/fireworks/models/qwen3p8-max` | Qwen3.8 Max | 262144 | 131072 | text, image | yes | yes | 2 | 6 | 2026-08-03 |
| `accounts/fireworks/models/inkling-2-small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.3 | 1 | 2026-11-05 |
| `accounts/fireworks/models/deepseek-v4p1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `accounts/fireworks/models/nemotron-lightning-3p5-30b-a3b` | Nemotron 3.5 Lightning 30B A3B | 262144 | 262144 | text | yes | yes | 0.05 | 0.2 | 2026-08-11 |
| `accounts/fireworks/models/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `accounts/fireworks/models/minimax-m3p1-flash` | MiniMax-M3.1-Flash | 1048576 | 524288 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `accounts/fireworks/models/muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `accounts/fireworks/models/kimi-k3p1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `accounts/fireworks/models/inkling-2-mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-20 |
| `accounts/fireworks/models/qwen3p8-2p4t-a95b` | Qwen3.8 2.4T A95B | 262144 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `accounts/fireworks/models/deepseek-v4p1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `accounts/fireworks/models/minimax-m3` | MiniMax-M3 | 512000 | 512000 | text | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `accounts/fireworks/models/ember-1` | Ember-1 | 1048576 | 131072 | text, image | yes | yes | 3 | 15 | 2026-09-22 |
| `accounts/fireworks/models/glm-5p3` | GLM 5.3 | 1048573 | 262144 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `accounts/fireworks/models/llama-v3p3-70b-instruct` | accounts/fireworks/models/llama-v3p3-70b-instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `FIREWORKS_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.fireworks.ai/inference/v1`; `FIREWORKS_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
