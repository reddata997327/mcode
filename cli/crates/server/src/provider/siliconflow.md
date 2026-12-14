# SiliconFlow

- **id** `siliconflow`
- **kind** `openai` — `POST https://api.siliconflow.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.siliconflow.com/v1`
- **base override** `SILICONFLOW_BASE_URL`
- **models endpoint** `GET /models`
- **key** `SILICONFLOW_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 57 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inclusionAI/Ling-flash-2.0` | inclusionAI/Ling-flash-2.0 | 131000 | 131000 | text | yes | no | 0.14 | 0.57 | 2025-09-18 |
| `moonshotai/Kimi-K2.7-Code` | Kimi K2.7 Code | 262144 | 262144 | text, image | yes | yes | 0.85916 | 3.8 | 2026-06-12 |
| `moonshotai/Kimi-K3` | Kimi K3 | 1048576 | 262000 | text, image | yes | yes | 2.7 | 13.5 | 2026-07-16 |
| `moonshotai/Kimi-K2.5` | moonshotai/Kimi-K2.5 | 262000 | 262000 | text, image | yes | yes | 0.45 | 2.25 | 2026-01-27 |
| `moonshotai/Kimi-K2.6` | moonshotai/Kimi-K2.6 | 262000 | 262000 | text, image | yes | yes | 0.77 | 3.4 | 2026-04-20 |
| `deepseek-ai/DeepSeek-V4-Flash-Vision-Exp` | DeepSeek V4 Flash Vision Exp | 1000000 | 384000 | text, image | yes | yes | 0.44 | 1.32 | 2026-08-21 |
| `deepseek-ai/DeepSeek-V4-Flash` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.13 | 0.28 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V3.2-Exp` | deepseek-ai/DeepSeek-V3.2-Exp | 164000 | 164000 | text | yes | yes | 0.27 | 0.41 | 2025-10-10 |
| `deepseek-ai/DeepSeek-V4-Flash-0731` | DeepSeek V4 Flash 0731 | 1000000 | 384000 | text | yes | yes | 0.22 | 0.66 | 2026-07-31 |
| `deepseek-ai/DeepSeek-V3` | deepseek-ai/DeepSeek-V3 | 164000 | 164000 | text | yes | no | 0.25 | 1 | 2025-03-24 |
| `deepseek-ai/DeepSeek-R1` | deepseek-ai/DeepSeek-R1 | 164000 | 164000 | text | yes | yes | 0.5 | 2.18 | 2025-05-28 |
| `deepseek-ai/DeepSeek-V3.1` | deepseek-ai/DeepSeek-V3.1 | 164000 | 164000 | text | yes | yes | 0.27 | 1 | 2025-08-21 |
| `deepseek-ai/DeepSeek-V4-Pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 1.50162 | 3.135 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1000000 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V3.2` | deepseek-ai/DeepSeek-V3.2 | 164000 | 164000 | text | yes | yes | 0.27 | 0.42 | 2025-12-01 |
| `deepseek-ai/DeepSeek-V3.1-Terminus` | deepseek-ai/DeepSeek-V3.1-Terminus | 164000 | 164000 | text | yes | yes | 0.27 | 1 | 2025-09-29 |
| `nex-agi/Nex-N2-Pro` | Nex-N2-Pro | 262144 | 256000 | text, image | yes | yes | 0.5 | 2.5 | 2026-06-02 |
| `google/gemma-4-26B-A4B-it` | Gemma 4 26B A4B IT | 262144 | 262144 | text, image | yes | no | 0.14 | 0.4 | 2026-04-02 |
| `google/gemma-4-12B-it` | Gemma 4 12B IT | 262144 | 262144 | text, image | yes | no | 0.1 | 0.3 | 2026-06-09 |
| `google/gemma-4-31B-it` | Gemma 4 31B IT | 262144 | 262144 | text, image | yes | no | 0.75 | 1 | 2026-04-02 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1049000 | 262000 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/GLM-5.1` | zai-org/GLM-5.1 | 205000 | 131000 | text | yes | yes | 1.19 | 3.74 | 2026-04-07 |
| `zai-org/GLM-4.5-Air` | zai-org/GLM-4.5-Air | 131000 | 131000 | text | yes | no | 0.14 | 0.86 | 2025-07-28 |
| `zai-org/GLM-5V-Turbo` | zai-org/GLM-5V-Turbo | 202752 | 131072 | text, image | yes | yes | 1.2 | 4 | 2026-04-01 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1049000 | 262000 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1049000 | 262000 | text | yes | yes | 1.302 | 4.092 | 2026-06-13 |
| `zai-org/GLM-5` | zai-org/GLM-5 | 205000 | 131072 | text | yes | yes | 0.95 | 2.55 | 2026-02-12 |
| `stepfun-ai/Step-3.5-Flash` | stepfun-ai/Step-3.5-Flash | 262000 | 66000 | text | yes | yes | 0.1 | 0.3 | 2026-01-29 |
| `openai/gpt-oss-20b` | openai/gpt-oss-20b | 131000 | 8000 | text | no | no | 0.04 | 0.18 | 2025-08-05 |
| `openai/gpt-oss-120b` | openai/gpt-oss-120b | 131000 | 8000 | text | no | yes | 0.05 | 0.45 | 2025-08-05 |
| `MiniMaxAI/MiniMax-M2.5` | MiniMaxAI/MiniMax-M2.5 | 197000 | 131000 | text | yes | no | 0.3 | 1.2 | 2026-02-12 |
| `MiniMaxAI/MiniMax-M3` | MiniMax-M3 | 1048576 | 131000 | text, image | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `ByteDance-Seed/Seed-OSS-36B-Instruct` | ByteDance-Seed/Seed-OSS-36B-Instruct | 262000 | 262000 | text | yes | no | 0.21 | 0.57 | 2025-09-04 |
| `tencent/Hunyuan-A13B-Instruct` | tencent/Hunyuan-A13B-Instruct | 131000 | 131000 | text | no | yes | 0.14 | 0.57 | 2025-06-30 |
| `tencent/Hy3` | Hy3 | 262144 | 262144 | text | yes | yes | 0.132 | 0.528 | 2026-07-06 |
| `Qwen/Qwen3.5-122B-A10B` | Qwen3.5 122B-A10B | 262144 | 262144 | text, image | yes | no | 0.26 | 2.08 | 2026-02-23 |
| `Qwen/Qwen3.8-2.4T-A95B` | Qwen3.8 2.4T A95B | 1049000 | 131000 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `Qwen/Qwen3-14B` | Qwen/Qwen3-14B | 131000 | 131000 | text | yes | yes | 0.07 | 0.28 | 2025-04-30 |
| `Qwen/Qwen2.5-72B-Instruct` | Qwen/Qwen2.5-72B-Instruct | 33000 | 4000 | text | yes | no | 0.59 | 0.59 | 2024-09-18 |
| `Qwen/Qwen3-VL-30B-A3B-Thinking` | Qwen/Qwen3-VL-30B-A3B-Thinking | 262000 | 262000 | text, image | yes | yes | 0.29 | 1 | 2025-10-11 |
| `Qwen/Qwen3-Coder-480B-A35B-Instruct` | Qwen/Qwen3-Coder-480B-A35B-Instruct | 262000 | 262000 | text | yes | no | 0.25 | 1 | 2025-07-22 |
| `Qwen/Qwen2.5-7B-Instruct` | Qwen/Qwen2.5-7B-Instruct | 33000 | 4000 | text | yes | no | 0.05 | 0.05 | 2024-09-19 |
| `Qwen/Qwen3-VL-30B-A3B-Instruct` | Qwen/Qwen3-VL-30B-A3B-Instruct | 262000 | 262000 | text, image | yes | no | 0.29 | 1 | 2025-10-04 |
| `Qwen/Qwen3.5-35B-A3B` | Qwen3.5 35B-A3B | 262144 | 262144 | text, image | yes | no | 0.24 | 1.8 | 2026-02-23 |
| `Qwen/Qwen3-Coder-30B-A3B-Instruct` | Qwen/Qwen3-Coder-30B-A3B-Instruct | 262000 | 262000 | text | yes | no | 0.07 | 0.28 | 2025-07-31 |
| `Qwen/Qwen3.5-9B` | Qwen/Qwen3.5-9B | 262144 | 262144 | text, image | yes | no | 0.1 | 0.15 | 2026-02-23 |
| `Qwen/Qwen3.6-35B-A3B` | Qwen3.6 35B-A3B | 262144 | 262144 | text, image | yes | no | 0.24 | 1.8 | 2026-04-17 |
| `Qwen/Qwen3-VL-32B-Instruct` | Qwen/Qwen3-VL-32B-Instruct | 262000 | 262000 | text, image | yes | no | 0.2 | 0.6 | 2025-10-21 |
| `Qwen/Qwen3.5-27B` | Qwen3.5 27B | 262144 | 262144 | text, image | yes | no | 0.25 | 2 | 2026-02-23 |
| `Qwen/Qwen3-30B-A3B-Instruct-2507` | Qwen/Qwen3-30B-A3B-Instruct-2507 | 262000 | 262000 | text | yes | no | 0.09 | 0.3 | 2025-07-28 |
| `Qwen/Qwen3-8B` | Qwen/Qwen3-8B | 131000 | 131000 | text | yes | yes | 0.06 | 0.06 | 2025-04-29 |
| `Qwen/Qwen3-32B` | Qwen/Qwen3-32B | 131000 | 131000 | text | yes | yes | 0.14 | 0.57 | 2025-04-28 |
| `Qwen/Qwen3.6-27B` | Qwen3.6 27B | 262144 | 262144 | text, image | yes | no | 0.3 | 3.2 | 2026-04-22 |
| `Qwen/Qwen3-VL-8B-Instruct` | Qwen/Qwen3-VL-8B-Instruct | 262000 | 262000 | text, image | yes | no | 0.18 | 0.68 | 2025-10-15 |
| `Qwen/Qwen3.5-397B-A17B` | Qwen3.5 397B-A17B | 262144 | 262144 | text | yes | no | 0.39 | 2.34 | 2026-02-15 |
| `Qwen/Qwen3-VL-32B-Thinking` | Qwen/Qwen3-VL-32B-Thinking | 262000 | 262000 | text, image | yes | yes | 0.2 | 1.5 | 2025-10-21 |
| `meituan-longcat/LongCat-2.0` | LongCat-2.0 | 1049000 | 131072 | text | yes | yes | 0.75 | 2.95 | 2026-06-30 |

## Requirements

- A key from the provider's console, exported as `SILICONFLOW_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.siliconflow.com/v1`; `SILICONFLOW_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
