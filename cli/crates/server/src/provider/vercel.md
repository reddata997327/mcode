# Vercel AI Gateway

- **id** `vercel`
- **kind** `openai` — `POST https://ai-gateway.vercel.sh/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://ai-gateway.vercel.sh/v1`
- **base override** `VERCEL_BASE_URL`
- **models endpoint** `GET /models`
- **key** `AI_GATEWAY_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 293 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `morph/morph-v3-large` | Morph V3 Large | 81920 | 16384 | text | no | no | 0.9 | 1.9 | 2025-07-07 |
| `morph/morph-v3-fast` | Morph V3 Fast | 81920 | 16384 | text | no | no | 0.8 | 1.2 | 2025-07-07 |
| `spacexai/grok-4.20-multi-agent-beta` | Grok 4.20 Multi Agent Beta | 2000000 | 2000000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-11 |
| `spacexai/grok-4.20-reasoning-beta` | Grok 4.20 Beta Reasoning | 2000000 | 2000000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-11 |
| `spacexai/grok-4.20-non-reasoning-beta` | Grok 4.20 Beta Non-Reasoning | 2000000 | 2000000 | text, image, pdf | yes | no | 1.25 | 2.5 | 2026-03-11 |
| `spacexai/grok-4.20-reasoning` | Grok 4.20 Reasoning | 2000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-09 |
| `spacexai/grok-4.20-multi-agent` | Grok 4.20 Multi-Agent | 2000000 | 2000000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-03-10 |
| `spacexai/grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image, pdf | yes | yes | 2 | 6 | 2026-07-08 |
| `spacexai/grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `spacexai/grok-4.20-non-reasoning` | Grok 4.20 Non-Reasoning | 2000000 | 30000 | text, image, pdf | yes | no | 1.25 | 2.5 | 2026-03-09 |
| `spacexai/grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `spacexai/grok-4.3` | Grok 4.3 | 1000000 | 30000 | text, image, pdf | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `meta/muse-spark-1.2-contributor` | Muse Spark 1.2 Contributor | 1048576 | 1048576 | text, image, pdf | yes | yes | 0.1 | 0.2 | 2026-08-05 |
| `meta/muse-ember` | Muse Ember | 1048576 | 524288 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-11-09 |
| `meta/muse-wonder-1.0` | Muse Wonder | 1048576 | 131072 | text, image, pdf | yes | yes | 4 | 20 | 2026-10-12 |
| `meta/muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, pdf | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `meta/llama-3.1-70b` | Llama 3.1 70B Instruct | 128000 | 8192 | text | yes | no | 0.72 | 0.72 | 2024-07-23 |
| `meta/llama-3.1-8b` | Llama 3.1 8B Instruct | 128000 | 8192 | text | yes | no | 0.22 | 0.22 | 2024-07-23 |
| `meta/muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `meta/llama-4-maverick` | Llama-4-Maverick-17B-128E-Instruct-FP8 | 128000 | 8192 | text, image | yes | no | 0.24 | 0.97 | 2025-04-05 |
| `meta/llama-3.3-70b` | Llama-3.3-70B-Instruct | 128000 | 8192 | text | yes | no | 0.72 | 0.72 | 2024-12-06 |
| `meta/llama-4-scout` | Llama-4-Scout-17B-16E-Instruct-FP8 | 128000 | 8192 | text, image | yes | no | 0.17 | 0.66 | 2025-04-05 |
| `meta/muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, pdf | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `meta/muse-spark-1.3-contributor` | Muse Spark 1.3 Contributor | 1048576 | 1048576 | text, image, pdf | yes | yes | 0.1 | 0.2 | 2026-09-02 |
| `meta/muse-spark-1.1` | Muse Spark 1.1 | 1048576 | 131072 | text, image, pdf | yes | yes | 1.25 | 4.25 | 2026-04-08 |
| `meta/muse-glimmer-30b` | Muse Glimmer 30B | 131072 | 131072 | text, image | yes | yes | 0.35 | 1.5 | 2026-08-10 |
| `moonshotai/kimi-k2.7-code` | Kimi K2.7 Code | 256000 | 32768 | text, image, pdf | yes | yes | 0.95 | 4 | 2026-06-12 |
| `moonshotai/kimi-k3-fast` | Kimi K3 Fast | 1000000 | 1000000 | text, image, pdf | yes | yes | 6 | 22.5 | 2026-07-16 |
| `moonshotai/kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image | yes | yes | 4 | 20 | 2026-10-23 |
| `moonshotai/kimi-k2` | Kimi K2 Instruct | 131072 | 98304 | text | yes | no | 0.57 | 2.3 | 2025-07-11 |
| `moonshotai/kimi-k3` | Kimi K3 | 1000000 | 131072 | text, image, pdf | yes | yes | 3 | 15 | 2026-07-16 |
| `moonshotai/kimi-k2.5` | Kimi K2.5 | 256000 | 256000 | text, image | yes | yes | 0.6 | 3 | 2026-01-27 |
| `moonshotai/kimi-k3.1-pro` | Kimi K3.1 Pro | 1000000 | 262144 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `moonshotai/kimi-k2.7-code-highspeed` | Kimi K2.7 Code High Speed | 262144 | 32768 | text, image, pdf | yes | yes | 1.9 | 8 | 2026-06-12 |
| `moonshotai/kimi-k2.6` | Kimi K2.6 | 262000 | 262000 | text, image | yes | yes | 0.95 | 4 | 2026-04-20 |
| `xiaomi/mimo-v2.6-pro` | MiMo V2.6 Pro | 1048576 | 131072 | text, image | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `xiaomi/mimo-v2.6-pro-ultraspeed` | MiMo V2.6 Pro UltraSpeed | 1048576 | 131072 | text, image | yes | yes | 4.35 | 8.7 | 2026-09-22 |
| `xiaomi/mimo-v2.6-flash` | MiMo V2.6 Flash | 1048576 | 131072 | text, image | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `stepfun/step-3.7-flash` | Step 3.7 Flash | 256000 | 256000 | text, image | yes | yes | 0.2 | 1.15 | 2026-05-29 |
| `stepfun/step-5-preview` | Step 5 Preview | 1000000 | 65536 | text, image | yes | yes | 1 | 2.7 | 2026-09-16 |
| `stepfun/step-5` | Step 5 | 1000000 | 64000 | text, image | yes | yes | 1 | 2.7 | 2026-12-01 |
| `stealth/tinsel-alpha` | Tinsel Alpha | 1048576 | 1048576 | text, image, pdf | yes | yes | 0 | 0 | 2026-12-04 |
| `stealth/glyph-cluster` | Glyph Cluster | 256000 | 256000 | text | yes | yes | 0 | 0 | 2026-10-07 |
| `meituan/longcat-2.5` | LongCat 2.5 | 1048576 | 131072 | text, image | yes | yes | 0.3 | 1.2 | 2026-11-02 |
| `mistral/codestral` | Codestral (latest) | 128000 | 4000 | text | yes | no | 0.3 | 0.9 | 2024-05-29 |
| `mistral/ministral-14b` | Ministral 14B | 262144 | 256000 | text, image, pdf | yes | no | 0.2 | 0.2 | 2025-12-02 |
| `mistral/ministral-8b` | Ministral 8B (latest) | 262144 | 4000 | text, image | yes | no | 0.15 | 0.15 | 2024-10-16 |
| `mistral/mistral-small` | Mistral Small (latest) | 262144 | 4000 | text, image | yes | no | 0.15 | 0.6 | 2026-03-16 |
| `mistral/mistral-medium-3.5` | Mistral Medium Latest | 262144 | 256000 | text, image | yes | yes | 1.5 | 7.5 | 2026-04-28 |
| `mistral/ministral-3b` | Ministral 3B (latest) | 131072 | 4000 | text, image | yes | no | 0.1 | 0.1 | 2024-10-16 |
| `mistral/mistral-large-4` | Mistral Large 4 | 1048576 | 262144 | text, image | yes | yes | 0.7 | 2.1 | 2026-10-05 |
| `mistral/mistral-nemo` | Mistral Nemo | 131072 | 128000 | text | yes | no | 0.029 | 0.03 | 2024-07-18 |
| `mistral/mistral-large-3` | Mistral Large 3 | 262144 | 256000 | text, image | yes | no | 0.5 | 1.5 | 2025-12-02 |
| `google/gemini-nano-banana-2.1` | Gemini Nano Banana 2.1 | 131072 | 32768 | text, image | no | yes | 1.5 | 7.5 | 2026-10-06 |
| `google/gemini-4-argon` | Gemini 4 Argon | 1000000 | 65536 | text, image, pdf | yes | yes | 4 | 20 | 2026-10-13 |
| `google/gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1000000 | 65000 | text, image, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `google/gemini-2.5-flash` | Gemini 2.5 Flash | 1000000 | 65535 | text, image, pdf | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `google/gemini-3.7-flash` | Gemini 3.7 Flash | 1000000 | 65535 | text, image, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `google/gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 131072 | text, image, pdf | yes | yes | 0.14 | 0.4 | 2026-04-02 |
| `google/gemini-3.8-flash` | Gemini 3.8 Flash | 1000000 | 65535 | text, image, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `google/gemini-2.5-flash-lite` | Gemini 2.5 Flash Lite | 1048576 | 65535 | text, image, pdf | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `google/gemini-4-carbon` | Gemini 4 Carbon | 1000000 | 65536 | text, image, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `google/gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1000000 | 64000 | text, image, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-4-neon-fast` | Gemini 4 Neon (Fast) | 1000000 | 65536 | text, image, pdf | yes | yes | 5.4 | 27 | 2026-11-18 |
| `google/gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1000000 | 65000 | text, image, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `google/gemini-3-flash` | Gemini 3 Flash | 1000000 | 65000 | text, image, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `google/gemini-3.6-flash` | Gemini 3.6 Flash | 1000000 | 64000 | text, image, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `google/gemini-4-hydrogen` | Gemini 4 Hydrogen | 1000000 | 65536 | text, image, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `google/gemini-3.5-flash` | Gemini 3.5 Flash | 1000000 | 64000 | text, image, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `google/gemini-3.8-live-extended-thinking` | Gemini 3.8 Live Extended Thinking | 131072 | 65536 | text, audio | yes | no | 0.75 | 4.5 | 2026-09-15 |
| `google/gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262144 | 131072 | text, image, pdf | yes | yes | 0.15 | 0.6 | 2026-04-02 |
| `google/gemini-3.8-live` | Gemini 3.8 Live | 131072 | 65536 | text, audio | yes | no | 0.75 | 4.5 | 2026-09-15 |
| `google/gemini-2.5-pro` | Gemini 2.5 Pro | 1048576 | 65535 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-06-17 |
| `google/gemini-4-neon` | Gemini 4 Neon | 1000000 | 65536 | text, image, pdf | yes | yes | 3 | 15 | 2026-11-18 |
| `amazon/nova-lite` | Nova Lite | 300000 | 8192 | text, image, pdf | yes | no | 0.06 | 0.24 | 2024-12-03 |
| `amazon/nova-pro` | Nova Pro | 300000 | 8192 | text, image, pdf | yes | no | 0.8 | 3.2 | 2024-12-03 |
| `amazon/nova-2-lite` | Nova 2 Lite | 1000000 | 65535 | text, image, pdf | yes | yes | 0.33 | 2.75 | 2025-12-02 |
| `amazon/nova-micro` | Nova Micro | 128000 | 8192 | text | yes | no | 0.035 | 0.14 | 2024-12-03 |
| `amazon/ergo-1.0` | Ergo 1.0 | 1048576 | 131072 | text | yes | yes | 1 | 3 | 2026-12-01 |
| `reflection/beam-contributor` | Beam 1.0 Contributor | 1048576 | 131072 | text | yes | yes | 0 | 0 | 2026-12-01 |
| `reflection/beam` | Beam 1.0 | 1048576 | 131072 | text | yes | yes | 0.125 | 0.4 | 2026-10-05 |
| `nvidia/nemotron-nano-12b-v2-vl` | Nvidia Nemotron Nano 12B V2 VL | 131072 | 128000 | text, image | yes | yes | 0.2 | 0.6 | 2025-10-28 |
| `nvidia/nemotron-3-super-120b-a12b` | NVIDIA Nemotron 3 Super 120B A12B | 256000 | 32000 | text | yes | yes | 0.15 | 0.65 | 2026-03-11 |
| `nvidia/nemotron-3.5-lightning-free` | Nemotron 3.5 Lightning Free | 1000000 | 65000 | text | yes | yes | 0 | 0 | 2026-08-11 |
| `nvidia/nemotron-3.5-super-vl` | NVIDIA Nemotron 3.5 Super VL | 1048576 | 8192 | text, image | yes | yes | 0.2 | 0.5 | 2026-10-15 |
| `nvidia/nemotron-nano-9b-v2` | Nvidia Nemotron Nano 9B V2 | 131072 | 131072 | text | yes | yes | 0.06 | 0.23 | 2025-08-18 |
| `nvidia/nemotron-3.5-lightning` | Nemotron 3.5 Lightning 30B | 262144 | 131072 | text | yes | yes | 0.06 | 0.16 | 2026-08-11 |
| `nvidia/nemotron-3-ultra-550b-a55b` | Nemotron 3 Ultra | 1000000 | 65000 | text | yes | yes | 0.6 | 2.4 | 2026-06-04 |
| `inference-net/schematron-v2-small` | Schematron V2 Small | 128000 | 4096 | text | no | no | 0.05 | 0.23 | 2026-04-16 |
| `inference-net/schematron-v2-turbo` | Schematron V2 Turbo | 128000 | 8192 | text | no | no | 0.03 | 0.15 | 2026-04-16 |
| `voyage/voyage-finance-2` | voyage-finance-2 | 32000 | 8192 | text | no | no | - | - | 2024-06-03 |
| `voyage/voyage-code-2` | voyage-code-2 | 16000 | 8192 | text | no | no | - | - | 2024-01-01 |
| `voyage/voyage-3.5` | voyage-3.5 | 32000 | 8192 | text | no | no | - | - | 2025-05-20 |
| `voyage/voyage-4-lite` | voyage-4-lite | 32000 | 8192 | text | no | no | - | - | 2026-01-15 |
| `voyage/voyage-3-large` | voyage-3-large | 32000 | 8192 | text | no | no | - | - | 2025-01-07 |
| `voyage/voyage-4-large` | voyage-4-large | 32000 | 8192 | text | no | no | - | - | 2026-01-15 |
| `voyage/voyage-law-2` | voyage-law-2 | 16000 | 8192 | text | no | no | - | - | 2024-04-15 |
| `voyage/voyage-code-3` | voyage-code-3 | 32000 | 8192 | text | no | no | - | - | 2024-12-04 |
| `voyage/voyage-4` | voyage-4 | 32000 | 8192 | text | no | no | - | - | 2026-01-15 |
| `voyage/voyage-3.5-lite` | voyage-3.5-lite | 32000 | 8192 | text | no | no | - | - | 2025-05-20 |
| `scaledown/toolcall` | Toolcall | 1000000 | 8192 | text | yes | no | 0 | 0 | 2026-12-01 |
| `scaledown/scaledown-summarize-1` | Summarize-1 | 1000000 | 1000 | text | no | no | 0.05 | 0 | 2026-10-20 |
| `scaledown/scaledown-extract-1` | Extract-1 | 1000000 | 1000000 | text | no | no | 0.05 | 0 | 2026-10-20 |
| `scaledown/extract-1` | Extract-1 | 1000000 | 8192 | text, image, pdf | no | no | 0.05 | 0 | 2026-10-20 |
| `inception/mercury-3` | Mercury 3 | 1000000 | 131072 | text | yes | yes | 0.1 | 0.35 | 2026-10-19 |
| `recursive/flint-v1.1` | Flint v1.1 | 262144 | 262144 | text | yes | yes | 0 | 0 | 2026-12-02 |
| `quiverai/arrow-2-telos` | Arrow 2 Telos | 131072 | 65536 | text, image | yes | yes | 6 | 30 | 2026-09-16 |
| `quiverai/arrow-2` | Arrow 2 | 131072 | 65536 | text, image | yes | yes | 4 | 20 | 2026-09-16 |
| `openai/gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-5.2-codex` | GPT-5.2-Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-4.1-nano` | GPT-4.1 nano | 1047576 | 32768 | text, image, pdf | yes | no | 0.1 | 0.4 | 2025-04-14 |
| `openai/gpt-4.1-mini-fast` | GPT-4.1 mini (Fast) | 1047576 | 32768 | text, image, pdf | yes | no | 0.7 | 2.8 | 2025-04-14 |
| `openai/gpt-6-astra-fast` | GPT-6 Astra (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 20 | 100 | 2026-09-04 |
| `openai/gpt-realtime-2` | gpt-realtime-2 | 128000 | 32000 | text, audio | yes | no | 4 | 24 | 2026-05-07 |
| `openai/gpt-5.4-mini-fast` | GPT 5.4 Mini (Fast) | 400000 | 128000 | text, image, pdf | yes | yes | 1.5 | 9 | 2026-03-17 |
| `openai/gpt-5-mini-fast` | GPT-5 mini (Fast) | 400000 | 128000 | text, image, pdf | yes | yes | 0.45 | 3.6 | 2025-08-07 |
| `openai/gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-realtime-1.5` | GPT-Realtime-1.5 | 32000 | 4096 | text, audio | yes | no | 4 | 16 | 2026-02-23 |
| `openai/gpt-5.4-nano` | GPT 5.4 Nano | 400000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 8192 | text | yes | yes | 0.03 | 0.14 | 2025-08-05 |
| `openai/gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `openai/gpt-5.3-codex` | GPT 5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `openai/gpt-realtime-mini` | GPT-Realtime mini | 32000 | 4096 | text, audio | yes | no | 0.6 | 2.4 | 2025-10-06 |
| `openai/gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-6.1-terra-fast` | GPT-6.1 Terra (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-10-26 |
| `openai/gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `openai/gpt-5.6-sol` | GPT 5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `openai/o3-mini` | o3-mini | 200000 | 100000 | text | yes | yes | 1.1 | 4.4 | 2024-12-20 |
| `openai/gpt-6.1-sol-fast` | GPT-6.1 Sol (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-29 |
| `openai/gpt-6.2-sol-fast` | GPT-6.2 Sol (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-11-17 |
| `openai/gpt-5-pro` | GPT-5 pro | 400000 | 272000 | text, image, pdf | yes | yes | 15 | 120 | 2025-10-06 |
| `openai/gpt-5.1-codex-max` | GPT 5.1 Codex Max | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.1-codex` | GPT-5.1-Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.1-thinking-fast` | GPT 5.1 Thinking (Fast) | 400000 | 128000 | text, image, pdf | yes | yes | 2.5 | 20 | 2025-11-12 |
| `openai/o3-pro` | o3 Pro | 200000 | 100000 | text, image, pdf | yes | yes | 20 | 80 | 2025-06-10 |
| `openai/gpt-4o-mini` | GPT-4o mini | 128000 | 16384 | text, image, pdf | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `openai/gpt-5.4-pro` | GPT 5.4 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-03-05 |
| `openai/gpt-realtime-2.1` | gpt-realtime-2.1 | 128000 | 32000 | text, audio | yes | yes | 4 | 24 | 2026-07-06 |
| `openai/gpt-5.6-luna` | GPT 5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-5` | GPT-5 | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-08-07 |
| `openai/gpt-6-luna-fast` | GPT-6 Luna (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1 | 2026-09-22 |
| `openai/gpt-5.5` | GPT 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `openai/gpt-5-codex` | GPT-5-Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-09-15 |
| `openai/gpt-5.5-fast` | GPT 5.5 (Fast) | 1000000 | 128000 | text, image, pdf | yes | yes | 12.5 | 75 | 2026-04-23 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 131072 | 131072 | text | yes | yes | 0.1 | 0.5 | 2025-08-05 |
| `openai/gpt-5.4-mini` | GPT 5.4 Mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `openai/gpt-4o-fast` | GPT-4o (Fast) | 128000 | 16384 | text, image, pdf | yes | no | 4.25 | 17 | 2024-05-13 |
| `openai/o1` | o1 | 200000 | 100000 | text, image, pdf | yes | yes | 15 | 60 | 2024-12-05 |
| `openai/gpt-5.6-luna-fast` | GPT 5.6 Luna (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 0.4 | 2.4 | 2026-07-09 |
| `openai/gpt-5.4` | GPT 5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `openai/gpt-4.1-mini` | GPT-4.1 mini | 1047576 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `openai/gpt-5.6-sol-fast` | GPT 5.6 Sol (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-07-09 |
| `openai/gpt-6-sol-fast` | GPT-6 Sol (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `openai/gpt-5.1-codex-mini` | GPT-5.1 Codex mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.25 | 2 | 2025-11-13 |
| `openai/gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.25 | 2 | 2025-08-07 |
| `openai/o3` | o3 | 200000 | 100000 | text, image, pdf | yes | yes | 2 | 8 | 2025-04-16 |
| `openai/gpt-4o-mini-fast` | GPT-4o mini (Fast) | 128000 | 16384 | text, image, pdf | yes | no | 0.25 | 1 | 2024-07-18 |
| `openai/o4-mini` | o4-mini | 200000 | 100000 | text, image, pdf | yes | yes | 1.1 | 4.4 | 2025-04-16 |
| `openai/gpt-5.2-fast` | GPT 5.2 (Fast) | 400000 | 128000 | text, image, pdf | yes | yes | 3.5 | 28 | 2025-12-11 |
| `openai/gpt-5.6-terra-fast` | GPT 5.6 Terra (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 24 | 2026-07-09 |
| `openai/o3-fast` | o3 (Fast) | 200000 | 100000 | text, image, pdf | yes | yes | 3.5 | 14 | 2025-04-16 |
| `openai/gpt-5.2-pro` | GPT 5.2  | 400000 | 128000 | text, image, pdf | yes | yes | 21 | 168 | 2025-12-11 |
| `openai/gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `openai/gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-5.1-thinking` | GPT 5.1 Thinking | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-11-12 |
| `openai/gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image, pdf | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `openai/gpt-4o` | GPT-4o | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-05-13 |
| `openai/gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `openai/gpt-5.5-pro` | GPT 5.5 Pro | 1000000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `openai/gpt-4.1-fast` | GPT-4.1 (Fast) | 1047576 | 32768 | text, image, pdf | yes | no | 3.5 | 14 | 2025-04-14 |
| `openai/gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `openai/gpt-5.6-terra` | GPT 5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `openai/gpt-live-1` | GPT-Live 1 | 131072 | 8192 | text, audio | yes | no | - | - | 2026-09-10 |
| `openai/gpt-5.3-codex-fast` | GPT 5.3 Codex (Fast) | 400000 | 128000 | text, image, pdf | yes | yes | 3.5 | 28 | 2026-02-05 |
| `openai/gpt-5-fast` | GPT-5 (Fast) | 400000 | 128000 | text, image, pdf | yes | yes | 2.5 | 20 | 2025-08-07 |
| `openai/gpt-5.4-fast` | GPT 5.4 (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-03-05 |
| `openai/gpt-6.2-astra-fast` | GPT-6.2 Astra (Fast) | 1050000 | 128000 | text, image, pdf | yes | yes | 16 | 80 | 2026-11-17 |
| `zai/glm-5.1` | GLM 5.1 | 202800 | 64000 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `zai/glm-4.7-flashx` | GLM 4.7 FlashX | 200000 | 128000 | text | yes | yes | 0.06 | 0.4 | 2026-01-19 |
| `zai/glm-4.5v` | GLM 4.5V | 66000 | 16000 | text, image | yes | yes | 0.6 | 1.8 | 2025-08-11 |
| `zai/glm-5.3-flashx` | GLM 5.3 FlashX | 1000000 | 131072 | text, image | yes | yes | 0.37 | 1.25 | 2026-09-18 |
| `zai/glm-5.2-fast` | GLM 5.2 Fast | 1000000 | 128000 | text | yes | yes | 2.8 | 8.8 | 2026-06-13 |
| `zai/glm-5` | GLM-5 | 202800 | 131100 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `zai/glm-4.5-air` | GLM 4.5 Air | 128000 | 96000 | text | yes | yes | 0.2 | 1.1 | 2025-07-28 |
| `zai/glm-5.3-flash` | GLM 5.3 Flash | 1000000 | 131000 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai/glm-4.6` | GLM 4.6 | 200000 | 96000 | text | yes | yes | 0.6 | 2.2 | 2025-09-30 |
| `zai/glm-4.7-flash` | GLM 4.7 Flash | 200000 | 131000 | text | yes | yes | 0.07 | 0.4 | 2026-01-19 |
| `zai/glm-5.3` | GLM 5.3 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `zai/glm-4.5` | GLM 4.5 | 128000 | 96000 | text | yes | yes | 0.6 | 2.2 | 2025-07-28 |
| `zai/glm-5-turbo` | GLM 5 Turbo | 202800 | 131072 | text | yes | yes | 1.2 | 4 | 2026-03-16 |
| `zai/glm-5.2` | GLM 5.2 | 1000000 | 128000 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `zai/glm-5.4` | GLM 5.4 | 1048576 | 262144 | text, image | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `zai/glm-5.3-fast` | GLM 5.3 Fast | 1048576 | 262144 | text | yes | yes | 2.1 | 6.6 | 2026-08-14 |
| `zai/glm-5.3-flashx-legal` | GLM 5.3 FlashX Legal | 1000000 | 131072 | text, image | yes | yes | 0.37 | 1.25 | 2026-11-02 |
| `zai/glm-4.7` | GLM 4.7 | 200000 | 120000 | text | yes | yes | 0.6 | 2.2 | 2025-12-22 |
| `zai/glm-5v-turbo` | GLM 5V Turbo | 200000 | 128000 | text, image, pdf | yes | yes | 1.2 | 4 | 2026-04-01 |
| `subquadratic/subq-savant-1.4` | SubQ Savant 1.4 | 4194304 | 4194304 | text, image, pdf | yes | yes | 0 | 0 | 2026-12-02 |
| `paperinstruments/ultramarine-1-flash` | Ultramarine 1 Flash | 1048576 | 131000 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-12 |
| `minimax/minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1000000 | 524288 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `minimax/minimax-m2.7` | Minimax M2.7 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `minimax/minimax-m2.1` | MiniMax M2.1 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2025-12-23 |
| `minimax/minimax-m2.5` | MiniMax M2.5 | 1000000 | 8192 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `minimax/minimax-m3` | MiniMax M3 | 1000000 | 524288 | text, image, pdf | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `minimax/minimax-m4` | MiniMax M4 | 1000000 | 262144 | text, image | yes | yes | 0.8 | 3.1 | 2026-12-03 |
| `bytedance/seed-2.1-turbo` | Seed 2.1 Turbo | 262144 | 256000 | text, image | yes | yes | 0.5 | 2.5 | 2026-06-23 |
| `fireworks/ember-1` | Ember-1 | 1048576 | 131072 | text, image | yes | yes | 3 | 15 | 2026-09-22 |
| `inclusionai/ling-3.0-flash-vl` | Ling 3.0 Flash VL | 256000 | 32000 | text, image | yes | yes | 0.075 | 0.22 | 2026-09-10 |
| `inclusionai/ling-3.0-flash-sante` | Ling 3.0 Flash Sante | 256000 | 32000 | text | yes | yes | 0.075 | 0.22 | 2026-09-04 |
| `inclusionai/ling-3.0-flash-fin` | Ling 3.0 Flash Fin | 256000 | 32000 | text | yes | yes | 0.075 | 0.22 | 2026-08-27 |
| `inclusionai/ling-3.1-flash` | Ling 3.1 Flash | 262144 | 32768 | text | yes | yes | 0.3 | 0.9 | 2026-09-29 |
| `inclusionai/ling-3.0-flash` | Ling 3.0 Flash | 256000 | 32000 | text | yes | yes | 0.021 | 0.063 | 2026-07-23 |
| `inclusionai/ling-3.1-flash-1019` | Ling 3.1 Flash 1019 | 1000000 | 262144 | text | yes | yes | 0.3 | 0.9 | 2026-10-30 |
| `cohere/command-a` | Command A | 256000 | 8000 | text | yes | no | 2.5 | 10 | 2025-03-13 |
| `elorian/glimpse` | Glimpse | 220000 | 4096 | text, image | no | yes | 0.6 | 3 | 2026-10-16 |
| `humansand/ampersand-v0.1` | Ampersand v0.1 | 1000000 | 32768 | text | yes | yes | 1 | 5.2 | 2026-11-06 |
| `interfaze/interfaze-beta` | Interfaze Beta | 1000000 | 32000 | text, image, pdf | yes | yes | 1.5 | 3.5 | 2025-10-07 |
| `particle/particle-1` | Particle-1 | 1048576 | 1048576 | text, image | yes | yes | 0.125 | 0.5 | 2026-10-28 |
| `callstack/apex` | Apex | 262144 | 131072 | text, image | yes | yes | 0.5 | 3 | 2026-10-08 |
| `tencent/hy4-flash` | Tencent Hy4 Flash | 1024000 | 64000 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `tencent/hy4-preview` | Tencent Hy4 Preview | 1024000 | 64000 | text | yes | yes | 0.834 | 2.501 | 2026-08-28 |
| `tencent/hy3` | Hy3 | 262144 | 128000 | text | yes | yes | 0.14 | 0.58 | 2026-07-06 |
| `tencent/hy-mt2-plus` | Tencent Hy-MT2-Plus | 8000 | 4000 | text | no | no | 0.074 | 0.295 | 2026-06-12 |
| `tencent/hy-mt2-lite` | Tencent Hy-MT2-Lite | 8000 | 4000 | text | no | no | 0.044 | 0.177 | 2026-06-12 |
| `tencent/hy4` | Tencent Hy4 | 1024000 | 64000 | text, image | yes | yes | 0.417 | 1.2505 | 2026-11-04 |
| `tencent/hy-mt2-pro` | Tencent Hy-MT2-Pro | 8000 | 4000 | text | no | no | 0.074 | 0.295 | 2026-05-21 |
| `mixedbread/toast-1` | Toast 1 | 131000 | 4000 | text | yes | no | 0.3 | 0.72 | 2026-08-13 |
| `deepseek/deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1000000 | 384000 | text | yes | yes | 0.13 | 0.26 | 2026-07-31 |
| `deepseek/deepseek-v4.1-flash-1017-ultrafast` | DeepSeek V4.1 Flash 1017 Ultrafast | 1048576 | 1048576 | text, image | yes | yes | 1.2 | 4.8 | 2026-11-06 |
| `deepseek/deepseek-v3.1` | DeepSeek-V3.1 | 163840 | 128000 | text | yes | yes | 0.25 | 0.95 | 2025-08-21 |
| `deepseek/deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048600 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-08-13 |
| `deepseek/deepseek-v4-flash` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.13 | 0.26 | 2026-04-24 |
| `deepseek/deepseek-v4-pro` | DeepSeek V4 Pro | 1048600 | 384000 | text | yes | yes | 1.32 | 3.96 | 2026-04-24 |
| `deepseek/deepseek-v3.2` | DeepSeek V3.2 | 128000 | 8000 | text | yes | no | 0.62 | 1.85 | 2025-12-01 |
| `deepseek/deepseek-v4.1-flash-fast` | DeepSeek V4.1 Flash Fast | 1048576 | 32768 | text, image | yes | yes | 0.6 | 2.4 | 2026-09-10 |
| `deepseek/deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 384000 | text, image | yes | yes | 0.2156 | 0.6468 | 2026-08-21 |
| `deepseek/deepseek-r1` | DeepSeek-R1 | 128000 | 8192 | text | yes | yes | 1.35 | 5.4 | 2025-01-20 |
| `deepseek/deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 262144 | text, image, pdf | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `deepseek/deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 32768 | text, image, pdf | yes | yes | 0.3 | 1.2 | 2026-09-10 |
| `deepseek/deepseek-v4.1-flash-1017-fast` | DeepSeek V4.1 Flash 1017 Fast | 1048576 | 262144 | text, image | yes | yes | 0.6 | 2.4 | 2026-10-17 |
| `deepseek/deepseek-v3.2-thinking` | DeepSeek V3.2 Thinking | 128000 | 8000 | text | yes | yes | 0.62 | 1.85 | 2025-12-01 |
| `alibaba/qwen3.6-27b` | Qwen 3.6 27B | 256000 | 65536 | text, image, pdf | yes | yes | 0.6 | 3.6 | 2026-04-22 |
| `alibaba/qwen-3-14b` | Qwen3-14B | 40960 | 16384 | text | yes | yes | 0.12 | 0.24 | 2025-04-28 |
| `alibaba/qwen3.8-27b` | Qwen3.8 27B | 262144 | 131072 | text, image, pdf | yes | yes | 0.06 | 1.96 | 2026-08-14 |
| `alibaba/qwen3-vl-instruct` | Qwen3 VL Instruct | 262144 | 262144 | text, image | yes | no | 0.2 | 0.88 | 2025-09-23 |
| `alibaba/qwen3.7-plus` | Qwen 3.7 Plus | 1000000 | 64000 | text, image, pdf | yes | yes | 0.4 | 1.6 | 2026-06-02 |
| `alibaba/qwen4-max` | Qwen 4 Max | 1000000 | 384000 | text, image | yes | yes | 1.5 | 4.5 | 2026-11-16 |
| `alibaba/qwen3-next-80b-a3b-instruct` | Qwen3 Next 80B A3B Instruct | 262144 | 32768 | text | yes | no | 0.09 | 1.1 | 2025-09 |
| `alibaba/qwen3.5-plus` | Qwen 3.5 Plus | 1000000 | 64000 | text, image, pdf | yes | yes | 0.4 | 2.4 | 2026-02-16 |
| `alibaba/qwen3.7-max` | Qwen 3.7 Max | 991000 | 64000 | text | yes | yes | 2.5 | 7.5 | 2026-05-21 |
| `alibaba/qwen3-coder-30b-a3b` | Qwen 3 Coder 30B A3B Instruct | 262144 | 8192 | text | yes | no | 0.15 | 0.6 | 2025-07-31 |
| `alibaba/qwen3.6-plus` | Qwen 3.6 Plus | 1000000 | 64000 | text, image, pdf | yes | yes | 0.5 | 3 | 2026-04-02 |
| `alibaba/qwen4-35b-a3b` | Qwen 4 35B A3B | 1000000 | 262144 | text, image | yes | yes | 0.06 | 0.36 | 2026-12-04 |
| `alibaba/qwen3.8-omni-flash` | Qwen 3.8 Omni Flash | 1000000 | 131072 | text, image | yes | yes | 0.15 | 0.47 | 2026-09-17 |
| `alibaba/qwen3.8-2.4t-a95b` | Qwen3.8 2.4T A95B | 262144 | 131072 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `alibaba/qwen-3-32b` | Qwen 3.32B | 128000 | 8192 | text | yes | yes | 0.15 | 0.6 | 2025-04-28 |
| `alibaba/qwen3.8-max-prime` | Qwen 3.8 Max Prime | 1000000 | 131072 | text, image | yes | yes | 4 | 12 | 2026-09-23 |
| `alibaba/qwen3.8-max` | Qwen 3.8 Max | 1000000 | 128000 | text, image | yes | yes | 2 | 6 | 2026-07-19 |
| `alibaba/qwen3.5-flash` | Qwen 3.5 Flash | 1000000 | 64000 | text, image, pdf | yes | yes | 0.1 | 0.4 | 2026-02-23 |
| `alibaba/qwen3.7-flash` | Qwen 3.7 Flash | 991000 | 64000 | text, image, pdf | yes | yes | 0.03 | 0.13 | 2026-07-15 |
| `alibaba/qwen3.8-flash` | Qwen 3.8 Flash | 991000 | 128000 | text, image, pdf | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `alibaba/qwen-3-30b` | Qwen3-30B-A3B | 40960 | 16384 | text | yes | yes | 0.12 | 0.5 | 2025-04-28 |
| `alibaba/qwen3-coder-next` | Qwen3 Coder Next | 256000 | 65536 | text | yes | no | 0.5 | 1.2 | 2026-02-03 |
| `alibaba/qwen3.6-35b-a3b` | Qwen 3.6 35B A3B | 262144 | 65536 | text, image | yes | yes | 0.375 | 2.25 | 2026-04-17 |
| `alibaba/qwen3.8-max-0902` | Qwen3.8 Max 0902 | 991000 | 128000 | text, image, pdf | yes | yes | 2 | 6 | 2026-09-02 |
| `anthropic/claude-sonnet-5.5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `anthropic/claude-opus-5-fast` | Claude Opus 5 (Fast) | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-07-24 |
| `anthropic/claude-opus-4.5` | Claude Opus 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `anthropic/claude-opus-4.8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-fable-5.2-fast` | Claude Fable 5.2 (Fast) | 1000000 | 128000 | text, image, pdf | yes | yes | 16 | 80 | 2026-11-09 |
| `anthropic/claude-fable-5.2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `anthropic/claude-opus-4.7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `anthropic/claude-haiku-5.5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `anthropic/claude-sonnet-4.6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `anthropic/claude-opus-5.5-fast` | Claude Opus 5.5 (Fast) | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-09-22 |
| `anthropic/claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `anthropic/claude-sonnet-4.5` | Claude Sonnet 4.5 | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `anthropic/claude-opus-4.6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-fable-5.1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `anthropic/claude-opus-4.8-fast` | Claude Opus 4.8 (Fast) | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-05-28 |
| `anthropic/claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic/claude-haiku-4.5` | Claude Haiku 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |
| `sakana/fugu-max` | Fugu Max | 1000000 | 128000 | text, image | yes | yes | 2 | 6 | 2026-09-11 |
| `sakana/namazu` | Sakana Namazu | 256000 | 65536 | text, image, pdf | yes | yes | 1.9 | 6 | 2026-08-03 |
| `sakana/fugu-ultra-v2` | Fugu Ultra v2 | 1000000 | 128000 | text, image | yes | yes | 5 | 30 | 2026-09-11 |
| `sakana/fugu-ultra` | Fugu Ultra | 1000000 | 1000000 | text, image | yes | yes | 5 | 30 | 2026-06-15 |
| `perplexity/sonar` | Sonar | 127000 | 8000 | text, image | yes | yes | 0.25 | 2.5 | 2025-02-19 |
| `liquid/lfm2.5-24b-a2b` | LFM2.5-24B-A2B | 128000 | 8200 | text | yes | yes | 0.05 | 0.7 | 2026-10-13 |
| `thinkingmachines/inkling-2-small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.3 | 1 | 2026-11-05 |
| `thinkingmachines/inkling` | Inkling | 256000 | 256000 | text, image, pdf | yes | yes | 1 | 4.05 | 2026-07-15 |
| `thinkingmachines/inkling-2-mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.075 | 0.3 | 2026-11-20 |
| `thinkingmachines/inkling-small` | Inkling Small | 1000000 | 1000000 | text, image, pdf | yes | yes | 0.45 | 1.2 | 2026-07-30 |

## Requirements

- A key from the provider's console, exported as `AI_GATEWAY_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://ai-gateway.vercel.sh/v1`; `VERCEL_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
