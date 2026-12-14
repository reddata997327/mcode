# Alibaba Qwen (DashScope)

- **id** `alibaba`
- **kind** `openai` — `POST https://dashscope-intl.aliyuncs.com/compatible-mode/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://dashscope-intl.aliyuncs.com/compatible-mode/v1`
- **base override** `ALIBABA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `DASHSCOPE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 48 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1000000 | 393216 | text | yes | yes | 0.44 | 1.32 | 2026-07-31 |
| `qwen3.6-27b` | Qwen3.6 27B | 262144 | 65536 | text, image, video | yes | yes | 0.6 | 3.6 | 2026-04-22 |
| `qwen3-asr-flash` | Qwen3-ASR Flash | 53248 | 4096 | audio | no | no | - | - | 2025-09-08 |
| `qwen3.5-397b-a17b` | Qwen3.5 397B-A17B | 262144 | 65536 | text, image, video | yes | yes | 0.6 | 3.6 | 2026-02-15 |
| `qwen3.7-plus` | Qwen3.7 Plus | 1000000 | 131072 | text, image, video | yes | yes | 0.4 | 1.6 | 2026-06-02 |
| `qwen3.5-omni-plus` | Qwen3.5 Omni Plus | 262144 | 65536 | text, image, audio, video | yes | no | 1.4 | 8.3 | 2026-03-30 |
| `qwen4-max` | Qwen4 Max | 1000000 | 262144 | text, image, video, pdf | yes | yes | 1.5 | 4.5 | 2026-11-16 |
| `qwen3.5-omni-flash` | Qwen3.5 Omni Flash | 262144 | 65536 | text, image, audio, video | yes | no | 0.4 | 2.2 | 2026-03-30 |
| `qwen-mt-flash` | Qwen-MT Flash | 16384 | 8192 | text | no | no | 0.16 | 0.49 | 2025-11-11 |
| `qwen3-omni-flash` | Qwen3-Omni Flash | 65536 | 16384 | text, image, audio, video | yes | yes | 0.43 | 1.66 | 2025-09-15 |
| `qwen3-vl-plus` | Qwen3-VL Plus | 262144 | 32768 | text, image, video | yes | yes | 0.2 | 1.6 | 2025-09-23 |
| `qwen3.5-plus` | Qwen3.5 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.4 | 2.4 | 2026-02-16 |
| `glm-5.3-prime` | GLM-5.3 Prime | 1000000 | 131072 | text | yes | yes | 2.8 | 8.8 | 2026-08-14 |
| `qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.25 | 2 | 2026-02-23 |
| `qwen3.7-max` | Qwen3.7 Max | 1000000 | 131072 | text | yes | yes | 2.5 | 7.5 | 2026-05-21 |
| `qwen3.6-plus` | Qwen3.6 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.5 | 3 | 2026-04-02 |
| `qwen4-35b-a3b` | Qwen4 35B-A3B | 1000000 | 262144 | text, image, video | yes | yes | 0.06 | 0.36 | 2026-12-04 |
| `qwen3.8-omni-flash` | Qwen3.8 Omni Flash | 1000000 | 131072 | text, image, audio, video | yes | yes | 0.15 | 0.47 | 2026-09-17 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `qwen-mt-plus` | Qwen-MT Plus | 16384 | 8192 | text | no | no | 2.46 | 7.37 | 2025-01 |
| `qwen-mt-lite` | Qwen-MT Lite | 16384 | 8192 | text | no | no | 0.12 | 0.36 | 2025-11-19 |
| `qwen3.5-27b` | Qwen3.5 27B | 262144 | 65536 | text, image, video | yes | yes | 0.3 | 2.4 | 2026-02-23 |
| `qwen3-vl-30b-a3b` | Qwen3-VL 30B-A3B | 131072 | 32768 | text, image | yes | yes | 0.2 | 0.8 | 2025-04 |
| `qwen-plus-character` | Qwen Plus Character | 131072 | 32768 | text | no | no | 0.5 | 1.4 | 2026-01-30 |
| `qwen3.5-122b-a10b` | Qwen3.5 122B-A10B | 262144 | 65536 | text, image, video | yes | yes | 0.4 | 3.2 | 2026-02-23 |
| `qwen-flash` | Qwen Flash | 1000000 | 32768 | text | yes | yes | 0.05 | 0.4 | 2025-07-28 |
| `kimi-k3.1-pro-prime` | Kimi K3.1 Pro Prime | 1048576 | 1048576 | text, image | yes | yes | 4 | 20 | 2026-10-23 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `glm-5.2` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `qwen3.8-max` | Qwen3.8 Max | 1000000 | 131072 | text, image, video, pdf | yes | yes | 2 | 6 | 2026-08-03 |
| `qwen3.5-flash` | Qwen3.5 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.1 | 0.4 | 2026-02-23 |
| `qwen3.6-flash` | Qwen3.6 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.25 | 1.5 | 2026-04-27 |
| `qwen3.7-flash` | Qwen3.7 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.03 | 0.13 | 2026-07-15 |
| `qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `glm-5.4` | GLM-5.4 | 1048576 | 131072 | text, image | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `qwen-max` | Qwen Max | 32768 | 8192 | text | yes | no | 1.6 | 6.4 | 2024-04-03 |
| `qwen-plus` | Qwen Plus | 1000000 | 32768 | text | yes | yes | 0.4 | 1.2 | 2024-01-25 |
| `qwen3-coder-flash` | Qwen3 Coder Flash | 1000000 | 65536 | text | yes | no | 0.3 | 1.5 | 2025-07-28 |
| `qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.375 | 2.25 | 2026-04-17 |
| `qwen-plus-character-ja` | Qwen Plus Character (Japanese) | 8192 | 512 | text | no | no | 0.5 | 1.4 | 2024-01 |
| `qwen-flash-character` | Qwen Flash Character | 32768 | 32768 | text | no | no | 0.05 | 0.4 | 2026-01-13 |
| `ZHIPU/GLM-5.3` | GLM-5.3 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `ZHIPU/GLM-5.2` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `mindlab/macaron-v1.1-coding-venti` | Macaron V1.1 Coding Venti | 1048576 | 131072 | text, image | yes | yes | 1.19 | 3.74 | 2026-09-22 |
| `mindlab/macaron-v1.1-venti-pro` | Macaron V1.1 Venti Pro | 1048576 | 131072 | text, image | yes | yes | 2 | 10 | 2026-09-22 |
| `mindlab/macaron-v1-tall` | Macaron V1 Tall | 262144 | 65536 | text | yes | yes | 0.45 | 2.6 | 2026-07-21 |
| `mindlab/macaron-v1.1-venti` | Macaron V1.1 Venti | 1048576 | 131072 | text | yes | yes | 1.19 | 3.74 | 2026-09-22 |
| `kimi/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image | yes | yes | 3 | 15 | 2026-07-16 |

## Requirements

- A key from the provider's console, exported as `DASHSCOPE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://dashscope-intl.aliyuncs.com/compatible-mode/v1`; `ALIBABA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
