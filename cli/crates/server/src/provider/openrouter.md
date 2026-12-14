# OpenRouter

- **id** `openrouter`
- **kind** `openai` — `POST https://openrouter.ai/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://openrouter.ai/api/v1`
- **base override** `OPENROUTER_BASE_URL`
- **models endpoint** `GET /models`
- **key** `OPENROUTER_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 350 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `~deepseek/deepseek-pro-latest` | DeepSeek Pro Latest | 1048576 | 393216 | text | yes | yes | 0.3 | 4.4 | 2026-09-14 |
| `~deepseek/deepseek-v4-flash-latest` | DeepSeek V4 Flash Latest | 1048576 | 943718 | text | yes | yes | 0.0458 | 0.27 | 2026-08-01 |
| `~deepseek/deepseek-flash-latest` | DeepSeek Flash Latest | 1048576 | 384000 | text, image | yes | yes | 0.02 | 0.2 | 2026-09-14 |
| `~deepseek/deepseek-flash-latest:tee` | DeepSeek Flash Latest (TEE) | 1048576 | 943718 | text, image | yes | yes | 0.3 | 1.2 | 2026-09-14 |
| `~z-ai/glm-flash-latest` | GLM Flash Latest | 1048576 | 131072 | text, image, video | yes | yes | 0.0356 | 0.0815 | 2026-08-27 |
| `~z-ai/glm-latest` | GLM Latest | 1048576 | 131072 | text, image, video | yes | yes | 1.2 | 4 | 2026-08-19 |
| `~z-ai/glm-flash-latest:tee` | GLM Flash Latest (TEE) | 1048576 | 943718 | text, image, video | yes | yes | 0.08 | 0.5 | 2026-08-27 |
| `nousresearch/hermes-4-405b` | Hermes 4 405B | 131072 | 117964 | text | no | yes | 1 | 3 | 2025-08-26 |
| `meta-llama/llama-3.3-70b-instruct` | Llama-3.3-70B-Instruct | 131072 | 32768 | text | yes | no | 0.59 | 0.79 | 2024-12-06 |
| `meta-llama/llama-3.1-70b-instruct` | Llama-3.1-70B-Instruct | 131072 | 8192 | text | yes | no | 0.72 | 0.72 | 2024-07-23 |
| `meta-llama/llama-3.1-8b-instruct` | Llama-3.1-8B-Instruct | 131072 | 4096 | text | yes | no | 0.05 | 0.08 | 2024-07-23 |
| `meta-llama/llama-4-maverick` | Llama 4 Maverick | 524288 | 32768 | text, image | yes | no | 0.35 | 1 | 2025-04-05 |
| `meta-llama/llama-4-scout` | Llama 4 Scout | 327680 | 16384 | text, image | yes | no | 0.1 | 0.3 | 2025-04-05 |
| `meta-llama/llama-3.2-3b-instruct` | Llama 3.2 3B Instruct | 131072 | 131072 | text | no | no | 0.05 | 0.33 | 2024-09-25 |
| `openrouter/free` | Free Models Router | 200000 | 8000 | text, image | yes | yes | 0 | 0 | 2026-02-01 |
| `openrouter/pareto-code` | Pareto Code Router | 2000000 | 200000 | text | no | no | - | - | 2026-04-21 |
| `openrouter/auto` | Auto Router | 2000000 | 2000000 | text, image, audio, pdf, video | yes | yes | - | - | 2023-11-08 |
| `openrouter/fusion` | Fusion | 1000000 | 128000 | text | no | no | - | - | 2026-06-13 |
| `morph/morph-v3-large` | Morph V3 Large | 262144 | 131072 | text | no | no | 0.9 | 1.9 | 2025-07-07 |
| `morph/morph-v3-fast` | Morph V3 Fast | 262144 | 131072 | text | no | no | 0.8 | 1.2 | 2025-07-07 |
| `upstage/solar-pro-4-contributor` | Solar Pro 4 Contributor | 524288 | 131072 | text | yes | yes | 0.09 | 0.36 | 2026-11-24 |
| `upstage/solar-pro4` | Solar Pro 4 | 524288 | 131072 | text | yes | yes | 0.15 | 0.6 | 2026-08-06 |
| `upstage/solar-mini-4-5` | Solar Mini 4.5 | 524288 | 131072 | text | yes | yes | 0.01 | 0.04 | 2026-11-24 |
| `x-ai/grok-4.20` | Grok 4.20 | 2000000 | 1800000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-31 |
| `x-ai/grok-4.20-multi-agent` | Grok 4.20 Multi-Agent | 2000000 | 1800000 | text, image, pdf | no | yes | 1.25 | 2.5 | 2026-03-31 |
| `x-ai/grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-07-08 |
| `x-ai/grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-08-12 |
| `x-ai/grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-09-21 |
| `x-ai/grok-4.3` | Grok 4.3 | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `~openai/gpt-luna-latest` | GPT Luna Latest | 1050000 | 128000 | pdf, image, text | yes | yes | 0.1 | 0.5 | 2026-09-11 |
| `~openai/gpt-sol-latest` | GPT Sol Latest | 1050000 | 128000 | pdf, image, text | yes | yes | 2 | 10 | 2026-09-11 |
| `~openai/gpt-terra-latest` | GPT Terra Latest | 1050000 | 128000 | pdf, image, text | yes | yes | 1 | 5 | 2026-09-11 |
| `~openai/gpt-mini-latest` | GPT Mini Latest | 400000 | 128000 | pdf, image, text | yes | yes | 0.75 | 4.5 | 2026-04-27 |
| `~openai/gpt-astra-latest` | GPT Astra Latest | 1050000 | 128000 | pdf, image, text | yes | yes | 8 | 40 | 2026-09-11 |
| `meta/muse-spark-1.2-contributor` | Muse Spark 1.2 Contributor | 1048576 | 943718 | text, image, video, pdf | yes | yes | 0.1 | 0.2 | 2026-08-21 |
| `meta/muse-ember` | Muse Ember | 1048576 | 524288 | text, image, video, pdf, audio | yes | yes | 0.1 | 0.5 | 2026-11-09 |
| `meta/muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, video, pdf | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `meta/muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `meta/muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, video, pdf | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `meta/muse-spark-1.3-contributor` | Muse Spark 1.3 Contributor | 1048576 | 943718 | text, image, video, pdf | yes | yes | 0.1 | 0.2 | 2026-09-02 |
| `meta/muse-spark-1.1` | Muse Spark 1.1 | 1048576 | 131072 | text, image, video, pdf | yes | yes | 1.25 | 4.25 | 2026-04-08 |
| `meta/muse-glimmer-30b` | Muse Glimmer 30B | 131072 | 16384 | text, image | yes | yes | 0.3 | 1.2 | 2026-08-10 |
| `meta/muse-wonder` | Muse Wonder | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 4 | 20 | 2026-10-12 |
| `moonshotai/kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 262144 | text, image | yes | yes | 0.63 | 3.5 | 2026-06-12 |
| `moonshotai/kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 0.192 | 15.9 | 2026-07-16 |
| `moonshotai/kimi-k2.5` | Kimi K2.5 | 262144 | 262144 | text, image | yes | yes | 0.5 | 2.5 | 2026-01-27 |
| `moonshotai/kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 0.253 | 8.1 | 2026-10-23 |
| `moonshotai/kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image | yes | yes | 0.95 | 4 | 2026-04-20 |
| `sao10k/l3-lunaris-8b` | Llama 3 8B Lunaris | 8192 | 7372 | text | no | no | 0.04 | 0.05 | 2024-08-13 |
| `z-ai/glm-5.1` | GLM-5.1 | 204800 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `z-ai/glm-4.5v` | GLM-4.5V | 65536 | 16384 | text, image | yes | yes | 0.6 | 1.8 | 2025-08-11 |
| `z-ai/glm-5.3-flashx` | GLM-5.3-FlashX | 1048576 | 131072 | text, image, video | yes | yes | 0.37 | 1.25 | 2026-09-18 |
| `z-ai/glm-5.3-flash:tee` | GLM 5.3 Flash (TEE) | 1048576 | 131072 | text, image, video | yes | yes | 0.08 | 0.5 | 2026-08-26 |
| `z-ai/glm-5` | GLM-5 | 204800 | 131072 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `z-ai/glm-5.3-prime` | GLM 5.3 Prime | 1000000 | 131072 | text | yes | yes | 1.68 | 5.28 | 2026-09-23 |
| `z-ai/glm-4.5-air` | GLM-4.5-Air | 131072 | 98304 | text | yes | yes | 0.2 | 1.1 | 2025-07-28 |
| `z-ai/glm-5.3-flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.0356 | 0.0815 | 2026-08-26 |
| `z-ai/glm-4.6` | GLM-4.6 | 202752 | 131072 | text | yes | yes | 0.5 | 2 | 2025-09-30 |
| `z-ai/glm-4.7-flash` | GLM-4.7-Flash | 131072 | 131072 | text | yes | yes | 0.0605 | 0.4 | 2026-01-19 |
| `z-ai/glm-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 0.0697 | 1.4 | 2026-08-14 |
| `z-ai/glm-4.5` | GLM-4.5 | 131072 | 98304 | text | yes | yes | 0.6 | 2.2 | 2025-07-28 |
| `z-ai/glm-5-turbo` | GLM-5-Turbo | 202752 | 131072 | text | yes | yes | 1.2 | 4 | 2026-03-16 |
| `z-ai/glm-4.6v` | GLM-4.6V | 131072 | 32768 | text, image, video | yes | yes | 0.3 | 0.9 | 2025-12-08 |
| `z-ai/glm-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 0.007 | 5.8 | 2026-06-13 |
| `z-ai/glm-5.4` | GLM-5.4 | 1048576 | 131072 | text, image, video | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `z-ai/glm-5.3-flashx-legal` | GLM-5.3-FlashX-Legal | 1048576 | 131072 | text, image, video | yes | yes | 0.37 | 1.25 | 2026-11-02 |
| `z-ai/glm-4.7` | GLM-4.7 | 202752 | 131072 | text | yes | yes | 0.4 | 1.75 | 2025-12-22 |
| `z-ai/glm-5v-turbo` | GLM-5V-Turbo | 202752 | 131072 | image, text, video | yes | yes | 1.2 | 4 | 2026-04-01 |
| `xiaomi/mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `xiaomi/mimo-v2.6-pro-ultraspeed` | MiMo-V2.6-Pro-UltraSpeed | 1048576 | 131072 | text, image, audio, video | yes | yes | 4.35 | 8.7 | 2026-09-22 |
| `xiaomi/mimo-v2.6-flash-mopd` | MiMo-V2.6-Flash-MOPD | 1048576 | 32768 | text, image, audio, video | yes | yes | 0.25 | 0.5 | 2026-09-27 |
| `xiaomi/mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `stepfun/step-3.7-flash` | Step 3.7 Flash | 256000 | 256000 | text, image, video | yes | yes | 0.2 | 1.15 | 2026-05-29 |
| `stepfun/step-5` | Step 5 | 1048576 | 65536 | text, image, video | yes | yes | 1 | 2.7 | 2026-12-01 |
| `stealth/tinsel-alpha` | Tinsel Alpha | 1048576 | 943718 | text, image, video, pdf, audio | yes | yes | 0 | 0 | 2026-12-04 |
| `gryphe/mythomax-l2-13b` | MythoMax L2 13B | 4096 | 3200 | text | no | no | 0.08 | 0.11 | 2023-08-10 |
| `google/gemini-nano-banana-2.1` | Nano Banana 2.1 | 65536 | 32768 | image, text | yes | yes | 1.5 | 7.5 | 2026-10-06 |
| `google/gemini-4-argon` | Gemini 4 Argon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-10-13 |
| `google/gemini-3.1-flash-lite-preview` | Gemini 3.1 Flash Lite Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-03-03 |
| `google/gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `google/gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `google/gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 16384 | image, text, video | yes | yes | 0.2 | 0.4 | 2026-04-02 |
| `google/gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `google/gemini-3.1-pro-preview-customtools` | Gemini 3.1 Pro Preview Custom Tools | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-2.5-flash-lite` | Gemini 2.5 Flash-Lite | 1048576 | 65535 | text, image, audio, video, pdf | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `google/gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `google/gemma-2-27b-it` | Gemma 2 27B | 8192 | 2048 | text | no | no | 0.65 | 0.65 | 2024-07-13 |
| `google/gemma-3-12b-it` | Gemma 3 12B IT | 131072 | 16384 | text, image | yes | no | 0.05 | 0.15 | 2025-03-12 |
| `google/gemma-4-26b-a4b-it:free` | Gemma 4 26B A4B  (free) | 262144 | 32768 | image, text, video | yes | yes | 0 | 0 | 2026-04-02 |
| `google/gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-3-flash-preview` | Gemini 3 Flash Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `google/gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `google/gemma-3-27b-it` | Gemma 3 27B IT | 131072 | 16384 | text, image | yes | no | 0.08 | 0.16 | 2025-03-12 |
| `google/gemma-3-4b-it` | Gemma 3 4B IT | 131072 | 16384 | text, image | no | no | 0.05 | 0.1 | 2025-03-12 |
| `google/gemini-omni-1.2-flash` | Gemini Omni 1.2 Flash | 131072 | 65536 | text, image, video | no | yes | 1.5 | 9 | 2026-11-05 |
| `google/gemini-omni-1.1-flash` | Gemini Omni 1.1 Flash | 131072 | 65536 | text, image, video | no | yes | 1.5 | 9 | 2026-08-27 |
| `google/gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `google/gemma-4-31b-it:free` | Gemma 4 31B (free) | 262144 | 32768 | image, text, video | yes | yes | 0 | 0 | 2026-04-02 |
| `google/gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `google/gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `google/gemini-2.5-pro-preview` | Gemini 2.5 Pro Preview 06-05 | 1048576 | 65536 | pdf, image, text, audio | yes | yes | 1.25 | 10 | 2025-06-05 |
| `google/gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262144 | 32768 | image, text, video | yes | yes | 0.09 | 0.3 | 2026-04-02 |
| `google/lyria-3-pro-preview` | Lyria 3 Pro Preview | 1048576 | 65536 | text, image | no | no | 0 | 0 | 2026-03-25 |
| `google/gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3 | 15 | 2026-11-18 |
| `amazon/nova-micro-v1` | Nova Micro 1.0 | 128000 | 5120 | text | yes | no | 0.035 | 0.14 | 2024-12-05 |
| `amazon/nova-lite-v1` | Nova Lite 1.0 | 300000 | 5120 | text, image | yes | no | 0.06 | 0.24 | 2024-12-05 |
| `amazon/nova-2-lite-v1` | Nova 2 Lite | 1000000 | 65535 | text, image, video, pdf | yes | yes | 0.33 | 2.75 | 2025-12-02 |
| `amazon/nova-pro-v1` | Nova Pro 1.0 | 300000 | 5120 | text, image | yes | no | 0.8 | 3.2 | 2024-12-05 |
| `amazon/nova-premier-v1` | Nova Premier 1.0 | 1000000 | 32000 | text, image | yes | no | 2.5 | 12.5 | 2025-04-30 |
| `amazon/ergo-1.0` | Ergo 1.0 | 1048576 | 131072 | text | yes | yes | 1 | 3 | 2026-12-01 |
| `reflection/beam-1.0-501b-a23b` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | 0.3 | 1 | 2026-10-05 |
| `nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free` | Nemotron 3 Nano Omni (free) | 256000 | 65536 | text, image, video, audio | yes | yes | 0 | 0 | 2026-04-28 |
| `nvidia/nemotron-3-super-120b-a12b` | Nemotron 3 Super 120B A12B | 262144 | 16384 | text | yes | yes | 0.075 | 0.4 | 2026-03-11 |
| `nvidia/nemotron-3-ultra-550b-a55b:free` | Nemotron 3 Ultra (free) | 1000000 | 65536 | text | yes | yes | 0 | 0 | 2026-06-04 |
| `nvidia/nemotron-3.5-super-vl` | Nemotron 3.5 Super VL | 1048576 | 8192 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-10-15 |
| `nvidia/nemotron-3.5-super-vl:free` | Nemotron 3.5 Super VL (free) | 1000000 | 131072 | text, image, video | yes | yes | 0 | 0 | 2026-10-15 |
| `nvidia/nemotron-3-nano-30b-a3b` | Nemotron 3 Nano 30B A3B | 262144 | 262144 | text | yes | yes | 0.06 | 0.24 | 2025-12-15 |
| `nvidia/nemotron-3.5-lightning` | Nemotron 3.5 Lightning 30B A3B | 262144 | 32768 | text | yes | yes | 0.06 | 0.16 | 2026-08-11 |
| `nvidia/nemotron-3-ultra-550b-a55b` | Nemotron 3 Ultra 550B A55B | 262144 | 128000 | text | yes | yes | 0.5 | 2.15 | 2026-06-04 |
| `nvidia/nemotron-3.5-lightning:free` | Nemotron 3.5 Lightning (free) | 1000000 | 65536 | text | yes | yes | 0 | 0 | 2026-08-11 |
| `inference-net/schematron-v2-small` | Schematron V2 Small | 128000 | 8192 | text | no | no | 0.05 | 0.23 | 2026-04-16 |
| `inference-net/schematron-v2-turbo` | Schematron V2 Turbo | 128000 | 8192 | text | no | no | 0.03 | 0.15 | 2026-04-16 |
| `scaledown/summarize` | Summarize | 1000000 | 4000 | text, image, pdf | no | no | 0.04 | 0 | 2026-10-13 |
| `scaledown/extract` | Extract | 1000000 | 900000 | text, image, pdf | no | no | 0.04 | 0 | 2026-10-13 |
| `scaledown/toolcall:free` | Toolcall (free) | 1000000 | 900000 | text | yes | no | 0 | 0 | 2026-12-01 |
| `recursive/flint-v1.1:free` | Flint 1.1 (free) | 262144 | 235929 | text | yes | yes | 0 | 0 | 2026-12-02 |
| `relace/relace-search` | Relace Search | 256000 | 128000 | text | yes | no | 1 | 3 | 2025-12-08 |
| `relace/relace-apply-3` | Relace Apply 3 | 256000 | 128000 | text | no | no | 0.85 | 1.25 | 2025-09-26 |
| `~x-ai/grok-latest` | Grok Latest | 500000 | 450000 | text, image, pdf | yes | yes | 2 | 6 | 2026-07-08 |
| `microsoft/phi-4` | Phi 4 | 16384 | 14745 | text | no | no | 0.07 | 0.14 | 2025-01-10 |
| `openai/gpt-5.2` | GPT-5.2 | 400000 | 128000 | pdf, image, text | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-5.2-codex` | GPT-5.2 Codex | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-4.1-nano` | GPT-4.1 nano | 1047576 | 32768 | image, text, pdf | yes | no | 0.1 | 0.4 | 2025-04-14 |
| `openai/gpt-6-luna-pro` | GPT-6 Luna Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | pdf, image, text | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 131072 | text | yes | yes | 0.03 | 0.13 | 2025-08-05 |
| `openai/gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `openai/gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `openai/gpt-5.6-terra-pro` | GPT-5.6 Terra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `openai/gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `openai/gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-07-09 |
| `openai/gpt-chat-latest` | GPT Chat Latest | 400000 | 128000 | text, image, pdf | yes | no | 5 | 30 | 2026-05-05 |
| `openai/gpt-4o-2024-08-06` | GPT-4o (2024-08-06) | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-08-06 |
| `openai/gpt-5.1` | GPT-5.1 | 400000 | 128000 | image, text, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5-pro` | GPT-5 Pro | 400000 | 128000 | image, text, pdf | yes | yes | 15 | 120 | 2025-10-06 |
| `openai/gpt-5.1-codex-max` | GPT-5.1 Codex Max | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.1-codex` | GPT-5.1 Codex | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/o3-pro` | o3-pro | 200000 | 100000 | text, pdf, image | yes | yes | 20 | 80 | 2025-06-10 |
| `openai/gpt-5.6-luna-pro` | GPT-5.6 Luna Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-4o-mini` | GPT-4o mini | 128000 | 16384 | text, image, pdf | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `openai/gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-03-05 |
| `openai/gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-5` | GPT-5 | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-08-07 |
| `openai/gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.09 | 0.36 | 2025-08-05 |
| `openai/gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | pdf, image, text | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `openai/gpt-6-astra-pro` | GPT-6 Astra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `openai/gpt-4.1-mini` | GPT-4.1 mini | 1047576 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `openai/gpt-5.1-codex-mini` | GPT-5.1 Codex mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-11-13 |
| `openai/gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.25 | 2 | 2025-08-07 |
| `openai/o3` | o3 | 200000 | 100000 | text, image, pdf | yes | yes | 2 | 8 | 2025-04-16 |
| `openai/gpt-4o-2024-05-13` | GPT-4o (2024-05-13) | 128000 | 4096 | text, image, pdf | yes | no | 5 | 15 | 2024-05-13 |
| `openai/gpt-6.2-sol-pro` | GPT-6.2 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `openai/gpt-6.1-sol-pro` | GPT-6.1 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `openai/gpt-5.2-pro` | GPT-5.2 Pro | 400000 | 128000 | image, text, pdf | yes | yes | 21 | 168 | 2025-12-11 |
| `openai/gpt-4o-mini-2024-07-18` | GPT-4o-mini (2024-07-18) | 128000 | 16384 | text, image, pdf | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `openai/gpt-6.1-terra-pro` | GPT-6.1 Terra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-6.2-astra-pro` | GPT-6.2 Astra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `openai/gpt-4o-2024-11-20` | GPT-4o (2024-11-20) | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-11-20 |
| `openai/gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `openai/gpt-5.6-sol-pro` | GPT-5.6 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-07-09 |
| `openai/gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image, pdf | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `openai/gpt-4o` | GPT-4o | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-05-13 |
| `openai/gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `openai/gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `openai/gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `openai/gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `openai/gpt-6-sol-pro` | GPT-6 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `mistralai/codestral-2508` | Codestral 25.08 | 256000 | 204800 | text, pdf | yes | no | 0.3 | 0.9 | 2025-07-30 |
| `mistralai/mistral-small-24b-instruct-2501` | Mistral Small 3 | 32768 | 16384 | text | no | no | 0.05 | 0.08 | 2025-01-30 |
| `mistralai/pixtral-large-2502` | Pixtral Large (25.02) | 128000 | 102400 | text, image | no | no | 2 | 6 | 2025-04-08 |
| `mistralai/mistral-medium-3-5` | Mistral Medium 3.5 | 262144 | 209715 | text, image, pdf | yes | yes | 1.5 | 7.5 | 2026-04-28 |
| `mistralai/mistral-small-3.1-24b-instruct` | Mistral Small 3.1 24B | 128000 | 102400 | text, image | yes | no | 0.351 | 0.555 | 2025-03-17 |
| `mistralai/ministral-14b-2512` | Ministral 3 14B 2512 | 262144 | 209715 | text, image | yes | no | 0.2 | 0.2 | 2025-12-02 |
| `mistralai/ministral-3b-2512` | Ministral 3 3B 2512 | 131072 | 104857 | text, image | yes | no | 0.1 | 0.1 | 2025-12-02 |
| `mistralai/mistral-small-3.2-24b-instruct` | Mistral Small 3.2 24B | 256000 | 16384 | image, text | yes | no | 0.075 | 0.2 | 2025-06-20 |
| `mistralai/mistral-small-2603` | Mistral Small 4 | 262144 | 209715 | text, image | yes | yes | 0.15 | 0.6 | 2026-03-16 |
| `mistralai/ministral-8b-2512` | Ministral 3 8B 2512 | 262144 | 209715 | text, image | yes | no | 0.15 | 0.15 | 2025-12-02 |
| `mistralai/mistral-large-4-0` | Mistral Large 4 | 1048576 | 262144 | text, image | yes | yes | 0.7 | 2.1 | 2026-10-05 |
| `mistralai/mistral-large-2512` | Mistral Large 3 | 262144 | 209715 | text, image, pdf | yes | no | 0.5 | 1.5 | 2025-12-02 |
| `mistralai/mistral-nemo` | Mistral Nemo | 131072 | 16384 | text | yes | no | 0.029 | 0.03 | 2024-07-18 |
| `mistralai/voxtral-small-24b-2507` | Voxtral Small 24B 2507 | 32768 | 26214 | text, audio, pdf | yes | no | 0.1 | 0.3 | 2025-07-15 |
| `bytedance-seed/seed-2-1-turbo` | Seed 2.1 Turbo | 262144 | 256000 | text, image, video | yes | yes | 0.5 | 2.5 | 2026-06-23 |
| `bytedance-seed/seed-2.0-mini` | Seed 2.0 Mini | 262144 | 131072 | text, image, video | yes | yes | 0.1 | 0.4 | 2026-02-14 |
| `bytedance-seed/seed-2.0-lite` | Seed 2.0 Lite | 262144 | 131072 | text, image, video | yes | yes | 0.25 | 2 | 2026-02-14 |
| `~moonshotai/kimi-pro-latest` | Kimi Pro Latest | 1048576 | 943718 | text, image, video | yes | yes | 0.2403 | 8.1523 | 2026-11-30 |
| `~moonshotai/kimi-latest` | Kimi Latest | 1048576 | 943718 | text, image, video | yes | yes | 0.1453 | 12.2894 | 2026-04-27 |
| `minimax/minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1048576 | 524288 | text, image, video | yes | yes | 0.075 | 0.3 | 2026-10-19 |
| `minimax/minimax-m2.7` | MiniMax-M2.7 | 196608 | 131072 | text | yes | yes | 0.6 | 1.8 | 2026-03-18 |
| `minimax/minimax-m2.5` | MiniMax-M2.5 | 65536 | 65536 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `minimax/minimax-m3` | MiniMax-M3 | 1048576 | 512000 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `minimax/minimax-m4` | MiniMax-M4 | 1000000 | 524288 | text, image, video | yes | yes | 0.8 | 3.1 | 2026-12-03 |
| `prism-ml/ternary-bonsai-2-27b` | Ternary Bonsai 2 27B | 262144 | 32768 | text, image | yes | yes | 0.075 | 0.5 | 2026-09-18 |
| `prism-ml/ternary-bonsai-2-9b` | Ternary Bonsai 2 9B | 262144 | 65536 | text, image | yes | yes | 0.08 | 0.13 | 2026-10-16 |
| `ibm-granite/granite-4.2-8b` | Granite 4.2 8B | 131072 | 117964 | text | yes | yes | 0.06 | 0.15 | 2026-08-25 |
| `bytedance/ui-tars-1.5-7b` | UI-TARS 1.5 7B | 128000 | 2048 | image, text | no | no | 0.1 | 0.2 | 2025-04-16 |
| `fireworks/ember-1` | Ember-1 | 1048576 | 131072 | text, image | yes | yes | 3 | 15 | 2026-09-22 |
| `radixark/daisyrose-27b` | DaisyRose 27B | 262144 | 235929 | text, image | yes | yes | 0.15 | 1.875 | 2026-11-21 |
| `inclusionai/ling-3.0-flash-vl` | Ling 3.0 Flash VL | 131072 | 32768 | text, image, video | yes | yes | 0.06 | 0.18 | 2026-09-10 |
| `inclusionai/ling-3.1-flash` | Ling 3.1 Flash | 1048576 | 262144 | text | yes | yes | 0.3 | 0.9 | 2026-09-29 |
| `inclusionai/ling-3.0-flash` | Ling 3.0 Flash | 262144 | 32768 | text | yes | yes | 0.021 | 0.063 | 2026-07-23 |
| `inclusionai/lingsante-3.1-air-vl` | LingSante 3.1 Air VL | 131072 | 32768 | text, image | yes | yes | 0.06 | 0.18 | 2026-11-19 |
| `inclusionai/ling-3.2-air` | Ling 3.2 Air | 262144 | 32768 | text, image | yes | yes | 0.5 | 1 | 2026-11-25 |
| `rekaai/reka-edge` | Reka Edge | 16384 | 14745 | image, text, video | yes | no | 0.1 | 0.1 | 2026-03-11 |
| `rekaai/reka-flash-3` | Reka Flash 3 | 65536 | 58982 | text | no | yes | 0.1 | 0.2 | 2025-03-10 |
| `baidu/ernie-light-dt-1.0-intl` | ERNIE-Light-DT-1.0 | 1024000 | 131072 | text | yes | yes | 1.13 | 3.94 | 2026-11-10 |
| `baidu/ernie-5.5-flash-preview` | ERNIE-5.5-Flash-Preview | 1024000 | 921600 | text | yes | yes | 0.28 | 1.13 | 2026-11-10 |
| `kt/midm-k-3.0-pro` | Mi:dm K 3.0 Pro | 261795 | 235615 | text | yes | yes | 0.2 | 0.8 | 2026-11-05 |
| `thedrummer/cydonia-24b-v4.1` | Cydonia 24B V4.1 | 131072 | 117964 | text | no | no | 0.3 | 0.5 | 2025-09-27 |
| `thedrummer/skyfall-36b-v2` | Skyfall 36B V2 | 32768 | 29491 | text | no | no | 0.55 | 0.8 | 2025-03-10 |
| `thedrummer/unslopnemo-12b` | UnslopNemo 12B | 1024000 | 819200 | text | no | no | 0.4 | 0.4 | 2024-11-08 |
| `writer/palmyra-x5` | Palmyra X5 | 1040000 | 8192 | text | no | no | 0.6 | 6 | 2025-04-28 |
| `cohere/command-a-plus` | Command A+ | 192000 | 64000 | text, image | yes | yes | 0.3 | 1.5 | 2026-05-20 |
| `cohere/command-r-plus-08-2024` | Command R+ | 128000 | 4000 | text | yes | no | 2.5 | 10 | 2024-08-30 |
| `cohere/command-r7b-12-2024` | Command R7B | 128000 | 4000 | text | yes | no | 0.0375 | 0.15 | 2024-12-13 |
| `cohere/command-a` | Command A | 256000 | 8192 | text | yes | no | 2.5 | 10 | 2025-03-13 |
| `cohere/command-r-08-2024` | Command R | 128000 | 4000 | text | yes | no | 0.15 | 0.6 | 2024-08-30 |
| `elorian/glimpse` | Glimpse | 262144 | 256000 | text, image, video | yes | yes | 0.6 | 3 | 2026-10-16 |
| `motif-technologies/motif-3` | Motif 3 | 262144 | 235929 | text | yes | yes | 0.3 | 1.2 | 2026-11-02 |
| `ricursiveai/ripple-65b-preview` | Ripple 65B Preview | 131072 | 117964 | text | no | yes | 0.2 | 0.6 | 2026-11-04 |
| `tencent/hy4-flash` | Hy4 flash | 1048576 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `tencent/hy4-preview` | Hy4 preview | 1048576 | 262144 | text | yes | yes | 0.834 | 2.501 | 2026-08-28 |
| `tencent/hy-mt2-1.8b` | Hy-MT2-1.8B | 8192 | 4096 | text | no | no | 0.044 | 0.177 | 2026-05-21 |
| `tencent/hy3` | Hy3 | 262144 | 128000 | text | yes | yes | 0.132 | 0.528 | 2026-07-06 |
| `tencent/hy-mt2-30b-a3b` | Hy-MT2-30B-A3B | 8192 | 4096 | text | no | no | 0.074 | 0.295 | 2026-05-21 |
| `tencent/hy4` | Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `tencent/hy-mt2-7b` | Hy-MT2-7B | 8192 | 4096 | text | no | no | 0.074 | 0.295 | 2026-05-21 |
| `~anthropic/claude-opus-latest` | Claude Opus Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-04-21 |
| `~anthropic/claude-sonnet-latest` | Claude Sonnet Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-04-27 |
| `~anthropic/claude-fable-latest` | Claude Fable Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-06-09 |
| `~anthropic/claude-haiku-latest` | Claude Haiku Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-04-27 |
| `aion-labs/aion-3.5` | Aion 3.5 | 262144 | 32768 | text | yes | yes | 3 | 6 | 2026-09-23 |
| `aion-labs/aion-3.0` | Aion-3.0 | 131072 | 32768 | text | yes | yes | 3 | 6 | 2026-05-05 |
| `aion-labs/aion-3.0-mini` | Aion-3.0-Mini | 131072 | 32768 | text | yes | yes | 0.7 | 1.4 | 2026-05-14 |
| `aion-labs/aion-2.0` | Aion-2.0 | 131072 | 32768 | text | yes | yes | 0.8 | 1.6 | 2025-12-21 |
| `aion-labs/aion-rp-llama-3.1-8b` | Aion-RP 1.0 (8B) | 32768 | 29491 | text | no | no | 0.8 | 1.6 | 2025-02-04 |
| `aion-labs/aion-3.5-mini` | Aion 3.5 Mini | 262144 | 32768 | text | yes | yes | 0.7 | 1.4 | 2026-09-23 |
| `tngtech/deepseek-r1t2-chimera` | DeepSeek R1T2 Chimera | 131072 | 32768 | text | no | yes | 1 | 2.625 | 2025-07-02 |
| `~google/gemini-neon-latest` | Gemini Neon Latest | 1048576 | 65536 | audio, pdf, image, text, video | yes | yes | 3 | 15 | 2026-11-30 |
| `~google/gemini-flash-latest` | Gemini Flash Latest | 1048576 | 943718 | audio, pdf, image, text, video | yes | yes | 1.5 | 7.5 | 2026-04-27 |
| `~google/gemini-carbon-latest` | Gemini Carbon Latest | 1048576 | 943718 | audio, pdf, image, text, video | yes | yes | 4 | 20 | 2026-11-30 |
| `~google/gemini-hydrogen-latest` | Gemini Hydrogen Latest | 1048576 | 943718 | audio, pdf, image, text, video | yes | yes | 1.5 | 7.5 | 2026-11-30 |
| `~google/gemini-pro-latest` | Gemini Pro Latest | 1048576 | 943718 | audio, pdf, image, text, video | yes | yes | 4 | 20 | 2026-04-27 |
| `deepseek/deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 384000 | text | yes | yes | 0.06 | 0.18 | 2026-07-31 |
| `deepseek/deepseek-chat-v3-0324` | DeepSeek V3 0324 | 163840 | 147456 | text | yes | no | 0.25 | 1 | 2025-03-24 |
| `deepseek/deepseek-v3.1-terminus` | DeepSeek-V3.1-Terminus | 163840 | 163840 | text | yes | yes | 0.27 | 1 | 2025-09-22 |
| `deepseek/deepseek-chat` | DeepSeek Chat | 163840 | 16384 | text | yes | no | 0.32 | 0.89 | 2025-12-01 |
| `deepseek/deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 393216 | text | yes | yes | 0.3 | 4.4 | 2026-08-13 |
| `deepseek/deepseek-v4-flash` | DeepSeek V4 Flash | 1048576 | 393216 | text | yes | yes | 0.09 | 0.18 | 2026-04-24 |
| `deepseek/deepseek-v4-pro` | DeepSeek V4 Pro | 1048576 | 393216 | text | yes | yes | 0.89 | 1.5069 | 2026-04-24 |
| `deepseek/deepseek-v3.2-exp` | DeepSeek-V3.2-Exp | 163840 | 163840 | text | yes | yes | 0.27 | 0.41 | 2025-09-29 |
| `deepseek/deepseek-v3.2` | DeepSeek V3.2 | 163840 | 65536 | text | yes | yes | 0.28 | 0.42 | 2025-12-01 |
| `deepseek/deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 262144 | text, image | yes | yes | 0.2156 | 0.6468 | 2026-08-21 |
| `deepseek/deepseek-v4.1-flash-1017:tee` | DeepSeek V4.1 Flash 1017 (TEE) | 1048576 | 384000 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `deepseek/deepseek-r1-0528` | DeepSeek R1 0528 | 163840 | 32768 | text | yes | yes | 0.5 | 2.15 | 2025-05-28 |
| `deepseek/deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.02 | 0.2 | 2026-10-17 |
| `deepseek/deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.0503 | 0.48 | 2026-09-10 |
| `deepseek/deepseek-chat-v3.1` | DeepSeek V3.1 | 163840 | 32768 | text | yes | yes | 0.25 | 0.95 | 2025-08-21 |
| `perceptron/perceptron-mk1` | Perceptron Mk1 | 32768 | 8192 | text, image, video | no | yes | 0.15 | 1.5 | 2026-05-12 |
| `perceptron/perceptron-mk1.5` | Perceptron Mk1.5 | 36864 | 8192 | text, image, video, audio | yes | yes | 0.15 | 1.5 | 2026-09-25 |
| `qwen/qwen3.6-27b` | Qwen3.6 27B | 262144 | 65536 | text, image, video | yes | yes | 0.25 | 2 | 2026-04-22 |
| `qwen/qwen3.8-27b` | Qwen3.8 27B | 1024000 | 131072 | text, image, video | yes | yes | 0.06 | 1.96 | 2026-08-14 |
| `qwen/qwen3-vl-235b-a22b-instruct` | Qwen3 VL 235B A22B Instruct | 262144 | 32768 | text, image | yes | no | 0.21 | 1.9 | 2025-09-23 |
| `qwen/qwen3.5-397b-a17b` | Qwen3.5 397B-A17B | 262144 | 65536 | text, image, video | yes | yes | 0.5 | 3.6 | 2026-02-15 |
| `qwen/qwen3-vl-30b-a3b-instruct` | Qwen3 VL 30B A3B Instruct | 262144 | 16384 | text, image | yes | no | 0.15 | 0.6 | 2025-10-04 |
| `qwen/qwen3.5-plus-02-15` | Qwen3.5 Plus 2026-02-15 | 1000000 | 65536 | text, image, video | yes | yes | 0.26 | 1.56 | 2026-02-16 |
| `qwen/qwen3.7-plus` | Qwen3.7 Plus | 1000000 | 131072 | text, image | yes | yes | 0.32 | 1.28 | 2026-06-02 |
| `qwen/qwen4-max` | Qwen4 Max | 1000000 | 131072 | text, image, video | yes | yes | 1.425 | 4.275 | 2026-11-16 |
| `qwen/qwen3-next-80b-a3b-instruct` | Qwen3-Next 80B-A3B Instruct | 262144 | 32768 | text | yes | no | 0.1 | 1.1 | 2025-09 |
| `qwen/qwen3.5-35b-a3b` | Qwen3.5 35B-A3B | 262144 | 81920 | text, image, video | yes | yes | 0.14 | 1 | 2026-02-23 |
| `qwen/qwen3.7-max` | Qwen3.7 Max | 1000000 | 131072 | text | yes | yes | 1.475 | 4.425 | 2026-05-21 |
| `qwen/qwen3-30b-a3b-instruct-2507` | Qwen3 30B-A3B Instruct 2507 | 262144 | 16384 | text | yes | no | 0.1 | 0.3 | 2025-07-28 |
| `qwen/qwen3-coder-30b-a3b-instruct` | Qwen3-Coder 30B-A3B Instruct | 262144 | 65536 | text | yes | no | 0.07 | 0.28 | 2025-07-31 |
| `qwen/qwen3-235b-a22b-2507` | Qwen3 235B A22B Instruct 2507 | 262144 | 16384 | text | yes | no | 0.14 | 0.8 | 2025-07-21 |
| `qwen/qwen3.6-plus` | Qwen3.6 Plus | 1000000 | 65536 | text, image, video | yes | yes | 0.325 | 1.95 | 2026-04-02 |
| `qwen/qwen3-30b-a3b` | Qwen3 30B A3B | 40960 | 16384 | text | yes | yes | 0.12 | 0.5 | 2025-04-28 |
| `qwen/qwen4-35b-a3b` | Qwen4 35B-A3B | 1048576 | 65536 | text, image, video | yes | yes | 0.06 | 0.36 | 2026-12-04 |
| `qwen/qwen3.8-omni-flash` | Qwen3.8 Omni Flash | 1000000 | 131072 | text, image, audio, video | yes | yes | 0.15 | 0.47 | 2026-09-17 |
| `qwen/qwen3.5-plus-20260420` | Qwen3.5 Plus 2026-04-20 | 1000000 | 65536 | text, image, video | yes | yes | 0.3 | 1.8 | 2026-04-27 |
| `qwen/qwen3.5-27b` | Qwen3.5 27B | 262144 | 81920 | text, image, video | yes | yes | 0.26 | 2.6 | 2026-02-23 |
| `qwen/qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 1000000 | 131072 | text | yes | yes | 2 | 6 | 2026-08-12 |
| `qwen/qwen3.8-max-prime` | Qwen 3.8 Max Prime | 1000000 | 131072 | text, image, video | yes | yes | 4 | 12 | 2026-09-23 |
| `qwen/qwen3.5-122b-a10b` | Qwen3.5 122B-A10B | 262144 | 65536 | text, image, video | yes | yes | 0.26 | 2.08 | 2026-02-23 |
| `qwen/qwen-2.5-coder-32b-instruct` | Qwen2.5-Coder-32B-Instruct | 32768 | 8192 | text | no | no | 0.66 | 1 | 2024-11-12 |
| `qwen/qwen3.5-flash-02-23` | Qwen3.5-Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.065 | 0.26 | 2026-02-25 |
| `qwen/qwen3-32b` | Qwen3 32B | 131072 | 16384 | text | yes | yes | 0.08 | 0.28 | 2025-04-28 |
| `qwen/qwen3.6-flash` | Qwen3.6 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.1875 | 1.125 | 2026-04-27 |
| `qwen/qwen3-14b` | Qwen3 14B | 40960 | 16384 | text | yes | yes | 0.12 | 0.24 | 2025-04-28 |
| `qwen/qwen3.7-flash` | Qwen3.7 Flash | 1000000 | 65536 | text, image, video | yes | yes | 0.03 | 0.13 | 2026-07-15 |
| `qwen/qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `qwen/qwen-plus` | Qwen Plus | 1000000 | 32768 | text | yes | no | 0.26 | 0.78 | 2024-01-25 |
| `qwen/qwen3-coder-flash` | Qwen3 Coder Flash | 1000000 | 65536 | text | yes | no | 0.195 | 0.975 | 2025-07-28 |
| `qwen/qwen3-coder-next` | Qwen3 Coder Next | 262144 | 65536 | text | yes | no | 0.12 | 0.8 | 2026-02-03 |
| `qwen/qwen3-vl-8b-instruct` | Qwen3 VL 8B Instruct | 262144 | 32768 | image, text | yes | no | 0.25 | 0.75 | 2025-10-15 |
| `qwen/qwen3.5-9b` | Qwen3.5 9B | 262144 | 40960 | text, image, video | yes | yes | 0.083 | 0.122 | 2026-02-23 |
| `qwen/qwen3-coder` | Qwen3 Coder 480B A35B | 262144 | 65536 | text | yes | no | 0.3 | 1 | 2025-07-22 |
| `qwen/qwen3.6-35b-a3b` | Qwen3.6 35B-A3B | 262144 | 65536 | text, image, video | yes | yes | 0.12 | 0.9 | 2026-04-17 |
| `qwen/qwen-2.5-72b-instruct` | Qwen2.5 72B Instruct | 32768 | 16384 | text | yes | no | 0.36 | 0.4 | 2024-09-19 |
| `qwen/qwen3.8-max-0902` | Qwen3.8 Max 0902 | 1000000 | 131072 | text, image, video | yes | yes | 2 | 6 | 2026-09-02 |
| `qwen/qwen2.5-vl-72b-instruct` | Qwen2.5-VL 72B Instruct | 128000 | 8192 | text, image | no | no | 0.8 | 1 | 2025-01-26 |
| `cognitivecomputations/dolphin-mistral-24b-venice-edition` | Uncensored | 128000 | 8192 | text | no | no | 0.2 | 0.9 | 2025-07-09 |
| `anthropic/claude-sonnet-5.5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `anthropic/claude-opus-4.5` | Claude Opus 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `anthropic/claude-opus-4.8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-opus-4.1` | Claude Opus 4.1 (latest) | 200000 | 32000 | text, image, pdf | yes | yes | 15 | 75 | 2025-08-05 |
| `anthropic/claude-fable-5.2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `anthropic/claude-opus-4.7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `anthropic/claude-haiku-5.5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `anthropic/claude-sonnet-4.6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `anthropic/claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `anthropic/claude-sonnet-4.5` | Claude Sonnet 4.5 (latest) | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `anthropic/claude-opus-4.6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-fable-5.1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `anthropic/claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic/claude-haiku-4.5` | Claude Haiku 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |
| `sakana/fugu-max` | Fugu Max | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 6 | 2026-09-11 |
| `sakana/fugu-ultra-v2` | Fugu Ultra v2 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-09-11 |
| `sakana/sakana-namazu` | Sakana Namazu | 262144 | 65536 | text, image, pdf | yes | yes | 1.9 | 6 | 2026-08-03 |
| `sakana/fugu-ultra` | Fugu Ultra | 1000000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-06-15 |
| `perplexity/sonar-deep-research` | Sonar Deep Research | 128000 | 115200 | text | no | yes | 2 | 8 | 2025-03-07 |
| `perplexity/sonar-reasoning-pro` | Sonar Reasoning Pro | 128000 | 115200 | text, image | no | yes | 2 | 8 | 2025-03-07 |
| `perplexity/sonar-pro` | Sonar Pro | 200000 | 8000 | text, image | no | no | 3 | 15 | 2025-03-07 |
| `perplexity/sonar` | Sonar | 127072 | 114364 | text, image | no | no | 1 | 1 | 2025-01-27 |
| `perplexity/sonar-pro-search` | Sonar Pro Search | 200000 | 8000 | text, image | no | yes | 3 | 15 | 2025-10-30 |
| `liquid/lfm-3-1.7b` | LFM3-1.7B | 262144 | 8192 | text | yes | yes | 0.08 | 0.2 | 2026-10-27 |
| `liquid/lfm-3-1.7b:free` | LFM3-1.7B (free) | 262144 | 8192 | text | yes | yes | 0 | 0 | 2026-10-27 |
| `liquid/lfm-2.5-24b-a2b` | LFM2.5-24B-A2B | 128000 | 8192 | text | yes | yes | 0.05 | 0.7 | 2026-10-13 |
| `thinkingmachines/inkling-2-small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-05 |
| `thinkingmachines/inkling` | Inkling | 1048576 | 524288 | text, image, audio | yes | yes | 1 | 4.05 | 2026-07-15 |
| `thinkingmachines/inkling-2-mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.06 | 0.24 | 2026-11-20 |
| `thinkingmachines/inkling-small` | Inkling Small | 524288 | 262144 | text, image, audio | yes | yes | 0.45 | 1.2 | 2026-07-30 |
| `particle-ai/particle-1` | Particle-1 | 1048576 | 131072 | text, image | yes | yes | 0.07 | 0.5 | 2026-10-28 |
| `particle-ai/particle-1:free` | Particle-1 (free) | 1048576 | 131072 | text, image | yes | yes | 0 | 0 | 2026-10-28 |
| `anthropic/claude-3.5-sonnet` | anthropic/claude-3.5-sonnet | 200000 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `OPENROUTER_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://openrouter.ai/api/v1`; `OPENROUTER_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
