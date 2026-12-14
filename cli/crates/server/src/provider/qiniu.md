# Qiniu AI

- **id** `qiniu`
- **kind** `openai` — `POST https://api.qnaigc.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.qnaigc.com/v1`
- **base override** `QINIU_BASE_URL`
- **models endpoint** `GET /models`
- **key** `QINIU_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 44 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `doubao-seed-2.0-lite` | Doubao Seed 2.0 Lite | 256000 | 131072 | text, image, audio, video | yes | yes | 0.0869565 | 0.521739 | 2026-02-14 |
| `qwen3.5-397b-a17b` | Qwen3.5 397B A17B | 256000 | 64000 | text, image | yes | yes | 0.173913 | 1.04348 | 2026-02-15 |
| `doubao-seed-2.0-mini` | Doubao Seed 2.0 Mini | 256000 | 131072 | text, image, audio, video | yes | yes | 0.0289855 | 0.289855 | 2026-02-14 |
| `doubao-seed-1.6-thinking` | Doubao-Seed 1.6 Thinking | 256000 | 32000 | image, text, video | yes | yes | 0.115942 | 1.15942 | 2025-08-15 |
| `qwen-vl-max-2025-01-25` | Qwen VL-MAX-2025-01-25 | 128000 | 4096 | text, image, audio, video | yes | no | 0.434783 | 1.30435 | 2025-08-05 |
| `qwen-max-2025-01-25` | Qwen2.5-Max-2025-01-25 | 128000 | 4096 | text | yes | no | 0.347826 | 1.3913 | 2024-04-03 |
| `deepseek-v3.1` | DeepSeek-V3.1 | 128000 | 32000 | text | yes | yes | 0.57971 | 1.73913 | 2025-08-21 |
| `qwen3-next-80b-a3b-instruct` | Qwen3 Next 80B A3B Instruct | 131072 | 32768 | text | yes | no | 0.144928 | 0.57971 | 2025-09 |
| `qwen3-coder-480b-a35b-instruct` | Qwen3 Coder 480B A35B Instruct | 262000 | 4096 | text | yes | no | 0.869565 | 3.47826 | 2025-07-22 |
| `kimi-k2` | Kimi K2 | 128000 | 128000 | text | yes | no | 0.57971 | 2.31884 | 2025-07-11 |
| `doubao-seed-2.0-pro` | Doubao Seed 2.0 Pro | 256000 | 128000 | text, image, video | yes | yes | 0.463768 | 2.31884 | 2026-02-14 |
| `qwen3-30b-a3b-instruct-2507` | Qwen3 30b A3b Instruct 2507 | 128000 | 32000 | text | yes | no | 0.108696 | 0.434783 | 2025-07-28 |
| `qwen3-30b-a3b-thinking-2507` | Qwen3 30b A3b Thinking 2507 | 126000 | 32000 | text | yes | yes | 0.108696 | 1.08696 | 2026-02-04 |
| `doubao-seed-2.0-code` | Doubao Seed 2.0 Code | 256000 | 128000 | text, image, video | yes | yes | 0.463768 | 2.31884 | 2026-02-14 |
| `qwen3-235b-a22b-instruct-2507` | Qwen3 235b A22B Instruct 2507 | 262144 | 64000 | text | yes | no | 0.289855 | 1.15942 | 2025-07-21 |
| `qwen3-30b-a3b` | Qwen3 30B A3B | 40000 | 4096 | text | yes | yes | 0.108696 | 0.434783 | 2025-04-28 |
| `doubao-seed-1.6` | Doubao-Seed 1.6 | 256000 | 32000 | text, image, video | yes | yes | 0.115942 | 1.15942 | 2025-10-15 |
| `doubao-1.5-vision-pro` | Doubao 1.5 Vision Pro | 128000 | 16000 | text, image, video | no | no | 0.434783 | 1.30435 | 2025-08-05 |
| `qwen3-235b-a22b-thinking-2507` | Qwen3 235B A22B Thinking 2507 | 262144 | 4096 | text | yes | yes | 0.289855 | 2.89855 | 2025-07-25 |
| `qwen3-235b-a22b` | Qwen 3 235B A22B | 128000 | 32000 | text | yes | yes | 0.289855 | 1.15942 | 2025-04-28 |
| `qwen3-vl-30b-a3b-thinking` | Qwen3-Vl 30b A3b Thinking | 128000 | 32000 | text, image, video | yes | yes | 0.108696 | 1.08696 | 2026-02-09 |
| `deepseek-v3` | DeepSeek-V3 | 128000 | 16000 | text | yes | no | 0.289855 | 1.15942 | 2024-12-26 |
| `doubao-1.5-pro-32k` | Doubao 1.5 Pro 32k | 128000 | 12000 | text | yes | no | 0.115942 | 0.289855 | 2025-08-05 |
| `qwen3-max-preview` | Qwen3 Max Preview | 256000 | 64000 | text | yes | no | 0.869565 | 3.47826 | 2025-09-05 |
| `glm-4.5` | GLM 4.5 | 131072 | 98304 | text | yes | yes | 0.57971 | 2.31884 | 2025-07-28 |
| `doubao-seed-1.6-flash` | Doubao-Seed 1.6 Flash | 256000 | 32000 | text, image, video | yes | yes | 0.0217391 | 0.217391 | 2025-08-28 |
| `MiniMax-M1` | MiniMax M1 | 1000000 | 80000 | text | yes | yes | 0.57971 | 2.31884 | 2025-06-17 |
| `qwen3-32b` | Qwen3 32B | 40000 | 4096 | text | yes | yes | 0.289855 | 1.15942 | 2025-04-28 |
| `qwen-turbo` | Qwen-Turbo | 1000000 | 4096 | text | yes | yes | 0.0434783 | 0.0869565 | 2024-11-01 |
| `qwen3-max` | Qwen3 Max | 262144 | 65536 | text | yes | no | 0.869565 | 3.47826 | 2025-09-23 |
| `qwen3-next-80b-a3b-thinking` | Qwen3 Next 80B A3B Thinking | 131072 | 32768 | text | yes | yes | 0.144928 | 1.44928 | 2025-09 |
| `qwen2.5-vl-72b-instruct` | Qwen 2.5 VL 72B Instruct | 128000 | 8192 | text, image, video | yes | no | 2.31884 | 6.95652 | 2025-01-26 |
| `moonshotai/kimi-k2-thinking` | Kimi K2 Thinking | 256000 | 100000 | text | yes | yes | 0.57971 | 2.31884 | 2025-11-06 |
| `moonshotai/kimi-k2.5` | Moonshotai/Kimi-K2.5 | 256000 | 256000 | text, image, video | yes | yes | 0.57971 | 3.04348 | 2026-01-27 |
| `z-ai/glm-5` | Z-Ai/GLM 5 | 200000 | 128000 | text | yes | yes | 0.57971 | 2.6087 | 2026-02-12 |
| `z-ai/glm-4.6` | Z-AI/GLM 4.6 | 200000 | 200000 | text | yes | yes | 1.04348 | 1.82609 | 2025-09-30 |
| `z-ai/glm-4.7` | Z-Ai/GLM 4.7 | 200000 | 200000 | text | yes | yes | 0.45913 | 1.81565 | 2025-12-22 |
| `meituan/longcat-flash-lite` | Meituan/Longcat-Flash-Lite | 256000 | 256000 | text | yes | yes | 0 | 0 | 2026-02-06 |
| `minimax/minimax-m2.5-highspeed` | Minimax/Minimax-M2.5 Highspeed | 204800 | 128000 | text | yes | yes | 0.608696 | 2.43478 | 2026-02-13 |
| `minimax/minimax-m2.1` | Minimax/Minimax-M2.1 | 204800 | 128000 | text | yes | yes | 0.304348 | 1.21739 | 2025-12-23 |
| `minimax/minimax-m2` | Minimax/Minimax-M2 | 200000 | 128000 | text | yes | yes | 0.304348 | 1.21739 | 2025-10-27 |
| `minimax/minimax-m2.5` | Minimax/Minimax-M2.5 | 204800 | 128000 | text | yes | yes | 0.304348 | 1.21739 | 2026-02-12 |
| `deepseek/deepseek-v3.2-exp-thinking` | DeepSeek/DeepSeek-V3.2-Exp-Thinking | 128000 | 32000 | text | yes | yes | 0.289855 | 0.434783 | 2025-09-29 |
| `deepseek/deepseek-v3.2-251201` | Deepseek/DeepSeek-V3.2 | 128000 | 32000 | text | yes | yes | 0.289855 | 0.434783 | 2025-12-01 |

## Requirements

- A key from the provider's console, exported as `QINIU_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.qnaigc.com/v1`; `QINIU_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
