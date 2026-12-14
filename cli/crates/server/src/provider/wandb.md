# W&B Inference

- **id** `wandb`
- **kind** `openai` — `POST https://api.inference.wandb.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.inference.wandb.ai/v1`
- **base override** `WANDB_BASE_URL`
- **models endpoint** `GET /models`
- **key** `WANDB_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 24 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `meta-llama/Llama-3.3-70B-Instruct` | Llama 3.3 70B | 128000 | 128000 | text | yes | no | 0.71 | 0.71 | 2024-12-06 |
| `meta-llama/Llama-3.1-8B-Instruct` | Llama 3.1 8B | 131072 | 131072 | text | yes | no | 0.22 | 0.22 | 2024-07-23 |
| `moonshotai/Kimi-K2.7-Code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.6 | 3 | 2026-06-12 |
| `moonshotai/Kimi-K2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.65 | 3.41 | 2026-04-20 |
| `deepseek-ai/DeepSeek-V4-Flash-0731` | DeepSeek V4 Flash 0731 | 262144 | 262144 | text | yes | yes | 0.13 | 0.27 | 2026-07-31 |
| `deepseek-ai/DeepSeek-V3.1` | DeepSeek V3.1 | 161000 | 161000 | text | yes | no | 0.5 | 1.5 | 2025-08-21 |
| `deepseek-ai/DeepSeek-V4.1-Flash` | DeepSeek V4.1 Flash | 1048576 | 1048576 | text, image | yes | yes | 0.13 | 0.59 | 2026-09-10 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 1048576 | text | yes | yes | 1.31 | 3.96 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 1048576 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `google/gemma-4-26B-A4B-it` | Gemma 4 26B A4B | 262144 | 262144 | text, image, video | yes | yes | 0.1 | 0.3 | 2026-04-02 |
| `google/gemma-4-31B-it` | Gemma 4 31B | 262144 | 262144 | text, image, video | yes | yes | 0.1 | 0.34 | 2026-04-02 |
| `zai-org/GLM-5.3-Flash` | GLM 5.3 Flash | 1048576 | 1048576 | text, image, video | yes | yes | 0.12 | 0.38 | 2026-08-26 |
| `zai-org/GLM-5.3` | GLM 5.3 | 1048576 | 1048576 | text | yes | yes | 0.75 | 3 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM 5.2 | 1048576 | 1048576 | text | yes | yes | 0.62 | 2.42 | 2026-06-13 |
| `reflection/Beam-1.0-501B-A23B` | Beam 1.0 501B A23B | 1048576 | 1048576 | text | yes | yes | 0.3 | 1 | 2026-10-05 |
| `nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B` | Nemotron 3.5 Super VL | 1048576 | 1048576 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-10-15 |
| `nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B` | Nemotron 3 Ultra | 262144 | 262144 | text | yes | yes | 0.5 | 2.15 | 2026-06-04 |
| `nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B` | Nemotron 3.5 Lightning | 262144 | 262144 | text | yes | yes | 0.07 | 0.2 | 2026-08-11 |
| `openai/gpt-oss-20b` | gpt-oss-20b | 131072 | 131072 | text | yes | yes | 0.03 | 0.13 | 2025-08-05 |
| `openai/gpt-oss-120b` | gpt-oss-120b | 131072 | 131072 | text | yes | yes | 0.03 | 0.17 | 2025-08-05 |
| `MiniMaxAI/MiniMax-M3` | MiniMax M3 | 262144 | 262144 | text, image, video | yes | yes | 0.23 | 0.96 | 2026-06-01 |
| `ibm-granite/granite-4.2-8b` | Granite 4.2 8B | 131072 | 131072 | text | yes | yes | 0.06 | 0.15 | 2026-08-25 |
| `Qwen/Qwen3.8-27B` | Qwen3.8 27B | 262144 | 262144 | text, image, video | yes | yes | 0.4 | 3 | 2026-08-14 |
| `Qwen/Qwen3.6-35B-A3B` | Qwen3.6 35B A3B | 262144 | 262144 | text, image, video | yes | yes | 0.1 | 0.89 | 2026-04-17 |

## Requirements

- A key from the provider's console, exported as `WANDB_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.inference.wandb.ai/v1`; `WANDB_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
