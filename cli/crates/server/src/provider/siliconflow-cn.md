# SiliconFlow (CN)

- **id** `siliconflow-cn`
- **kind** `openai` — `POST https://api.siliconflow.cn/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.siliconflow.cn/v1`
- **base override** `SILICONFLOW_CN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `SILICONFLOW_CN_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 37 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inclusionAI/Ling-flash-2.0` | inclusionAI/Ling-flash-2.0 | 131000 | 131000 | text | yes | no | 0.149447 | 0.59779 | 2025-09-18 |
| `moonshotai/Kimi-K2.7-Code` | Kimi K2.7 Code | 262144 | 262144 | text, image | yes | yes | 0.974576 | 4.04824 | 2026-06-12 |
| `deepseek-ai/DeepSeek-V4-Flash` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.448342 | 1.34503 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V3` | deepseek-ai/DeepSeek-V3 | 164000 | 164000 | text | yes | no | 0.298895 | 1.19558 | 2025-03-24 |
| `deepseek-ai/DeepSeek-R1` | deepseek-ai/DeepSeek-R1 | 164000 | 164000 | text | yes | yes | 0.59779 | 2.39116 | 2025-05-28 |
| `deepseek-ai/DeepSeek-V4-Pro` | deepseek-ai/DeepSeek-V4-Pro | 1049000 | 393000 | text | yes | yes | 1.79337 | 3.58674 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V4.1-Flash` | DeepSeek V4.1 Flash | 1000000 | 384000 | text, image | yes | yes | - | - | 2026-09-10 |
| `deepseek-ai/DeepSeek-V3.2` | deepseek-ai/DeepSeek-V3.2 | 164000 | 164000 | text | yes | yes | 0.59779 | 0.896685 | 2025-12-01 |
| `deepseek-ai/DeepSeek-V3.1-Terminus` | deepseek-ai/DeepSeek-V3.1-Terminus | 164000 | 164000 | text | yes | yes | 0.59779 | 1.79337 | 2025-09-29 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image | yes | yes | 0.119948 | 0.419817 | 2026-08-26 |
| `zai-org/GLM-4.5-Air` | zai-org/GLM-4.5-Air | 131000 | 131000 | text | yes | no | 0.149447 | 0.896685 | 2025-07-28 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.19948 | 4.19817 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1049000 | 262000 | text | yes | yes | 1.19558 | 4.18453 | 2026-06-13 |
| `Pro/moonshotai/Kimi-K2.6` | Pro/moonshotai/Kimi-K2.6 | 262000 | 262000 | text, image | yes | yes | 0.971409 | 4.03508 | 2026-04-20 |
| `Pro/deepseek-ai/DeepSeek-V3` | Pro/deepseek-ai/DeepSeek-V3 | 164000 | 164000 | text | yes | no | 0.298895 | 1.19558 | 2025-03-24 |
| `Pro/deepseek-ai/DeepSeek-R1` | Pro/deepseek-ai/DeepSeek-R1 | 164000 | 164000 | text | yes | yes | 0.59779 | 2.39116 | 2025-05-28 |
| `Pro/deepseek-ai/DeepSeek-V3.2` | Pro/deepseek-ai/DeepSeek-V3.2 | 164000 | 164000 | text | yes | yes | 0.59779 | 0.896685 | 2025-12-01 |
| `Pro/deepseek-ai/DeepSeek-V3.1-Terminus` | Pro/deepseek-ai/DeepSeek-V3.1-Terminus | 164000 | 164000 | text | yes | yes | 0.59779 | 1.79337 | 2025-09-29 |
| `ByteDance-Seed/Seed-OSS-36B-Instruct` | ByteDance-Seed/Seed-OSS-36B-Instruct | 262000 | 262000 | text | yes | no | 0.224171 | 0.59779 | 2025-09-04 |
| `Qwen/Qwen3-14B` | Qwen/Qwen3-14B | 131000 | 131000 | text | yes | yes | 0.0747237 | 0.298895 | 2025-04-30 |
| `Qwen/Qwen3.5-4B` | Qwen/Qwen3.5-4B | 262144 | 65536 | text, image, video | yes | yes | 0 | 0 | 2026-03-02 |
| `Qwen/Qwen3.8-27B` | Qwen3.8 27B | 262144 | 131072 | text, image | yes | yes | 0.449804 | 1.79922 | 2026-08-14 |
| `Qwen/Qwen2.5-72B-Instruct` | Qwen/Qwen2.5-72B-Instruct | 33000 | 4000 | text | yes | no | 0.617218 | 0.617218 | 2024-09-18 |
| `Qwen/Qwen2.5-7B-Instruct` | Qwen/Qwen2.5-7B-Instruct | 33000 | 4000 | text | yes | no | 0 | 0 | 2024-09-19 |
| `Qwen/Qwen3-VL-30B-A3B-Instruct` | Qwen/Qwen3-VL-30B-A3B-Instruct | 262000 | 262000 | text, image, video | yes | no | 0.104613 | 0.418453 | 2025-10-04 |
| `Qwen/Qwen3.5-35B-A3B` | Qwen/Qwen3.5-35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.059779 | 0.478232 | 2026-02-23 |
| `Qwen/Qwen3.5-9B` | Qwen/Qwen3.5-9B | 262144 | 65536 | text, image, video | yes | yes | 0.0747237 | 0.59779 | 2026-02-23 |
| `Qwen/Qwen3.6-35B-A3B` | Qwen/Qwen3.6-35B-A3B | 262144 | 65536 | text, image, video | yes | no | 0.269005 | 1.61403 | 2026-04-17 |
| `Qwen/Qwen3-VL-32B-Instruct` | Qwen/Qwen3-VL-32B-Instruct | 262000 | 262000 | text, image, video | yes | no | 0.149447 | 0.59779 | 2025-10-21 |
| `Qwen/Qwen3.5-27B` | Qwen/Qwen3.5-27B | 262144 | 65536 | text, image, video | yes | yes | 0.0896685 | 0.717348 | 2026-02-23 |
| `Qwen/Qwen3-30B-A3B-Instruct-2507` | Qwen/Qwen3-30B-A3B-Instruct-2507 | 262000 | 262000 | text | yes | no | 0.104613 | 0.418453 | 2025-07-28 |
| `Qwen/Qwen3-8B` | Qwen/Qwen3-8B | 131000 | 131000 | text | yes | yes | 0 | 0 | 2025-04-29 |
| `Qwen/Qwen3-32B` | Qwen/Qwen3-32B | 131000 | 131000 | text | yes | yes | 0.149447 | 0.59779 | 2025-04-28 |
| `Qwen/Qwen3.6-27B` | Qwen3.6 27B | 262144 | 65536 | text, image | yes | yes | 0.449804 | 2.69883 | 2026-04-22 |
| `Qwen/Qwen3-VL-8B-Instruct` | Qwen/Qwen3-VL-8B-Instruct | 262000 | 262000 | text, image, video | yes | no | 0.0747237 | 0.298895 | 2025-10-15 |
| `Qwen/Qwen3-VL-32B-Thinking` | Qwen/Qwen3-VL-32B-Thinking | 262000 | 262000 | text, image, video | yes | yes | 0.149447 | 1.49447 | 2025-10-21 |
| `meituan-longcat/LongCat-2.0` | LongCat-2.0 | 1048576 | 131072 | text | yes | yes | 0.749674 | 2.9987 | 2026-06-30 |

## Requirements

- A key from the provider's console, exported as `SILICONFLOW_CN_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.siliconflow.cn/v1`; `SILICONFLOW_CN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
