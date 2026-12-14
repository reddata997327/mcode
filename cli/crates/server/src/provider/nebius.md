# Nebius AI Studio

- **id** `nebius`
- **kind** `openai` — `POST https://api.studio.nebius.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.studio.nebius.com/v1`
- **base override** `NEBIUS_BASE_URL`
- **models endpoint** `GET /models`
- **key** `NEBIUS_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 25 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `NousResearch/Hermes-4-405B` | Hermes-4-405B | 131072 | 8192 | text | yes | yes | 1 | 3 | 2025-08-26 |
| `moonshotai/Kimi-K3` | Kimi K3 | 1024000 | 8000 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/Kimi-K3.1-Pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017-fast` | DeepSeek V4.1 Flash 1017 (fast) | 1048576 | 384000 | text, image | yes | yes | 0.6 | 2.4 | 2026-10-17 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `google/gemma-3-27b-it` | Gemma-3-27b-it | 110000 | 8192 | text, image | yes | no | 0.1 | 0.3 | 2025-03-12 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1024000 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `zai-org/GLM-5.4` | GLM-5.4 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `reflection/beam` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | 0.25 | 1 | 2026-10-05 |
| `nvidia/nemotron-3-super-120b-a12b` | Nemotron-3-Super-120B-A12B | 262144 | 32768 | text | yes | yes | 0.3 | 0.9 | 2026-03-11 |
| `nvidia/Nemotron-3-Ultra-550b-a55b` | Nemotron 3 Ultra 550B A55B | 1048576 | 1048576 | text | yes | yes | 1 | 3 | 2026-06-04 |
| `nvidia/Nemotron-3_5-Lightning` | Nemotron 3.5 Lightning 30B A3B | 1048576 | 1048576 | text | yes | yes | 0.06 | 0.24 | 2026-08-11 |
| `nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B` | NVIDIA-Nemotron-3-Nano-30B-A3B | 262144 | 262144 | text | yes | yes | 0.06 | 0.24 | 2025-12-15 |
| `nvidia/Nemotron-3.5-Super-VL` | Nemotron 3.5 Super VL 120B A12B | 1048576 | 1048576 | text, image, video | yes | yes | 0.3 | 0.9 | 2026-10-15 |
| `openai/gpt-oss-120b` | gpt-oss-120b | 131072 | 8192 | text | yes | yes | 0.15 | 0.6 | 2025-08-05 |
| `MiniMaxAI/MiniMax-M3` | MiniMax-M3 | 1048576 | 1048576 | text | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `MiniMaxAI/MiniMax-M3.1-Flash` | MiniMax-M3.1-Flash | 1048576 | 1048576 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `Qwen/Qwen3.8-27B` | Qwen3.8 27B | 1000000 | 131072 | text, image | yes | yes | 0.45 | 3 | 2026-08-14 |
| `Qwen/Qwen3-30B-A3B-Instruct-2507` | Qwen3-30B-A3B-Instruct-2507 | 262144 | 8192 | text | yes | no | 0.1 | 0.3 | 2025-07-28 |
| `meta-models/muse-spark-open` | Muse Spark Open | 1048576 | 1048576 | text, image, video | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `thinkingmachines/Inkling-2-Small` | Inkling 2 Small | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1 | 2026-11-05 |
| `meta-llama/Llama-3.3-70B-Instruct` | meta-llama/Llama-3.3-70B-Instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `NEBIUS_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.studio.nebius.com/v1`; `NEBIUS_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
