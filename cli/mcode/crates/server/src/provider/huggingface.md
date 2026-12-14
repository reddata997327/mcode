# Hugging Face

- **id** `huggingface`
- **kind** `openai` — `POST https://router.huggingface.co/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://router.huggingface.co/v1`
- **base override** `HUGGINGFACE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `HF_TOKEN`, `HUGGINGFACE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 103 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `meta-llama/Llama-3.2-3B-Instruct` | Llama 3.2 3B Instruct | 131072 | 131072 | text | yes | no | 0.05 | 0.33 | 2024-09-25 |
| `meta-llama/Llama-4-Scout-17B-16E-Instruct` | Llama 4 Scout 17B Instruct | 327680 | 16384 | text, image | yes | no | 0.1 | 0.3 | 2025-04-05 |
| `meta-llama/Llama-4-Maverick-17B-128E-Instruct` | Llama 4 Maverick 17B Instruct | 524288 | 16384 | text, image | yes | no | 0.35 | 1 | 2025-04-05 |
| `meta-llama/Llama-3.3-70B-Instruct` | Llama-3.3-70B-Instruct | 131072 | 128000 | text | yes | no | 0.1 | 0.32 | 2024-12-06 |
| `meta-llama/Llama-3.1-8B-Instruct` | Llama-3.1-8B-Instruct | 131072 | 4096 | text | yes | no | 0.02 | 0.04 | 2024-07-23 |
| `meta-llama/Llama-3.1-70B-Instruct` | Llama-3.1-70B-Instruct | 131072 | 4096 | text | yes | no | 0.72 | 0.72 | 2024-07-23 |
| `RekaAI/reka-edge-2603` | Reka Edge | 16384 | 14745 | text, image | yes | no | 0.1 | 0.1 | 2026-03-11 |
| `NousResearch/Hermes-4-405B` | Hermes 4 405B | 131072 | 117964 | text | no | yes | 1 | 3 | 2025-08-26 |
| `Amazon-FMR/Ergo` | Ergo 1.0 | 1048576 | 131072 | text | yes | yes | 0.8 | 2.5 | 2026-12-01 |
| `inclusionAI/Ling-3.0-flash-VL` | Ling 3.0 Flash VL | 131072 | 32768 | text, image | yes | yes | 0.06 | 0.18 | 2026-09-10 |
| `inclusionAI/Ling-3.0-flash` | Ling 3.0 Flash | 131072 | 32768 | text | yes | yes | 0.06 | 0.18 | 2026-07-23 |
| `inclusionAI/LingSante-3.1-air-VL` | LingSante 3.1 Air VL | 131072 | 32768 | text, image | yes | yes | 0.06 | 0.18 | 2026-11-19 |
| `anthracite-org/magnum-v4-72b` | Magnum v4 72B | 32768 | 4096 | text | no | no | 2.5 | 5 | 2024-10-22 |
| `moonshotai/Kimi-K2.7-Code` | Kimi K2.7 Code | 262144 | 262144 | text, image | yes | yes | 0.6 | 3 | 2026-06-12 |
| `moonshotai/Kimi-K3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 0.276 | 9.6 | 2026-07-16 |
| `moonshotai/Kimi-K3.1-Pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 0.253 | 8.1 | 2026-10-23 |
| `moonshotai/Kimi-K2.5` | Kimi-K2.5 | 262144 | 262144 | text, image, video | yes | yes | 0.6 | 3 | 2026-01-27 |
| `moonshotai/Kimi-K2.6` | Kimi-K2.6 | 262144 | 262144 | text, image | yes | yes | 0.57 | 2.4 | 2026-04-20 |
| `deepseek-ai/DeepSeek-V4-Flash-Vision-Exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 384000 | text, image | yes | yes | 0.2156 | 0.6468 | 2026-08-21 |
| `deepseek-ai/DeepSeek-V4-Flash` | DeepSeek V4 Flash | 1048576 | 384000 | text | yes | yes | 0.09 | 0.18 | 2026-04-24 |
| `deepseek-ai/DeepSeek-R1-0528` | DeepSeek-R1-0528 | 163840 | 32768 | text | yes | yes | 0.5 | 2.15 | 2025-05-28 |
| `deepseek-ai/DeepSeek-V4-Flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 384000 | text | yes | yes | 0.06 | 0.18 | 2026-07-31 |
| `deepseek-ai/DeepSeek-V3` | DeepSeek-V3 | 163840 | 8192 | text | yes | no | 0.32 | 0.89 | 2024-12-26 |
| `deepseek-ai/DeepSeek-V3.1` | DeepSeek-V3.1 | 163840 | 8192 | text | yes | yes | 0.25 | 0.95 | 2025-08-21 |
| `deepseek-ai/DeepSeek-V4-Pro` | DeepSeek V4 Pro | 1048576 | 393216 | text | yes | yes | 0.89 | 1.5069 | 2026-04-24 |
| `deepseek-ai/DeepSeek-V4.1-Flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.0503 | 0.48 | 2026-09-10 |
| `deepseek-ai/DeepSeek-V4-Pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 384000 | text | yes | yes | 1.3 | 2.6 | 2026-08-13 |
| `deepseek-ai/DeepSeek-V3.2` | DeepSeek-V3.2 | 163840 | 65536 | text | yes | yes | 0.26 | 0.38 | 2025-12-01 |
| `deepseek-ai/DeepSeek-V4.1-Flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.051 | 0.25 | 2026-10-17 |
| `LiquidAI/LFM2.5-24B-A2B` | LFM2.5-24B-A2B | 128000 | 128000 | text | yes | yes | 0.05 | 0.7 | 2026-10-13 |
| `LiquidAI/LFM3-1.7B` | LFM3-1.7B | 262144 | 8192 | text | yes | yes | 0.08 | 0.2 | 2026-10-27 |
| `google/gemma-2-27b-it` | Gemma 2 27B | 8192 | 2048 | text | no | no | 0.65 | 0.65 | 2024-07-13 |
| `google/gemma-3-12b-it` | Gemma 3 12B IT | 131072 | 131072 | text, image | yes | no | 0.05 | 0.15 | 2025-03-12 |
| `google/gemma-3-27b-it` | Gemma 3 27B IT | 131072 | 131072 | text, image | yes | no | 0.08 | 0.16 | 2025-03-12 |
| `google/gemma-3-4b-it` | Gemma 3 4B IT | 131072 | 131072 | text, image | yes | no | 0.04 | 0.05 | 2025-03-12 |
| `google/gemma-4-26B-A4B-it` | Gemma 4 26B A4B IT | 262144 | 32768 | text, image | yes | yes | 0.0675 | 0.225 | 2026-04-02 |
| `google/gemma-4-31B-it` | Gemma 4 31B IT | 262144 | 32768 | text, image | yes | yes | 0.34 | 0.1 | 2026-04-02 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image | yes | yes | 0.0356 | 0.0815 | 2026-08-26 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 0.0698 | 1.32 | 2026-08-14 |
| `zai-org/GLM-4.7-Flash` | GLM-4.7-Flash | 131072 | 128000 | text | yes | yes | 0.0605 | 0.4 | 2026-01-19 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 0.5625 | 1.8 | 2026-06-13 |
| `zai-org/GLM-5` | GLM-5 | 202752 | 131072 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `zai-org/GLM-4.7` | GLM-4.7 | 202752 | 131072 | text | yes | yes | 0.4 | 1.75 | 2025-12-22 |
| `zai-org/GLM-4.6` | GLM-4.6 | 202752 | 131072 | text | yes | yes | 0.43 | 1.75 | 2025-09-30 |
| `reflection/Beam-1.0-501B-A23B` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | 0.25 | 1 | 2026-10-05 |
| `nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16` | Nemotron 3 Ultra 550B A55B | 262144 | 128000 | text | yes | yes | 0.5 | 2.15 | 2026-06-04 |
| `nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B-BF16` | Nemotron 3 Nano 30B A3B | 262144 | 262144 | text | yes | yes | 0.06 | 0.24 | 2025-12-15 |
| `nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-FP8` | Nemotron 3 Super 120B A12B | 262144 | 262144 | text | yes | yes | 0.075 | 0.4 | 2026-03-11 |
| `nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-BF16` | Nemotron 3.5 Lightning 30B A3B | 262144 | 262144 | text | yes | yes | 0.06 | 0.16 | 2026-08-11 |
| `nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B-BF16` | Nemotron 3.5 Super VL 120B A12B | 1048576 | 8192 | text, image | yes | yes | 0.1 | 0.4 | 2026-10-15 |
| `CohereLabs/command-a-plus-05-2026-bf16` | Command A Plus | 192000 | 64000 | text, image | yes | yes | 0.3 | 1.5 | 2026-05-20 |
| `Gryphe/MythoMax-L2-13b` | MythoMax L2 13B | 4096 | 3200 | text | no | no | 0.08 | 0.11 | 2023-08-10 |
| `microsoft/phi-4` | Phi-4 | 16384 | 16384 | text | no | no | 0.07 | 0.14 | 2024-12-12 |
| `RadixArk/DaisyRose-27B` | DaisyRose-27B | 262144 | 262144 | text, image | yes | yes | 0.15 | 1.875 | 2026-11-18 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 131072 | text | yes | yes | 0.018 | 0.09 | 2025-08-05 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.03 | 0.15 | 2025-08-05 |
| `mistralai/Mistral-Large-4-1T-A52B` | Mistral Large 4 | 1048576 | 262144 | text, image | yes | yes | 0.7 | 2.1 | 2026-10-05 |
| `MiniMaxAI/MiniMax-M2.5` | MiniMax-M2.5 | 65536 | 65536 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `MiniMaxAI/MiniMax-M2.7` | MiniMax-M2.7 | 196608 | 131072 | text | yes | yes | 0.6 | 1.8 | 2026-03-18 |
| `MiniMaxAI/MiniMax-M3` | MiniMax-M3 | 1048576 | 524288 | text, image | yes | yes | 0.23 | 0.96 | 2026-06-01 |
| `MiniMaxAI/MiniMax-M3.1-Flash` | MiniMax-M3.1-Flash | 1048576 | 524288 | text, image | yes | yes | 0.135 | 0.54 | 2026-10-19 |
| `ibm-granite/granite-4.2-8b` | Granite 4.2 8B | 131072 | 117964 | text | yes | yes | 0.06 | 0.15 | 2026-08-25 |
| `dphn/Dolphin-Mistral-24B-Venice-Edition` | Uncensored | 128000 | 8192 | text | no | no | 0.2 | 0.9 | 2025-07-09 |
| `ByteDance-Seed/UI-TARS-1.5-7B` | UI-TARS 1.5 7B | 128000 | 128000 | text, image | no | no | 0.1 | 0.2 | 2025-04-16 |
| `XiaomiMiMo/MiMo-V2.6-Pro-RL` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image | yes | yes | 0.387 | 0.783 | 2026-09-22 |
| `XiaomiMiMo/MiMo-V2.6-Flash-MOPD` | MiMo-V2.6-Flash-MOPD | 1048576 | 131072 | text | yes | yes | 0.25 | 0.5 | 2026-09-27 |
| `XiaomiMiMo/MiMo-V2.6-Flash-RL` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `Sao10K/L3-8B-Lunaris-v1` | Llama 3 8B Lunaris | 8192 | 7372 | text | no | no | 0.04 | 0.05 | 2024-08-13 |
| `tencent/Hy4-flash` | Hy4 flash | 1048576 | 65536 | text, image | yes | yes | 0.05 | 0.2 | 2026-11-16 |
| `tencent/Hy4` | Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `Qwen/Qwen3-235B-A22B-Instruct-2507` | Qwen3 235B-A22B Instruct 2507 | 262144 | 16384 | text | yes | no | 0.09 | 0.55 | 2025-07-21 |
| `Qwen/Qwen3-Coder-Next` | Qwen3-Coder-Next | 262144 | 65536 | text | yes | no | 0.12 | 0.8 | 2026-02-03 |
| `Qwen/Qwen3.8-2.4T-A95B` | Qwen3.8 2.4T A95B | 1000000 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `Qwen/Qwen3-14B` | Qwen3 14B | 40960 | 32768 | text | yes | yes | 0.12 | 0.24 | 2025-04-28 |
| `Qwen/Qwen3.8-27B` | Qwen3.8 27B | 1000000 | 131072 | text, image | yes | yes | 0.04 | 1.35 | 2026-08-14 |
| `Qwen/Qwen4-35B-A3B` | Qwen4 35B-A3B | 1048576 | 262144 | text, image | yes | yes | 0.04 | 0.3 | 2026-12-04 |
| `Qwen/Qwen2.5-72B-Instruct` | Qwen2.5 72B Instruct | 32768 | 8192 | text | yes | no | 0.36 | 0.4 | 2024-09-19 |
| `Qwen/Qwen3-VL-235B-A22B-Instruct` | Qwen3 VL 235B A22B Instruct | 262144 | 32768 | text, image | yes | no | 0.2 | 0.88 | 2025-09-23 |
| `Qwen/Qwen3-Coder-480B-A35B-Instruct` | Qwen3-Coder 480B-A35B Instruct | 262144 | 65536 | text | yes | no | 0.3 | 1 | 2025-07-22 |
| `Qwen/Qwen3-VL-30B-A3B-Instruct` | Qwen3 VL 30B A3B Instruct | 262144 | 32768 | text, image | yes | no | 0.15 | 0.6 | 2025-10-04 |
| `Qwen/Qwen3.5-35B-A3B` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image | yes | yes | 0.14 | 1 | 2026-02-23 |
| `Qwen/Qwen3-Coder-30B-A3B-Instruct` | Qwen3-Coder 30B-A3B Instruct | 262144 | 65536 | text | yes | no | 0.15 | 0.6 | 2025-07-31 |
| `Qwen/Qwen3.5-9B` | Qwen3.5 9B | 262144 | 65536 | text, image | yes | yes | 0.085 | 0.125 | 2026-02-23 |
| `Qwen/Qwen3.6-35B-A3B` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image | yes | yes | 0.1 | 0.89 | 2026-04-17 |
| `Qwen/Qwen3.5-27B` | Qwen3.5 27B | 262144 | 65536 | text, image | yes | yes | 0.26 | 2.6 | 2026-02-23 |
| `Qwen/Qwen3-30B-A3B-Instruct-2507` | Qwen3 30B-A3B Instruct 2507 | 262144 | 16384 | text | yes | no | 0.1 | 0.3 | 2025-07-28 |
| `Qwen/Qwen2.5-VL-72B-Instruct` | Qwen2.5-VL 72B Instruct | 128000 | 8192 | text, image | yes | no | 0.8 | 1 | 2025-01-26 |
| `Qwen/Qwen3-32B` | Qwen3 32B | 40960 | 16384 | text | yes | yes | 0.08 | 0.28 | 2025-04-28 |
| `Qwen/Qwen3.6-27B` | Qwen3.6 27B | 262144 | 65536 | text, image | yes | yes | 0.32 | 3.2 | 2026-04-22 |
| `Qwen/Qwen3-VL-8B-Instruct` | Qwen3 VL 8B Instruct | 262144 | 32768 | text, image | yes | no | 0.25 | 0.75 | 2025-10-15 |
| `Qwen/Qwen3.8-Flash-Next` | Qwen3.8 Flash Next | 262144 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-27 |
| `Qwen/Qwen3.5-397B-A17B` | Qwen3.5-397B-A17B | 262144 | 32768 | text, image | yes | yes | 0.45 | 3 | 2026-02-15 |
| `Qwen/Qwen2.5-Coder-32B-Instruct` | Qwen2.5-Coder-32B-Instruct | 32768 | 8192 | text | yes | no | 0.66 | 1 | 2024-11-12 |
| `Qwen/Qwen3-30B-A3B` | Qwen3 30B A3B | 40960 | 16384 | text | yes | yes | 0.12 | 0.5 | 2025-04-28 |
| `Qwen/Qwen3-Next-80B-A3B-Instruct` | Qwen3-Next-80B-A3B-Instruct | 262144 | 32768 | text | yes | no | 0.09 | 1.1 | 2025-09 |
| `tngtech/DeepSeek-TNG-R1T2-Chimera` | DeepSeek R1T2 Chimera | 131072 | 131072 | text | no | yes | 1 | 2.625 | 2025-07-02 |
| `meta-models/Muse-Spark-Open-816B-A42B` | Muse Spark Open | 1048576 | 131072 | text, image | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `meta-models/Muse-Glimmer-30B` | Muse Glimmer 30B | 131072 | 131072 | text, image | yes | yes | 0.3 | 1.2 | 2026-08-10 |
| `Undi95/ReMM-SLERP-L2-13B` | ReMM SLERP 13B | 6144 | 5529 | text | no | no | 0.3 | 0.5 | 2023-07-22 |
| `thinkingmachines/Inkling` | Inkling | 1048576 | 1048576 | text, image | yes | yes | 1 | 4.05 | 2026-07-15 |
| `thinkingmachines/Inkling-Small` | Inkling Small | 524288 | 524288 | text, image | yes | yes | 0.45 | 1.2 | 2026-07-30 |
| `thinkingmachines/Inkling-2-Small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-05 |
| `thinkingmachines/Inkling-2-Mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.06 | 0.24 | 2026-11-20 |

## Requirements

- A key from the provider's console, exported as `HF_TOKEN` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://router.huggingface.co/v1`; `HUGGINGFACE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
