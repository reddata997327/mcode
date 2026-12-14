# Baseten

- **id** `baseten`
- **kind** `openai` — `POST https://inference.baseten.co/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://inference.baseten.co/v1`
- **base override** `BASETEN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `BASETEN_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 20 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `moonshotai/Kimi-K3` | Kimi K3 | 1048576 | 262144 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/Kimi-K3.1-Pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `deepseek-ai/DeepSeek-V4.1-Flash-Fast` | DeepSeek V4.1 Flash Fast | 1048576 | 131072 | text, image | yes | yes | 0.6 | 2.4 | 2026-09-10 |
| `deepseek-ai/DeepSeek-V4-Flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 384000 | text | yes | yes | 0.13 | 0.26 | 2026-07-31 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017-Fast` | DeepSeek V4.1 Flash 1017 Fast | 1048576 | 262144 | text, image | yes | yes | 0.6 | 2.4 | 2026-10-17 |
| `deepseek-ai/DeepSeek-V4.1-Flash` | DeepSeek V4.1 Flash | 1048576 | 262144 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 262144 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 262144 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `zai-org/GLM-5.3-Flash` | GLM 5.3 Flash | 1048576 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/GLM-5.3-Fast` | GLM 5.3 Fast | 1048576 | 262144 | text, image | yes | yes | 2.1 | 6.6 | 2026-08-14 |
| `zai-org/GLM-5.2-Fast` | GLM 5.2 Fast | 1048576 | 262144 | text, image | yes | yes | 2.1 | 6.6 | 2026-06-13 |
| `zai-org/GLM-5.3` | GLM 5.3 | 1048576 | 262144 | text, image | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM 5.2 | 1048576 | 262144 | text, image | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `zai-org/GLM-5.4` | GLM 5.4 | 1048576 | 262144 | text, image, video | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `reflection/Beam-1.0` | Beam | 1048576 | 131072 | text | yes | yes | 0.4 | 1.2 | 2026-10-05 |
| `nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B` | Nemotron 3.5 Super VL | 1048576 | 1048576 | text, image | yes | yes | 0.2 | 0.5 | 2026-10-15 |
| `nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B` | Nemotron 3 Ultra | 202800 | 202800 | text | yes | yes | 0.6 | 2.4 | 2026-06-04 |
| `openai/gpt-oss-120b` | OpenAI GPT 120B | 128072 | 128072 | text | yes | yes | 0.1 | 0.5 | 2025-08-05 |
| `meta-models/muse-spark-open` | Muse Spark Open | 1048576 | 1048576 | text, image | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `deepseek-ai/DeepSeek-V3.1` | deepseek-ai/DeepSeek-V3.1 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `BASETEN_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://inference.baseten.co/v1`; `BASETEN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
