# Together AI

- **id** `together`
- **kind** `openai` — `POST https://api.together.xyz/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.together.xyz/v1`
- **base override** `TOGETHER_BASE_URL`
- **models endpoint** `GET /models`
- **key** `TOGETHER_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 28 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `moonshotai/Kimi-K3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/Kimi-K3.1-Pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017-fast` | DeepSeek V4.1 Flash 1017 Fast | 1048576 | 384000 | text, image | yes | yes | 0.6 | 2.4 | 2026-10-17 |
| `deepseek-ai/DeepSeek-V4.1-Flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1048575 | 400000 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1048575 | 262144 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1048575 | 164000 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `stepfun-ai/Step-5` | Step 5 | 1048576 | 65536 | text, image | yes | yes | 1 | 2.7 | 2026-12-01 |
| `reflection/Beam-1.0-501B-A23B` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | 0.4 | 1.2 | 2026-10-05 |
| `nvidia/NVIDIA-Nemotron-3.5-Super-VL` | Nemotron 3.5 Super VL 120B A12B | 262144 | 262144 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-10-15 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.15 | 0.6 | 2025-08-05 |
| `elorian-labs/glimpse-1.0` | Glimpse 1.0 | 262144 | 256000 | text, image, video | yes | yes | 0.6 | 3 | 2026-10-16 |
| `MiniMaxAI/MiniMax-M3.1-Flash` | MiniMax-M3.1-Flash | 1048576 | 524288 | text, image, video | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `tencent/Hy4` | Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `Qwen/Qwen3.7-Plus` | Qwen3.7 Plus | 1000000 | 131072 | text | yes | yes | 0.32 | 1.28 | 2026-06-02 |
| `Qwen/Qwen3.8-Flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `Qwen/Qwen3.5-9B` | Qwen3.5 9B | 262144 | 65536 | text, image, video | yes | yes | 0.17 | 0.25 | 2026-02-23 |
| `Qwen/Qwen3.7-Max` | Qwen3.7 Max | 1000000 | 131072 | text | yes | yes | 2.5 | 7.5 | 2026-05-21 |
| `Qwen/Qwen3.6-Plus` | Qwen3.6 Plus | 1000000 | 65536 | text | yes | yes | 0.5 | 3 | 2026-04-02 |
| `Qwen/Qwen4-Max` | Qwen4 Max | 1000000 | 262144 | text, image, video, pdf | yes | yes | 1.5 | 4.5 | 2026-11-16 |
| `meta-models/Muse-Spark-Open-816B-A42B` | Muse Spark Open | 1048576 | 131072 | text, image, video | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `meta-models/Muse-Glimmer-30B` | Muse Glimmer 30B | 131072 | 131072 | text, image | yes | yes | 0.35 | 1.5 | 2026-08-10 |
| `ricursive-ai/Ripple-65B-Preview` | Ripple 65B Preview | 131072 | 131072 | text | yes | yes | 0.2 | 0.6 | 2026-11-04 |
| `thinkingmachines/Inkling` | Inkling | 524288 | 131072 | text, image, audio | yes | yes | 1 | 4.05 | 2026-07-15 |
| `thinkingmachines/Inkling-2-Small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.3 | 1 | 2026-11-05 |
| `meta-llama/Llama-3.3-70B-Instruct-Turbo` | meta-llama/Llama-3.3-70B-Instruct-Turbo | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `TOGETHER_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.together.xyz/v1`; `TOGETHER_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
