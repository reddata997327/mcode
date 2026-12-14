# AI/ML API

- **id** `aimlapi`
- **kind** `openai` — `POST https://api.aimlapi.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.aimlapi.com/v1`
- **base override** `AIMLAPI_BASE_URL`
- **models endpoint** `GET /models`
- **key** `AIMLAPI_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 153 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `meta-llama/Llama-3.3-70B-Instruct-Turbo` | Llama 3.3 70B Instruct Turbo | 128000 | 127000 | text | yes | no | 0.76176 | 2.38367 | 2024-12-06 |
| `morph/morph-v3-large` | V3 Large | 262144 | 131072 | text | no | no | 0.9522 | 2.0102 | 2025-07-07 |
| `morph/morph-v3-fast` | V3 Fast | 81920 | 38000 | text | no | no | 0.8464 | 1.2696 | 2025-07-07 |
| `upstage/solar-pro4` | Solar Pro 4 | 524288 | 131072 | text | yes | yes | 0.1587 | 0.6348 | 2026-08-06 |
| `x-ai/grok-4-fast-non-reasoning` | Grok 4 Fast Non-Reasoning | 2000000 | 1999000 | text, image | yes | no | 1.25 | 2.5 | 2025-09-19 |
| `x-ai/grok-4-20-0309-non-reasoning` | Grok 4.20 Non-Reasoning | 2000000 | 1999000 | text, image, pdf | yes | no | 1.25 | 2.5 | 2026-03-09 |
| `anthracite-org/magnum-v4-72b` | Magnum v4 72B | 32000 | 16384 | text | no | no | 3.174 | 5.29 | 2024-10-22 |
| `meta/muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.3225 | 4.4965 | 2026-09-02 |
| `meta/muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.3225 | 4.4965 | 2026-08-05 |
| `meta/muse-spark-1.1` | Muse Spark 1.1 | 1048576 | 131072 | text, image, pdf, video, audio | yes | yes | 1.3225 | 4.4965 | 2026-04-08 |
| `meta/muse-glimmer-30b` | Muse Glimmer 30B | 131072 | 131072 | text, image | yes | yes | 0.3703 | 1.587 | 2026-08-10 |
| `sao10k/l3-lunaris-8b` | Llama 3 8B Lunaris | 8192 | 7372 | text | no | no | 0.0529 | 0.0529 | 2024-08-13 |
| `z-ai/glm-4.5v` | GLM 4.5V | 65536 | 16384 | text, image, video | yes | yes | 0.6348 | 1.9044 | 2025-08-11 |
| `z-ai/glm-5.3-flash` | GLM 5.3 Flash | 1048576 | 131072 | text, image, video, pdf | yes | yes | 0.12 | 0.4 | 2026-08-26 |
| `z-ai/glm-4.7-flash` | GLM 4.7 Flash | 202752 | 16384 | text | yes | yes | 0.13225 | 0.529 | 2026-01-19 |
| `z-ai/glm-5-turbo` | GLM 5 Turbo | 262144 | 131072 | text | yes | yes | 1.2 | 4 | 2026-03-16 |
| `z-ai/glm-4.6v` | GLM 4.6V | 131072 | 32768 | text, image, video | yes | yes | 0.3174 | 0.9522 | 2025-12-08 |
| `z-ai/glm-5v-turbo` | GLM 5V Turbo | 202752 | 131072 | text, image, video, pdf | yes | yes | 1.2 | 4 | 2026-04-01 |
| `xiaomi/mimo-v2.5` | MiMo V2.5 | 1000000 | 128000 | text, image, audio, video | yes | yes | 0.14812 | 0.29624 | 2026-04-22 |
| `gryphe/mythomax-l2-13b` | MythoMax 13B | 4096 | 4096 | text | no | no | 1.98375 | 1.98375 | 2023-08-10 |
| `moonshot/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 0.6 | 15 | 2026-07-16 |
| `google/gemini-3.1-flash-lite-preview` | Gemini 3.1 Flash Lite Preview | 1000000 | 65536 | text, image, video, audio, pdf | yes | yes | 0.2645 | 1.587 | 2026-03-03 |
| `google/gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `google/gemma-4-31b-it` | Gemma 4 31B Instruct | 256000 | 16384 | text, image | yes | yes | 1.04742 | 1.57642 | 2026-04-02 |
| `google/gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `google/gemini-3.1-pro-preview-customtools` | Gemini 3.1 Pro Preview Custom Tools | 1048756 | 65536 | text, image, video, audio, pdf | yes | yes | 2.116 | 12.696 | 2026-02-19 |
| `google/gemma-2-27b-it` | Gemma 2 27B | 8192 | 2048 | text | no | no | 0.6877 | 0.6877 | 2024-07-13 |
| `google/gemma-3-12b-it` | Gemma 3 12B | 131000 | 96000 | text, image | yes | no | 0.0529 | 0.1587 | 2025-03-12 |
| `google/gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1000000 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-flash-latest` | Gemini Flash Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.587 | 9.522 | 2026-08-13 |
| `google/gemma-3-27b-it` | Gemma 3 27B | 128000 | 117964 | text, image | yes | no | 0.1587 | 0.48668 | 2025-03-12 |
| `google/gemma-3-4b-it` | Gemma 3 4B | 131000 | 32768 | text, image | yes | no | 0.0529 | 0.1058 | 2025-03-12 |
| `google/gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-07-21 |
| `google/gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262144 | 128000 | text, image | yes | yes | 0.1587 | 0.6348 | 2026-04-02 |
| `google/gemini-3-8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `mancer/weaver` | Weaver (alpha) | 8000 | 2000 | text | no | no | 0.7935 | 1.058 | 2023-08-02 |
| `amazon/nova-micro-v1` | Nova Micro 1.0 | 128000 | 5120 | text | yes | no | 0.03703 | 0.14812 | 2024-12-05 |
| `amazon/nova-lite-v1` | Nova Lite 1.0 | 300000 | 5120 | text, image | yes | no | 0.06348 | 0.25392 | 2024-12-05 |
| `amazon/nova-pro-v1` | Nova Pro 1.0 | 300000 | 5120 | text, image | yes | no | 0.8464 | 3.3856 | 2024-12-05 |
| `unbiased/pareto` | Pareto | 262144 | 131072 | text, image | yes | no | 2.645 | 7.935 | 2026-09-17 |
| `inference-net/schematron-v2-small` | Schematron V2 Small | 128000 | 4096 | text | no | no | 0.0529 | 0.24334 | 2026-04-16 |
| `inference-net/schematron-v2-turbo` | Schematron V2 Turbo | 128000 | 8192 | text | no | no | 0.03174 | 0.1587 | 2026-04-16 |
| `relace/relace-search` | Search | 256000 | 128000 | text | yes | no | 1.058 | 3.174 | 2025-12-08 |
| `relace/relace-apply-3` | Apply 3 | 256000 | 128000 | text | no | no | 0.8993 | 1.3225 | 2025-09-26 |
| `openai/gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-5.4-nano` | GPT-5.4 Nano | 400000 | 128000 | text, image | yes | yes | 0.2116 | 1.3225 | 2026-03-17 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131000 | 117964 | text | yes | yes | 0.07935 | 0.3174 | 2025-08-05 |
| `openai/gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `openai/gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 3.703 | 29.624 | 2026-02-05 |
| `openai/gpt-5.6-terra-pro` | GPT-5.6 Terra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2.116 | 12.696 | 2026-07-09 |
| `openai/gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `openai/gpt-4o-2024-08-06` | GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-08-06 |
| `openai/gpt-5-5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `openai/gpt-5-pro` | GPT-5 Pro | 400000 | 272000 | text, image | yes | yes | 15.87 | 126.96 | 2025-10-06 |
| `openai/gpt-5.1-codex-max` | GPT-5.1-Codex-Max | 400000 | 128000 | text, image | yes | yes | 2.645 | 21.16 | 2025-11-13 |
| `openai/o3-pro` | o3 Pro | 200000 | 100000 | text, image | yes | yes | 21.16 | 84.64 | 2025-06-10 |
| `openai/gpt-5.6-luna-pro` | GPT-5.6 Luna Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2116 | 1.2696 | 2026-07-09 |
| `openai/gpt-4o-mini` | GPT-4o Mini | 128000 | 16384 | text, image, pdf | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `openai/gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image | yes | yes | 31.74 | 190.44 | 2026-03-05 |
| `openai/gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131000 | 117964 | text | yes | yes | 0.3703 | 1.0051 | 2025-08-05 |
| `openai/gpt-5.4-mini` | GPT-5.4 Mini | 400000 | 128000 | text, image | yes | yes | 1.587 | 9.522 | 2026-03-17 |
| `openai/gpt-4.1-mini` | GPT-4.1 Mini | 1000000 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `openai/gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `openai/gpt-4o-2024-05-13` | GPT-4o (2024-05-13) | 128000 | 16384 | text, image | yes | no | 5.29 | 15.87 | 2024-05-13 |
| `openai/gpt-5-1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.2-pro` | GPT-5.2 Pro | 400000 | 128000 | text, image | yes | yes | 22.218 | 177.744 | 2025-12-11 |
| `openai/gpt-4o-2024-11-20` | GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-11-20 |
| `openai/gpt-5.6-sol-pro` | GPT-5.6 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 4.232 | 21.16 | 2026-07-09 |
| `openai/gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `openai/gpt-4o` | GPT-4o | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-05-13 |
| `openai/gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `openai/gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 31.74 | 190.44 | 2026-04-23 |
| `openai/gpt-5-4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `openai/gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `openai/gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `openai/gpt-5-2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `mistralai/codestral-2508` | Codestral 2508 | 256000 | 8192 | text | yes | no | 0.3174 | 0.9522 | 2025-07-30 |
| `mistralai/mixtral-8x22b-instruct` | Mixtral 8x22B Instruct | 65536 | 52428 | text, pdf | yes | no | 2.116 | 6.348 | 2024-04-17 |
| `mistralai/mistral-small-24b-instruct-2501` | Small 3 | 32768 | 16384 | text | no | no | 0.0529 | 0.08464 | 2025-01-30 |
| `mistralai/mistral-medium-3-5` | Medium 3.5 | 262144 | 262144 | text, image, pdf | yes | yes | 1.587 | 7.935 | 2026-04-28 |
| `mistralai/mistral-small-3.1-24b-instruct` | Small 3.1 24B | 128000 | 128000 | text, image | no | no | 0.371358 | 0.58719 | 2025-03-17 |
| `mistralai/ministral-14b-2512` | Ministral 3 14B 2512 | 262144 | 209715 | text, image | yes | no | 0.3703 | 0.3703 | 2025-12-02 |
| `mistralai/mistral-saba` | Saba | 32768 | 26214 | text, pdf | yes | no | 0.2116 | 0.6348 | 2025-02-17 |
| `mistralai/ministral-3b-2512` | Ministral 3 3B 2512 | 131072 | 104857 | text, image | yes | no | 0.1587 | 0.1587 | 2025-12-02 |
| `mistralai/mistral-small-3.2-24b-instruct` | Small 3.2 24B | 128000 | 16384 | image, text | yes | no | 0.07935 | 0.2116 | 2025-06-20 |
| `mistralai/mistral-small-2603` | Small 4 | 262144 | 256000 | text, image | yes | yes | 0.198375 | 0.7935 | 2026-03-16 |
| `mistralai/ministral-8b-2512` | Ministral 3 8B 2512 | 262144 | 209715 | text, image | yes | no | 0.3174 | 0.3174 | 2025-12-02 |
| `mistralai/mistral-large` | Large | 128000 | 102400 | text, pdf | yes | no | 2.116 | 6.348 | 2024-02-26 |
| `mistralai/devstral-2512` | Devstral 2 2512 | 262144 | 262144 | text | yes | no | 0.46552 | 2.3276 | 2025-12-09 |
| `mistralai/mistral-large-2407` | Large 2407 | 131072 | 104857 | text, pdf | yes | no | 2.116 | 6.348 | 2024-07-24 |
| `mistralai/mistral-nemo` | Mistral NeMo | 128000 | 16384 | text | yes | no | 0.1587 | 0.17986 | 2024-07-18 |
| `mistralai/voxtral-small-24b-2507` | Voxtral Small 24B 2507 | 32000 | 32000 | text, audio | yes | no | 0.1058 | 0.3174 | 2025-07-15 |
| `bytedance-seed/seed-2.0-mini` | Seed-2.0-Mini | 262144 | 131072 | text, image, audio, video | yes | yes | 0.1058 | 0.4232 | 2026-02-14 |
| `bytedance-seed/seed-2.0-lite` | Seed-2.0-Lite | 262144 | 131072 | text, image, audio, video | yes | yes | 0.2645 | 2.116 | 2026-02-14 |
| `rekaai/reka-edge` | Reka Edge | 16384 | 16384 | image, text, video | yes | no | 0.1058 | 0.1058 | 2026-03-11 |
| `zhipu/glm-5.3` | GLM 5.3 | 1024000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zhipu/glm-5.2` | GLM 5.2 | 1000000 | 131072 | text | yes | yes | 0.31 | 2.4 | 2026-06-13 |
| `thedrummer/cydonia-24b-v4.1` | Cydonia 24B V4.1 | 131072 | 131072 | text | no | no | 0.3174 | 0.529 | 2025-09-27 |
| `thedrummer/skyfall-36b-v2` | Skyfall 36B V2 | 32768 | 32768 | text | no | no | 0.5819 | 0.8464 | 2025-03-10 |
| `thedrummer/unslopnemo-12b` | UnslopNemo 12B | 32768 | 32768 | text | no | no | 0.4232 | 0.4232 | 2024-11-08 |
| `cohere/command-r-plus-08-2024` | Command R+ (08-2024) | 128000 | 4000 | text | yes | no | 2.645 | 10.58 | 2024-08-30 |
| `cohere/command-r7b-12-2024` | Command R7B (12-2024) | 128000 | 4000 | text | yes | no | 0.039675 | 0.1587 | 2024-12-13 |
| `cohere/command-a` | Command A | 256000 | 256000 | text | yes | no | 2.645 | 10.58 | 2025-03-13 |
| `cohere/command-r-08-2024` | Command R (08-2024) | 128000 | 4000 | text | yes | no | 0.1587 | 0.6348 | 2024-08-30 |
| `undi95/remm-slerp-l2-13b` | ReMM SLERP 13B | 6144 | 4096 | text | no | no | 0.529 | 0.7935 | 2023-07-22 |
| `tencent/hy4-preview` | Hy4 preview | 1048576 | 64000 | text | yes | yes | 0.882372 | 2.64606 | 2026-08-28 |
| `tencent/hy-mt2-1.8b` | Hy-MT2-1.8B | 8192 | 4096 | text | no | no | 0.046552 | 0.187266 | 2026-05-21 |
| `tencent/hy3` | Hy3 | 262144 | 131072 | text | yes | yes | 0.2116 | 0.8464 | 2026-07-06 |
| `tencent/hy-mt2-30b-a3b` | Hy-MT2-30B-A3B | 8192 | 4096 | text | no | no | 0.074 | 0.295 | 2026-05-21 |
| `tencent/hy-mt2-7b` | Hy-MT2-7B | 8192 | 4096 | text | no | no | 0.078292 | 0.31211 | 2026-05-21 |
| `aion-labs/aion-rp-llama-3.1-8b` | Aion-RP 1.0 (8B) | 32768 | 32768 | text | no | no | 0.8464 | 1.6928 | 2025-02-04 |
| `deepseek/deepseek-chat-v3-0324` | DeepSeek V3 | 128000 | 124000 | text | yes | no | 0.2645 | 1.058 | 2025-03-24 |
| `deepseek/deepseek-chat` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.39 | 1.56 | 2026-04-24 |
| `deepseek/deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 384000 | text | yes | yes | 2.09484 | 6.28452 | 2026-08-13 |
| `deepseek/deepseek-v4-flash` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.15 | 0.6 | 2026-04-24 |
| `deepseek/deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 0.66 | 1.98 | 2026-04-24 |
| `deepseek/deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-08-21 |
| `deepseek/deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.0675 | 0.27 | 2026-09-10 |
| `perceptron/perceptron-mk1.5` | Mk1.5 | 36864 | 8192 | text, image, video, audio | yes | yes | 0.1587 | 1.587 | 2026-09-25 |
| `cognitivecomputations/dolphin-mistral-24b-venice-edition` | Venice Uncensored | 128000 | 8192 | text | no | no | 0.2116 | 0.9522 | 2025-07-09 |
| `alibaba/qwen3.8-27b` | Qwen3.8 27B | 262144 | 131072 | text, image, video | yes | yes | 0.4761 | 3.3856 | 2026-08-14 |
| `alibaba/qwen3-next-80b-a3b-instruct` | Qwen3 Next 80B A3B Instruct | 129024 | 16384 | text | yes | no | 0.1587 | 1.2696 | 2025-09 |
| `alibaba/qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 262144 | 52429 | text | yes | yes | 2.645 | 6.6125 | 2026-08-12 |
| `alibaba/qwen3.8-max-prime` | Qwen3.8 Max Prime | 1000000 | 131072 | text, image, video | yes | yes | 4.232 | 12.696 | 2026-09-23 |
| `alibaba/qwen3.8-max` | Qwen3.8 Max | 1000000 | 131072 | text, image, video, pdf | yes | yes | 2 | 6 | 2026-08-03 |
| `alibaba/qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.16 | 0.47 | 2026-08-26 |
| `alibaba/qwen-max` | Qwen Max | 32000 | 8192 | text | yes | no | 1.12 | 4.48 | 2024-04-03 |
| `alibaba/qwen-plus` | Qwen Plus | 131000 | 16384 | text | yes | yes | 0.28 | 0.84 | 2024-01-25 |
| `anthropic/claude-sonnet-5.5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `anthropic/claude-opus-4.5` | Claude 4.5 Opus | 200000 | 64000 | text, image, pdf | yes | yes | 5.29 | 26.45 | 2025-11-24 |
| `anthropic/claude-opus-4.8` | Claude 4.8 Opus | 1000000 | 128000 | text, image, pdf | yes | yes | 5.29 | 26.45 | 2026-05-28 |
| `anthropic/claude-opus-4.7` | Claude 4.7 Opus | 1000000 | 128000 | text, image, pdf | yes | yes | 5.29 | 26.45 | 2026-04-16 |
| `anthropic/claude-haiku-5.5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `anthropic/claude-sonnet-4.6` | Claude 4.6 Sonnet | 200000 | 64000 | text, image, pdf | yes | yes | 3.174 | 15.87 | 2026-02-17 |
| `anthropic/claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `anthropic/claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `anthropic/claude-sonnet-4.5` | Claude 4.5 Sonnet | 200000 | 64000 | text, image, pdf | yes | yes | 3.174 | 15.87 | 2025-09-29 |
| `anthropic/claude-fable-5.1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `anthropic/claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic/claude-haiku-4.5` | Claude 4.5 Haiku | 200000 | 64000 | text, image, pdf | yes | yes | 1.058 | 5.29 | 2025-10-15 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |
| `sakana/fugu-max` | Fugu Max | 1000000 | 128000 | text, image, pdf | yes | yes | 2.116 | 6.348 | 2026-09-11 |
| `sakana/fugu-ultra-v2` | Fugu Ultra v2 | 1000000 | 128000 | text, image, pdf | yes | yes | 5.29 | 31.74 | 2026-09-11 |
| `sakana/fugu-ultra` | Fugu Ultra | 1000000 | 128000 | text, image | yes | yes | 5.29 | 31.74 | 2026-06-15 |
| `perplexity/sonar-pro` | Sonar Pro | 200000 | 100000 | text, image | no | no | 3 | 15 | 2025-01-21 |
| `perplexity/sonar` | Sonar | 128000 | 100000 | text | no | no | 1 | 1 | 2025-01-21 |
| `thinkingmachines/inkling` | Inkling | 1048576 | 1048576 | text, image, audio | yes | yes | 1.058 | 4.2849 | 2026-07-15 |
| `thinkingmachines/inkling-small` | Inkling Small | 524288 | 262144 | text, image, audio | yes | yes | 0.61364 | 1.52352 | 2026-07-30 |
| `gpt-4o` | gpt-4o | 128000 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `AIMLAPI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.aimlapi.com/v1`; `AIMLAPI_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
