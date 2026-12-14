# DeepInfra

- **id** `deepinfra`
- **kind** `openai` — `POST https://api.deepinfra.com/v1/openai/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.deepinfra.com/v1/openai`
- **base override** `DEEPINFRA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `DEEPINFRA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 80 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `meta-llama/Llama-4-Scout-17B-16E-Instruct` | Llama 4 Scout 17B | 327680 | 16384 | text, image | yes | no | 0.1 | 0.3 | 2025-04-05 |
| `meta-llama/Meta-Llama-3.1-8B-Instruct-Turbo` | Llama-3.1-8B-Instruct | 131072 | 4096 | text | yes | no | 0.02 | 0.04 | 2024-07-23 |
| `meta-llama/Llama-3.3-70B-Instruct-Turbo` | Llama 3.3 70B Turbo | 131072 | 16384 | text | yes | no | 0.1 | 0.32 | 2024-12-06 |
| `inclusionAI/Ling-3.0-flash-VL` | Ling 3.0 Flash VL | 131072 | 32768 | text, image, video | yes | yes | 0.06 | 0.18 | 2026-09-10 |
| `inclusionAI/Ling-3.0-flash` | Ling 3.0 Flash | 131072 | 32768 | text | yes | yes | 0.06 | 0.18 | 2026-07-23 |
| `inclusionAI/LingSante-3.1-air-VL` | LingSante 3.1 Air VL | 131072 | 32768 | text, image, video | yes | yes | 0.06 | 0.18 | 2026-11-19 |
| `moonshotai/Kimi-K3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 2.85 | 14.25 | 2026-07-16 |
| `moonshotai/Kimi-K3.1-Pro` | Kimi K3.1 Pro | 1048576 | 943718 | text, image | yes | yes | 1.9 | 9.5 | 2026-10-23 |
| `moonshotai/Kimi-K2.6` | Kimi K2.6 | 262144 | 16384 | text, image, video | yes | yes | 0.75 | 3.5 | 2026-04-20 |
| `deepseek-ai/DeepSeek-V4-Flash-Vision-Exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 384000 | text, image | yes | yes | 0.2156 | 0.6468 | 2026-08-21 |
| `deepseek-ai/DeepSeek-V4-Flash` | DeepSeek V4 Flash | 1048576 | 16384 | text | yes | yes | 0.09 | 0.18 | 2026-04-24 |
| `deepseek-ai/DeepSeek-R1-0528` | DeepSeek-R1-0528 | 163840 | 64000 | text | yes | yes | 0.5 | 2.15 | 2025-05-28 |
| `deepseek-ai/DeepSeek-V4-Flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 384000 | text | yes | yes | 0.06 | 0.18 | 2026-07-31 |
| `deepseek-ai/DeepSeek-V3` | DeepSeek-V3 | 163840 | 8192 | text | yes | no | 0.32 | 0.89 | 2024-12-26 |
| `deepseek-ai/DeepSeek-V3.1` | DeepSeek-V3.1 | 163840 | 8192 | text | yes | yes | 0.25 | 0.95 | 2025-08-21 |
| `deepseek-ai/DeepSeek-V4-Pro` | DeepSeek V4 Pro | 1048576 | 16384 | text | yes | yes | 1.3 | 2.6 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V4.1-Flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.14 | 0.42 | 2026-09-10 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 384000 | text | yes | yes | 1.3 | 2.6 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V3.2` | DeepSeek-V3.2 | 163840 | 64000 | text | yes | yes | 0.26 | 0.38 | 2025-12-01 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.098 | 0.294 | 2026-10-17 |
| `google/gemma-4-31B-it-turbo` | Gemma 4 31B IT | 262144 | 16384 | text, image, video | yes | yes | 0.09 | 0.34 | 2026-04-02 |
| `google/gemma-3-12b-it` | Gemma 3 12B IT | 131072 | 131072 | text, image | yes | no | 0.05 | 0.15 | 2025-03-12 |
| `google/gemma-3-27b-it` | Gemma 3 27B IT | 131072 | 131072 | text, image | yes | no | 0.08 | 0.16 | 2025-03-12 |
| `google/gemma-3-4b-it` | Gemma 3 4B IT | 131072 | 131072 | text, image | yes | no | 0.05 | 0.1 | 2025-03-12 |
| `google/gemma-4-26B-A4B-it` | Gemma 4 26B A4B IT | 262144 | 32768 | text, image | yes | yes | 0.07 | 0.34 | 2026-04-02 |
| `google/gemma-4-31B-it-Ultra` | Gemma 4 31B IT | 131072 | 8192 | text, image, video | yes | yes | 0.27 | 0.76 | 2026-04-02 |
| `google/gemma-4-31B-it` | Gemma 4 31B IT | 262144 | 32768 | text, image, video | yes | yes | 0.2 | 0.4 | 2026-04-02 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video, pdf | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 0.5625 | 2.5 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1048576 | 32768 | text | yes | yes | 0.5625 | 1.8 | 2026-06-13 |
| `zai-org/GLM-4.7` | GLM-4.7 | 202752 | 16384 | text | yes | yes | 0.4 | 1.75 | 2025-12-22 |
| `zai-org/GLM-4.6` | GLM-4.6 | 202752 | 131072 | text | yes | yes | 0.5 | 2 | 2025-09-30 |
| `nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B` | Nemotron 3 Ultra 550B A55B | 262144 | 128000 | text | yes | yes | 0.5 | 2.2 | 2026-06-04 |
| `nvidia/NVIDIA-Nemotron-3.5-Lightning` | Nemotron 3.5 Lightning 30B A3B | 262144 | 262144 | text | yes | yes | 0.06 | 0.16 | 2026-08-11 |
| `nvidia/NVIDIA-Nemotron-3.5-Super-VL` | Nemotron 3.5 Super VL 120B A12B | 262144 | 8192 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-10-15 |
| `nvidia/NVIDIA-Nemotron-3-Super-120B-A12B` | Nemotron 3 Super 120B A12B | 262144 | 262144 | text | yes | yes | 0.075 | 0.4 | 2026-03-11 |
| `microsoft/phi-4` | Phi-4 | 16384 | 16384 | text | no | no | 0.07 | 0.14 | 2024-12-12 |
| `RadixArk/DaisyRose-27B` | DaisyRose-27B | 262144 | 262144 | text, image | yes | yes | 0.15 | 1.875 | 2026-11-18 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 16384 | text | yes | yes | 0.03 | 0.14 | 2025-08-05 |
| `openai/gpt-oss-120b-Ultra` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.2 | 0.95 | 2025-08-05 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.037 | 0.17 | 2025-08-05 |
| `mistralai/Mistral-Small-24B-Instruct-2501` | Mistral Small 3 | 32768 | 16384 | text | no | no | 0.05 | 0.08 | 2025-01-30 |
| `mistralai/Mistral-Nemo-Instruct-2407` | Mistral Nemo | 131072 | 128000 | text | yes | no | 0.029 | 0.03 | 2024-07-18 |
| `mistralai/Mistral-Small-3.2-24B-Instruct-2506` | Mistral Small 3.2 24B | 128000 | 16384 | image, text | yes | no | 0.075 | 0.2 | 2025-06-20 |
| `ByteDance/Seed-2.0-code` | Seed 2.0 Code | 256000 | 131072 | text, image | yes | yes | 0.5 | 3 | 2026-02-14 |
| `ByteDance/Seed-2.0-pro` | Seed 2.0 Pro | 256000 | 128000 | text, image | yes | yes | 0.5 | 3 | 2026-02-14 |
| `MiniMaxAI/MiniMax-M3` | MiniMax-M3 | 524288 | 524288 | text, image, video | yes | yes | 0.28 | 1.1 | 2026-06-01 |
| `ibm-granite/granite-4.2-8b` | Granite 4.2 8B | 131072 | 117964 | text | yes | yes | 0.06 | 0.25 | 2026-08-25 |
| `XiaomiMiMo/MiMo-V2.6-Flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `XiaomiMiMo/MiMo-V2.6-Pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.387 | 0.783 | 2026-09-22 |
| `Sao10K/L3.1-70B-Euryale-v2.2` | Llama 3.1 Euryale 70B v2.2 | 131072 | 16384 | text | yes | no | 0.85 | 0.85 | 2024-08-28 |
| `Sao10K/L3-8B-Lunaris-v1-Turbo` | Llama 3 8B Lunaris | 8192 | 7372 | text | no | no | 0.04 | 0.05 | 2024-08-13 |
| `tencent/Hy4-flash` | Hy4 flash | 1048576 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `tencent/Hy4` | Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `Qwen/Qwen3-235B-A22B-Instruct-2507` | Qwen3 235B-A22B Instruct 2507 | 262144 | 16384 | text | yes | no | 0.09 | 0.55 | 2025-07-21 |
| `Qwen/Qwen3-14B` | Qwen3 14B | 40960 | 32768 | text | yes | yes | 0.12 | 0.24 | 2025-04-28 |
| `Qwen/Qwen3.8-Max` | Qwen3.8 Max | 256000 | 131072 | text, image, video, pdf | yes | no | 1.65 | 4.951 | 2026-08-03 |
| `Qwen/Qwen3.8-27B` | Qwen3.8 27B | 262144 | 131072 | text, image, video | yes | yes | 0.15 | 1.875 | 2026-08-14 |
| `Qwen/Qwen2.5-72B-Instruct` | Qwen2.5 72B Instruct | 32768 | 8192 | text | yes | no | 0.36 | 0.4 | 2024-09-19 |
| `Qwen/Qwen3-VL-235B-A22B-Instruct` | Qwen3 VL 235B A22B Instruct | 262144 | 32768 | text, image | yes | no | 0.2 | 0.88 | 2025-09-23 |
| `Qwen/Qwen3.8-Flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | no | 0.113 | 0.382 | 2026-08-26 |
| `Qwen/Qwen3-VL-30B-A3B-Instruct` | Qwen3 VL 30B A3B Instruct | 262144 | 32768 | text, image | yes | no | 0.15 | 0.6 | 2025-10-04 |
| `Qwen/Qwen3.5-35B-A3B` | Qwen 3.5 35B A3B | 262144 | 81920 | text, image, video | yes | yes | 0.14 | 1 | 2026-02-23 |
| `Qwen/Qwen3.5-9B` | Qwen3.5 9B | 262144 | 65536 | text, image, video | yes | yes | 0.1 | 0.15 | 2026-02-23 |
| `Qwen/Qwen3.6-35B-A3B` | Qwen3.6 35B A3B | 262144 | 81920 | text, image, video | yes | yes | 0.1 | 0.95 | 2026-04-17 |
| `Qwen/Qwen3-Coder-480B-A35B-Instruct-Turbo` | Qwen3 Coder 480B A35B Instruct Turbo | 262144 | 66536 | text | yes | no | 0.3 | 1 | 2025-07-22 |
| `Qwen/Qwen3.5-27B` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.26 | 2.6 | 2026-02-23 |
| `Qwen/Qwen3-32B` | Qwen3 32B | 40960 | 16384 | text | yes | yes | 0.08 | 0.28 | 2025-04-28 |
| `Qwen/Qwen3.6-27B` | Qwen3.6 27B | 262144 | 65536 | text, image, video | yes | yes | 0.32 | 3.2 | 2026-04-22 |
| `Qwen/Qwen3.7-Max` | Qwen3.7 Max | 256000 | 131072 | text | yes | no | 2.5 | 7.5 | 2026-05-21 |
| `Qwen/Qwen4-Max` | Qwen4 Max | 1000000 | 262144 | text, image, video | yes | yes | 1.413 | 4.24 | 2026-11-16 |
| `Qwen/Qwen3.5-397B-A17B` | Qwen 3.5 397B A17B | 262144 | 81920 | text, image, video | yes | yes | 0.45 | 3 | 2026-02-15 |
| `Qwen/Qwen3-30B-A3B` | Qwen3 30B A3B | 40960 | 16384 | text | yes | yes | 0.12 | 0.5 | 2025-04-28 |
| `Qwen/Qwen3-Next-80B-A3B-Instruct` | Qwen3-Next 80B-A3B Instruct | 262144 | 32768 | text | yes | no | 0.09 | 1.1 | 2025-09 |
| `meta-models/Muse-Glimmer-30B` | Muse Glimmer 30B | 131072 | 131072 | text, image | yes | yes | 0.3 | 1.2 | 2026-08-10 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |
| `thinkingmachines/Inkling-Small` | Inkling Small | 524288 | 524288 | text, image, audio | yes | yes | 0.45 | 1.2 | 2026-07-30 |
| `thinkingmachines/Inkling-2-Small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.285 | 0.95 | 2026-11-05 |
| `thinkingmachines/Inkling-2-Mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.075 | 0.3 | 2026-11-20 |
| `meta-llama/Llama-3.3-70B-Instruct` | meta-llama/Llama-3.3-70B-Instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `DEEPINFRA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.deepinfra.com/v1/openai`; `DEEPINFRA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
