# Alibaba Qwen (CN)

- **id** `dashscope-cn`
- **kind** `openai` — `POST https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://dashscope.aliyuncs.com/compatible-mode/v1`
- **base override** `DASHSCOPE_CN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `DASHSCOPE_CN_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 65 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1000000 | 384000 | text | yes | yes | 0.449149 | 1.34745 | 2026-07-31 |
| `qwen3.6-27b` | Qwen3.6 27B | 262144 | 65536 | text, image, video | yes | yes | 0.449149 | 2.69489 | 2026-04-22 |
| `qwen-long` | Qwen Long | 10000000 | 8192 | text | no | no | 0.072 | 0.287 | 2025-01-25 |
| `qwen3-asr-flash` | Qwen3-ASR Flash | 53248 | 4096 | audio | no | no | - | - | 2025-09-08 |
| `qwen3.5-397b-a17b` | Qwen3.5 397B-A17B | 262144 | 65536 | text, image, video | yes | yes | 0.172 | 1.032 | 2026-02-15 |
| `glm-5.1` | GLM-5.1 | 202745 | 131072 | text | yes | yes | 0.825 | 3.301 | 2026-04-07 |
| `qwen3.7-plus` | Qwen3.7 Plus | 1000000 | 131072 | text, image, video | yes | yes | 0.2208 | 0.8808 | 2026-06-02 |
| `qwen4-max` | Qwen4 Max | 1000000 | 262144 | text, image, video, pdf | yes | yes | 1.49716 | 4.49149 | 2026-11-16 |
| `qwen3-omni-flash` | Qwen3-Omni Flash | 65536 | 16384 | text, image, audio, video | yes | yes | 0.258 | 0.989 | 2025-09-15 |
| `qwen-deep-research` | Qwen Deep Research | 1000000 | 32768 | text | yes | no | 7.742 | 23.367 | 2024-01 |
| `qwen3-vl-plus` | Qwen3-VL Plus | 262144 | 32768 | text, image, video | yes | yes | 0.143353 | 1.43352 | 2025-09-23 |
| `qwen3.5-plus` | Qwen3.5 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.115 | 0.688 | 2026-02-16 |
| `glm-5` | GLM-5 | 202752 | 16384 | text | yes | yes | 0.573 | 2.58 | 2026-02-12 |
| `glm-5.3-prime` | GLM-5.3 Prime | 1000000 | 131072 | text | yes | yes | 2.39546 | 8.38411 | 2026-08-14 |
| `qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.059887 | 0.479092 | 2026-02-23 |
| `qwen3.7-max` | Qwen3.7 Max | 1000000 | 131072 | text | yes | yes | 1.65 | 4.951 | 2026-05-21 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 1.65 | 3.301 | 2026-04-24 |
| `qwen3.6-plus` | Qwen3.6 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.276 | 1.651 | 2026-04-02 |
| `MiniMax-M2.5` | MiniMax-M2.5 | 204800 | 32768 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `qwen4-35b-a3b` | Qwen4 35B-A3B | 1000000 | 262144 | text, image, video | yes | yes | 0.059939 | 0.359633 | 2026-12-04 |
| `qwen3.8-omni-flash` | Qwen3.8 Omni Flash | 1000000 | 131072 | text, image, audio, video | yes | yes | 0.113 | 0.382 | 2026-09-17 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 2.827 | 14.133 | 2026-07-16 |
| `qwen-mt-plus` | Qwen MT Plus | 16384 | 8192 | text | no | no | 0.259 | 0.775 | 2025-07-24 |
| `qwen3.5-27b` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.08983 | 0.718638 | 2026-02-23 |
| `tongyi-intent-detect-v3` | Tongyi Intent Detect V3 | 8192 | 1024 | text | no | no | 0.058 | 0.144 | 2024-01 |
| `glm-5.3` | GLM-5.3 | 1000000 | 131072 | text | yes | yes | 1.1 | 3.851 | 2026-08-14 |
| `kimi-k2.5` | Kimi K2.5 | 262144 | 98304 | text, image, video | yes | yes | 0.574 | 3.011 | 2026-01-27 |
| `qwen-plus-character` | Qwen Plus Character | 32768 | 4096 | text | no | no | 0.115 | 0.287 | 2024-01 |
| `qwen3.5-122b-a10b` | Qwen3.5 122B-A10B | 262144 | 65536 | text, image, video | yes | yes | 0.119773 | 0.958184 | 2026-02-23 |
| `qwen-flash` | Qwen Flash | 1000000 | 32768 | text | yes | yes | 0.022 | 0.216 | 2025-07-28 |
| `kimi-k3.1-pro-prime` | Kimi K3.1 Pro Prime | 1048576 | 1048576 | text, image | yes | yes | 3.89262 | 20.3614 | 2026-10-23 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 1.94631 | 10.1807 | 2026-10-23 |
| `glm-5.2` | GLM-5.2 | 1000000 | 128000 | text | yes | yes | 1.1 | 3.851 | 2026-06-13 |
| `qwen3.8-max` | Qwen3.8 Max | 1000000 | 131072 | text, image, video, pdf | yes | yes | 1.77744 | 5.33231 | 2026-08-03 |
| `qwen3.5-flash` | Qwen3.5 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.029 | 0.287 | 2026-02-23 |
| `qwen3.6-flash` | Qwen3.6 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.165 | 0.99 | 2026-04-27 |
| `qwen3.7-flash` | Qwen3.7 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.02962 | 0.1185 | 2026-07-15 |
| `qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.11875 | 0.40073 | 2026-08-26 |
| `qwen-max` | Qwen Max | 32768 | 8192 | text | yes | no | 0.345 | 1.377 | 2024-04-03 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 16384 | text, image, video | yes | yes | 0.929 | 3.858 | 2026-04-20 |
| `qwen-plus` | Qwen Plus | 1000000 | 32768 | text | yes | yes | 0.115 | 0.287 | 2024-01-25 |
| `qwen-doc-turbo` | Qwen Doc Turbo | 131072 | 8192 | text | yes | no | 0.087 | 0.144 | 2024-01 |
| `qwen3-coder-flash` | Qwen3 Coder Flash | 1000000 | 65536 | text | yes | no | 0.144 | 0.574 | 2025-07-28 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1000000 | 384000 | text, image | yes | yes | 0.29754 | 1.19015 | 2026-09-10 |
| `qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.269489 | 1.61694 | 2026-04-17 |
| `ZHIPU/GLM-5.3-FlashX` | GLM-5.3-FlashX | 1048576 | 131072 | text, image, video | yes | yes | 0.299373 | 1.04781 | 2026-09-18 |
| `ZHIPU/GLM-5.3-Flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video, pdf | yes | yes | 0.11985 | 0.419476 | 2026-08-26 |
| `ZHIPU/GLM-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.19749 | 4.19122 | 2026-08-14 |
| `ZHIPU/GLM-5.4` | GLM-5.4 | 1048576 | 131072 | text, image, video, pdf | yes | yes | 1.19877 | 4.19571 | 2026-11-23 |
| `xiaomi/mimo-v2.6-pro-ultraspeed` | MiMo-V2.6-Pro-UltraSpeed | 1048576 | 131072 | text, image, audio, video | yes | yes | 4.49439 | 8.98878 | 2026-09-22 |
| `stepfun/step-3.7-flash` | Step 3.7 Flash | 262144 | 262144 | text, image, video | yes | yes | 0.202247 | 1.21348 | 2026-05-29 |
| `stepfun/step-5` | Step 5 | 1048576 | 65536 | text, image, video | yes | yes | 1.04781 | 2.99373 | 2026-12-01 |
| `antdigital/Ling-3.1-flash` | Ling 3.1 Flash | 1048576 | 262144 | text | yes | yes | 0.075031 | 0.225093 | 2026-09-29 |
| `siliconflow/deepseek-v3.1-terminus` | siliconflow/deepseek-v3.1-terminus | 163840 | 65536 | text | yes | yes | 0.27 | 1 | 2025-09-22 |
| `siliconflow/deepseek-v3.2` | siliconflow/deepseek-v3.2 | 163840 | 65536 | text | yes | yes | 0.27 | 0.42 | 2025-12-01 |
| `siliconflow/deepseek-v3-0324` | siliconflow/deepseek-v3-0324 | 163840 | 163840 | text | yes | no | 0.25 | 1 | 2025-03-24 |
| `siliconflow/deepseek-r1-0528` | siliconflow/deepseek-r1-0528 | 163840 | 32768 | text | yes | yes | 0.5 | 2.18 | 2025-05-28 |
| `MiniMax/MiniMax-M2.7` | MiniMax-M2.7 | 204800 | 131072 | text | yes | yes | 0.31513 | 1.26052 | 2026-03-18 |
| `MiniMax/MiniMax-M3` | MiniMax-M3 | 1048576 | 524288 | text, image, video | yes | yes | 0.314607 | 1.25843 | 2026-06-01 |
| `MiniMax/MiniMax-M4` | MiniMax-M4 | 1048576 | 262144 | text, image | yes | yes | 0.748432 | 2.99373 | 2026-12-03 |
| `MiniMax/MiniMax-M2.1` | MiniMax-M2.1 | 204800 | 131072 | text | yes | yes | 0.314607 | 1.25843 | 2025-12-23 |
| `MiniMax/MiniMax-M3.1-Flash` | MiniMax-M3.1-Flash | 1000000 | 524288 | text, image, video | yes | yes | 0.149813 | 0.599252 | 2026-10-19 |
| `kimi/kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image | yes | yes | 3.89514 | 20.3746 | 2026-10-23 |
| `kimi/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 2.99373 | 14.9686 | 2026-07-16 |
| `kimi/kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 1.94592 | 10.1787 | 2026-10-23 |

## Requirements

- A key from the provider's console, exported as `DASHSCOPE_CN_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://dashscope.aliyuncs.com/compatible-mode/v1`; `DASHSCOPE_CN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
