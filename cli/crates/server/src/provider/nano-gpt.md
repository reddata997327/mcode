# NanoGPT

- **id** `nano-gpt`
- **kind** `openai` — `POST https://nano-gpt.com/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://nano-gpt.com/api/v1`
- **base override** `NANO_GPT_BASE_URL`
- **models endpoint** `GET /models`
- **key** `NANOGPT_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 614 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemma-4-26b-a4b-it-luminous` | Luminous Mirror | 262144 | 32768 | text, image | yes | no | 0.12 | 0.38 | 2026-07-29 |
| `auto-model` | Auto model | 1000000 | 1000000 | text | yes | no | 0 | 0 | 2025-04-16 |
| `Gemma-4-31B-Gembrain-uncensored-heretic` | Gemma 4 31B Gembrain Uncensored Heretic | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `claw-medium` | Claw Medium | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-11 |
| `gemma-4-31b-it-fabled` | Fabled | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `hermes-medium` | Hermes Medium | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-11 |
| `Gemma-4-31B-MeroMero-v2:thinking` | Gemma 4 31B MeroMero v2 Thinking | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `Gemma-4-31B-StyleTune` | Gemma 4 31B StyleTune | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `Gemma-4-31B-Agares-v1` | Gemma 4 31B Agares v1 | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `nano-gpt-help` | NanoGPT Help | 6000 | 512 | text | no | no | 0 | 0 | 2026-06-06 |
| `gemma-4-26b-a4b-it-shadowsiren` | Shadow Siren | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `holo3-35b-a3b:thinking` | Holo3-35B-A3B Thinking | 65536 | 8192 | text, image | yes | yes | 0.25 | 1.8 | 2024-01-01 |
| `Meta-Llama-3-1-8B-Instruct-FP8` | Llama 3.1 8B (decentralized) | 128000 | 16384 | text | no | no | 0.02 | 0.03 | 2024-01-01 |
| `hermes-low` | Hermes Low | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-11 |
| `hermes-high` | Hermes High | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-11 |
| `auto-model-basic` | Auto model (Basic) | 1000000 | 1000000 | text | yes | no | 9.996 | 19.992 | 2025-04-16 |
| `command-a-reasoning-08-2025` | Cohere Command A (08/2025) | 256000 | 8192 | text | no | no | 2.5 | 10 | 2025-08-21 |
| `gemma-4-31b-it-garnet` | Garnet | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `Gemma-4-31B-K1-v5` | Gemma 4 31B K1 v5 | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-02 |
| `deepseek-chat` | DeepSeek V3/Deepseek Chat | 128000 | 8192 | text | yes | no | 0.29 | 1.16 | 2025-12-01 |
| `claw-high` | Claw High | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-11 |
| `Gemma-4-31B-Gembrain-X-Core` | Gemma 4 31B Gembrain X Core | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `gemma-4-12b-it` | Gemma 4 12B Instruct | 131072 | 32768 | text, image | yes | no | 0.05 | 0.25 | 2026-06-09 |
| `doubao-seed-2-0-lite-260215` | Doubao Seed 2.0 Lite | 256000 | 32000 | text | no | no | 0.25 | 2 | 2026-02-14 |
| `gemma-4-26b-a4b-it-moonlight` | Moonlight Dusk | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `Gemma-4-31B-Novelist` | Gemma 4 31B Novelist (ArliAI) | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `fastgpt` | Web Answer | 32768 | 32768 | text | no | no | 7.5 | 7.5 | 2025-12-23 |
| `phi-4-mini-instruct` | Phi 4 Mini | 8192 | 4096 | text | no | no | 0.17 | 0.68 | 2025-02-26 |
| `phi-4-multimodal-instruct` | Phi 4 Multimodal | 128000 | 16384 | text | no | no | 0.07 | 0.11 | 2025-02-26 |
| `gemini-2.5-flash-lite` | Gemini 2.5 Flash Lite | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `auto-model-standard` | Auto model (Standard) | 1000000 | 1000000 | text | yes | no | 9.996 | 19.992 | 2025-04-16 |
| `synth-2.5-flash` | Synth 2.5 Flash Preview | 30000 | 30000 | text | no | no | 0.03 | 0.1 | 2026-09-05 |
| `Gemma-4-31B-Fabled` | Gemma 4 31B Fabled (ArliAI) | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-02 |
| `gemma-4-26b-a4b-it-opusdistill` | Opus Distill | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `longcat-2.0:thinking` | LongCat 2.0 Thinking | 1000000 | 131072 | text | yes | yes | 0.75 | 3 | 2026-06-30 |
| `gemma-4-31b-it-gemsicle` | Gemsicle | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `gemma-4-31b-it-scarlet` | Gemma 4 31B Scarlet | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-10-08 |
| `mercury-coder-small` | Mercury Coder Small | 32768 | 16384 | text | no | no | 0.25 | 1 | 2024-01-01 |
| `Qwen3.5-27B-Claude-4.6-Opus-Reasoning-Distilled-Derestricted` | Qwen3.5 27B Claude 4.6 Opus Reasoning Distilled Derestricted | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `Gemma-4-31B-SDFT-Heretic-RP` | Gemma 4 31B SDFT Heretic RP | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `universal-summarizer` | Universal Summarizer | 32768 | 32768 | text | no | no | 30 | 0 | 2025-12-23 |
| `Gemma-4-31B-Isometry-RP` | Gemma 4 31B Isometry RP | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `gemma-4-31b-it-isometry` | Isometry | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `gemma-4-26b-a4b-it-musica` | Musica | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `gemma-4-12b-it-starry-ocean` | Gemma 4 12B Starry Ocean | 131072 | 131072 | text, image | yes | yes | 0.05 | 0.25 | 2026-10-15 |
| `mistral-code-agent-latest` | Mistral Code Agent Latest | 262144 | 32768 | text | yes | no | 0.4 | 2 | 2026-06-02 |
| `doubao-seed-2-0-pro-260215` | Doubao Seed 2.0 Pro | 256000 | 128000 | text | no | no | 0.782 | 3.876 | 2026-02-14 |
| `Gemma-4-31B-Claude-4.6-Opus-Reasoning-Distilled` | Gemma 4 31B Claude 4.6 Opus Reasoning Distilled | 262144 | 16384 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-01 |
| `holo3-35b-a3b` | Holo3-35B-A3B | 65536 | 8192 | text, image | yes | yes | 0.25 | 1.8 | 2024-01-01 |
| `sarvam-105b` | Sarvam 105B | 131072 | 4096 | text | yes | yes | 0.054 | 0.2124 | 2026-02-18 |
| `gemma-4-12b-it-station-keeper` | Gemma 4 12B StationKeeper | 131072 | 32768 | text, image | yes | yes | 0.05 | 0.25 | 2026-09-09 |
| `GLM-4.6-Derestricted-v5` | GLM 4.6 Derestricted v5 | 131072 | 8192 | text | yes | yes | 0.4 | 1.5 | 2025-12-23 |
| `qwen3-vl-235b-a22b-instruct-original` | Qwen3 VL 235B A22B Instruct Original | 32768 | 32768 | text, image | yes | no | 0.3 | 1.9 | 2025-09-23 |
| `deepseek-v3-0324` | DeepSeek Chat 0324 | 128000 | 8192 | text | yes | no | 0.29 | 1.16 | 2025-03-24 |
| `claw-low` | Claw Low | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-11 |
| `venice-uncensored` | Venice Uncensored | 128000 | 8192 | text | no | no | 0.4 | 1.8 | 2025-10-01 |
| `longcat-2.0` | LongCat 2.0 | 1000000 | 131072 | text | yes | no | 0.75 | 3 | 2026-06-30 |
| `mercury-2` | Mercury 2 | 128000 | 50000 | text | yes | yes | 0.25 | 0.75 | 2026-02-24 |
| `Qwen3.5-27B-Claude-4.6-Opus-Reasoning-Distilled-Derestricted-Lite` | Qwen3.5 27B Claude 4.6 Opus Reasoning Distilled Derestricted Lite | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `gemma-4-26b-a4b-it-darksoul` | Dark Soul | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `doubao-seed-2-0-mini-260215` | Doubao Seed 2.0 Mini | 256000 | 32000 | text | no | no | 0.1 | 0.4845 | 2026-02-14 |
| `Gemma-4-31B-Animus-V14.1` | Gemma 4 31B Animus V14.1 | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `Gemma-4-26B-A4B-MeroMero` | Gemma 4 26B A4B MeroMero | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `Gemma-4-31B-Queen` | Gemma 4 31B Queen | 262144 | 16384 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-01 |
| `gemma-4-31b-it-novelist` | Novelist | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `Gemma-4-31B-MeroMero-v2` | Gemma 4 31B MeroMero v2 | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `mistral-code-latest` | Mistral Code Latest | 256000 | 32768 | text | yes | no | 0.3 | 0.9 | 2026-06-02 |
| `synth-2.5-pro` | Synth 2.5 Pro Preview | 30000 | 30000 | text | no | no | 0.1 | 0.2 | 2026-09-05 |
| `auto-model-premium` | Auto model (Premium) | 1000000 | 1000000 | text | yes | no | 9.996 | 19.992 | 2025-04-16 |
| `Gemma-4-31B-Cognitive-Unshackled` | Gemma 4 31B Cognitive Unshackled | 262144 | 16384 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-01 |
| `gemma-4-26b-a4b-it-chimerax` | Chimera X | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `gemma-4-12b-it-semancer` | Gemma 4 12B Semancer | 131072 | 32768 | text, image | yes | yes | 0.05 | 0.25 | 2026-09-09 |
| `pokee-isaac` | Pokee-Isaac 28B | 250000 | 60000 | text | yes | yes | 0.15 | 1 | 2026-08-04 |
| `Gemma-4-31B-MeroMero` | Gemma 4 31B MeroMero | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-02 |
| `gemma-4-26b-a4b-it-chimeraxheretic` | Gemma 4 26B A4B Chimera X Heretic | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-10-08 |
| `gemma-4-31b-it-gembrain` | Gembrain | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `Gemma-4-31B-DarkIdol` | Gemma 4 31B DarkIdol | 262144 | 16384 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-01 |
| `gemma-4-31b-it-darkidol` | DarkIdol | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.45 | 2026-07-29 |
| `Gemma-4-26B-A4B-MeroMero:thinking` | Gemma 4 26B A4B MeroMero Thinking | 262144 | 32768 | text, image | yes | yes | 0.12 | 0.38 | 2026-07-29 |
| `Gemma-4-31B-Dark-Gemistry` | Gemma 4 31B Dark Gemistry | 262144 | 262144 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-15 |
| `Gemma-4-31B-GarnetV2` | Gemma 4 31B Garnet V2 | 262144 | 16384 | text, image | yes | yes | 0.306 | 0.306 | 2026-05-01 |
| `doubao-seed-2-0-code-preview-260215` | Doubao Seed 2.0 Code Preview | 256000 | 128000 | text | no | no | 0.782 | 3.893 | 2026-02-14 |
| `meta-llama/llama-3.3-70b-instruct` | Llama 3.3 70b Instruct | 131072 | 16384 | text | yes | no | 0.1 | 0.32 | 2024-12-06 |
| `meta-llama/llama-3.1-8b-instruct` | Llama 3.1 8b Instruct | 131072 | 16384 | text | yes | no | 0.02 | 0.04 | 2024-07-23 |
| `meta-llama/llama-4-maverick` | Llama 4 Maverick | 1048576 | 65536 | text, image | no | no | 0.35 | 1 | 2025-04-05 |
| `meta-llama/llama-4-scout` | Llama 4 Scout | 328000 | 65536 | text, image | yes | no | 0.085 | 0.46 | 2025-04-05 |
| `meta-llama/llama-3.2-3b-instruct` | Llama 3.2 3b Instruct | 131072 | 8192 | text | no | no | 0.05 | 0.33 | 2024-09-25 |
| `ReadyArt/MS3.2-The-Omega-Directive-24B-Unslop-v2.0` | Omega Directive 24B Unslop v2.0 | 32768 | 32768 | text | no | no | 0.5 | 0.5 | 2025-12-08 |
| `arnict/sillying-beta` | Sillying Beta | 131072 | 16384 | text | no | no | 0 | 0 | 2026-12-04 |
| `arnict/sillying-beta:thinking` | Sillying Beta Thinking | 131072 | 16384 | text | no | yes | 0 | 0 | 2026-12-04 |
| `upstage/solar-pro-4-contributor` | Solar Pro 4 Contributor | 524288 | 131072 | text | yes | no | 0.09 | 0.36 | 2026-11-25 |
| `upstage/solar-pro4` | Solar Pro 4 | 524288 | 131072 | text | yes | no | 0.15 | 0.6 | 2026-08-06 |
| `upstage/solar-mini-4-5` | Solar Mini 4.5 Preview | 524288 | 131072 | text | yes | no | 0.01 | 0.04 | 2026-11-25 |
| `upstage/solar-pro-4-contributor:thinking` | Solar Pro 4 Contributor Thinking | 524288 | 131072 | text | yes | yes | 0.09 | 0.36 | 2026-11-25 |
| `upstage/solar-mini-4-5:thinking` | Solar Mini 4.5 Preview Thinking | 524288 | 131072 | text | yes | yes | 0.01 | 0.04 | 2026-11-25 |
| `upstage/solar-pro4:thinking` | Solar Pro 4 Thinking | 524288 | 131072 | text | yes | yes | 0.15 | 0.6 | 2026-08-06 |
| `hyperresearch/ousia-1` | Ousia 1 | 128000 | 32000 | text | no | no | 2 | 10 | 2026-11-15 |
| `x-ai/grok-4.20` | Grok 4.20 | 2000000 | 131072 | text, image | yes | yes | 1.25 | 2.5 | 2026-03-31 |
| `x-ai/grok-4.20-multi-agent` | Grok 4.20 Multi-Agent | 2000000 | 131072 | text, image | no | yes | 1.25 | 2.5 | 2026-03-31 |
| `x-ai/grok-4.5` | Grok 4.5 | 500000 | 450000 | text, image | yes | yes | 2 | 6 | 2026-07-08 |
| `x-ai/grok-4.6` | Grok 4.6 | 500000 | 450000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `x-ai/grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `x-ai/grok-4.3` | Grok 4.3 | 1000000 | 900000 | text, image | yes | yes | 1.25 | 2.5 | 2026-04-17 |
| `x-ai/grok-latest` | Grok Latest | 500000 | 450000 | text, image | yes | yes | 2 | 6 | 2026-05-03 |
| `anthracite-org/magnum-v2-72b` | Magnum V2 72B | 16384 | 8192 | text | no | no | 2.006 | 2.992 | 2024-01-01 |
| `anthracite-org/magnum-v4-72b` | Magnum v4 72B | 16384 | 8192 | text, pdf | no | no | 2.65 | 5.3 | 2024-10-22 |
| `reka/reka-edge-2603` | Reka Edge 2603 | 16384 | 16384 | text, image | yes | no | 0.105 | 0.105 | 2026-03-11 |
| `reka/reka-flash-3` | Reka Flash 3 | 65536 | 65536 | text | no | yes | 0.105 | 0.21 | 2025-03-10 |
| `meta/muse-spark-1.2-contributor` | Muse Spark 1.2 Contributor (Data Used for Training) | 1000000 | 65536 | text, image, video, audio, pdf | yes | yes | 0.1 | 0.2 | 2026-08-05 |
| `meta/muse-ember` | Muse Ember | 1048576 | 1048576 | text, image, video, pdf, audio | yes | yes | 0.1 | 0.5 | 2026-11-09 |
| `meta/muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 943718 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `meta/muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `meta/muse-spark-1.2` | Muse Spark 1.2 | 1000000 | 65536 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `meta/muse-spark-1.3-contributor` | Muse Spark 1.3 Contributor | 1048576 | 943718 | text, image, video, audio, pdf | yes | yes | 0.1 | 0.2 | 2026-09-02 |
| `meta/muse-spark-1.1` | Muse Spark 1.1 | 1000000 | 65536 | text, image, video, audio | no | yes | 1.25 | 4.25 | 2026-04-08 |
| `meta/muse-glimmer-30b` | Muse Glimmer 30B | 131072 | 117964 | text, image | yes | yes | 0.35 | 1.5 | 2026-08-10 |
| `meta/muse-wonder` | Muse Wonder | 1048576 | 1048576 | text, image, video, pdf, audio | yes | yes | 4 | 20 | 2026-10-12 |
| `moonshotai/kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 65536 | text, image | yes | yes | 0.6 | 3 | 2026-06-12 |
| `moonshotai/kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image, video | yes | yes | 4 | 20 | 2026-10-23 |
| `moonshotai/Kimi-K2-Instruct-0905` | Kimi K2 0905 | 262144 | 98304 | text | yes | no | 0.6 | 2.5 | 2025-09-25 |
| `moonshotai/kimi-k2.5:thinking` | Kimi K2.5 Thinking | 256000 | 65536 | text, image | yes | yes | 0.6265 | 3.2187 | 2026-01-27 |
| `moonshotai/kimi-k3` | Kimi K3 | 1048576 | 943718 | text, image, video | yes | yes | 0.45 | 9.6 | 2026-07-16 |
| `moonshotai/kimi-k2.5` | Kimi K2.5 | 256000 | 65536 | text, image | yes | no | 0.557 | 2.832 | 2026-01-27 |
| `moonshotai/kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 1.4 | 7 | 2026-10-23 |
| `moonshotai/kimi-k2.7-code-highspeed` | Kimi K2.7 Code High-Speed | 262144 | 65536 | text, image | yes | yes | 1.9 | 8 | 2026-06-12 |
| `moonshotai/kimi-latest` | Kimi Latest | 1048576 | 943718 | text, image, video | yes | yes | 1.4 | 7 | 2026-05-03 |
| `moonshotai/kimi-k2.6` | Kimi K2.6 | 256000 | 65536 | text, image | yes | yes | 0.5 | 2.6 | 2026-04-20 |
| `moonshotai/kimi-k2.6:thinking` | Kimi K2.6 Thinking | 256000 | 65536 | text, image | yes | yes | 0.5 | 2.6 | 2026-04-20 |
| `deepseek-ai/DeepSeek-V3.1:thinking` | DeepSeek V3.1 Thinking | 128000 | 65536 | text | yes | no | 0.2 | 0.7 | 2025-08-21 |
| `deepseek-ai/DeepSeek-V3.1-Terminus:thinking` | DeepSeek V3.1 Terminus (Thinking) | 128000 | 65536 | text | yes | no | 0.34 | 1.24 | 2024-01-01 |
| `deepseek-ai/DeepSeek-R1-0528` | DeepSeek R1 0528 | 163840 | 32768 | text | yes | yes | 0.5 | 2.15 | 2025-05-28 |
| `deepseek-ai/deepseek-v3.2-exp` | DeepSeek V3.2 Exp | 163840 | 65536 | text | yes | no | 0.28 | 0.42 | 2024-01-01 |
| `deepseek-ai/DeepSeek-V3.1` | DeepSeek V3.1 | 128000 | 65536 | text | yes | no | 0.2 | 0.7 | 2025-08-21 |
| `deepseek-ai/deepseek-v3.2-exp-thinking` | DeepSeek V3.2 Exp Thinking | 163840 | 65536 | text | no | yes | 0.28 | 0.42 | 2024-01-01 |
| `deepseek-ai/DeepSeek-V3.1-Terminus` | DeepSeek V3.1 Terminus | 128000 | 65536 | text | yes | no | 0.34 | 1.24 | 2025-08-02 |
| `z-ai/glm-5.2:thinking` | GLM 5.2 Thinking | 1048576 | 131072 | text | yes | yes | 0.53 | 1.79 | 2026-06-13 |
| `z-ai/glm-4.7:thinking` | GLM 4.7 Thinking | 200000 | 65535 | text | yes | yes | 0.4004 | 1.9292 | 2025-12-22 |
| `z-ai/glm-5.1` | GLM 5.1 | 204800 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `z-ai/glm-4.6-original` | GLM 4.6 Original | 256000 | 65535 | text | yes | yes | 0.55 | 2.2 | 2025-09-30 |
| `z-ai/glm-5.3-flash-uncensored` | GLM 5.3 Flash Uncensored | 1048576 | 32768 | text, image | yes | yes | 0.2 | 0.8 | 2026-07-29 |
| `z-ai/glm-5.3-uncensored` | GLM 5.3 Uncensored | 1048576 | 131072 | text | yes | yes | 0.55 | 1.4 | 2026-09-26 |
| `z-ai/glm-4.5v` | GLM 4.5V | 65536 | 16384 | text, image | no | yes | 0.6 | 1.8 | 2025-08-11 |
| `z-ai/glm-5.3-flash-abliterated` | GLM 5.3 Flash Abliterated | 262144 | 128000 | text | yes | yes | 0.242 | 0.88 | 2026-11-14 |
| `z-ai/glm-5-original` | GLM 5 Original | 200000 | 128000 | text | yes | yes | 0.86 | 2.74 | 2026-02-12 |
| `z-ai/GLM-4.5-Air:thinking` | GLM 4.5 Air (Thinking) | 128000 | 98304 | text | yes | yes | 0.13 | 0.85 | 2025-07-28 |
| `z-ai/glm-4.7-flash:thinking` | GLM 4.7 Flash Thinking | 200000 | 128000 | text | yes | yes | 0.0605 | 0.4 | 2026-01-19 |
| `z-ai/glm-5` | GLM 5 | 200000 | 128000 | text | yes | yes | 0.86 | 2.74 | 2026-02-12 |
| `z-ai/glm-5.3-flash-apex-abliterated` | Apex Flash 1 Abliterated | 1048576 | 32768 | text, image | yes | yes | 0.15 | 0.5 | 2026-10-05 |
| `z-ai/glm-4.5v:thinking` | GLM 4.5V Thinking | 65536 | 16384 | text, image | no | yes | 0.6 | 1.8 | 2025-08-11 |
| `z-ai/glm-4.7-original:thinking` | GLM 4.7 Original Thinking | 200000 | 65535 | text | yes | yes | 0.4004 | 1.9292 | 2025-12-22 |
| `z-ai/glm-5.3-flash` | GLM 5.3 Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.1 | 0.3 | 2026-08-26 |
| `z-ai/GLM-4.6-turbo` | GLM 4.6 Turbo | 204800 | 131072 | text | no | no | 0.55 | 2.2 | 2025-10-02 |
| `z-ai/GLM-4.5:thinking` | GLM 4.5 (Thinking) | 128000 | 65536 | text | yes | yes | 0.6 | 2.2 | 2025-07-28 |
| `z-ai/glm-4.6` | GLM 4.6 | 200000 | 65535 | text | yes | yes | 0.55 | 2.2 | 2025-09-30 |
| `z-ai/GLM-4.5-Air` | GLM 4.5 Air | 128000 | 98304 | text | yes | no | 0.13 | 0.85 | 2025-07-28 |
| `z-ai/glm-4.7-flash` | GLM 4.7 Flash | 200000 | 128000 | text | yes | yes | 0.0605 | 0.4 | 2026-01-19 |
| `z-ai/glm-latest` | GLM Latest | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-05-03 |
| `z-ai/glm-4.7-original` | GLM 4.7 Original | 200000 | 65535 | text | yes | yes | 0.4004 | 1.9292 | 2025-12-22 |
| `z-ai/glm-5.3-flash-cybersecurity` | GLM 5.3 Flash Cybersecurity | 1048576 | 32768 | text, image | yes | yes | 0.15 | 0.5 | 2026-09-19 |
| `z-ai/glm-5.3:thinking` | GLM 5.3 Thinking | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-08-14 |
| `z-ai/glm-5.3` | GLM 5.3 | 1048576 | 131072 | text | yes | yes | 0.6 | 1.1 | 2026-08-14 |
| `z-ai/glm-5v-turbo:thinking` | GLM 5V Turbo Thinking | 202800 | 131072 | text, image, video | yes | yes | 1.2 | 4 | 2026-04-01 |
| `z-ai/glm-5.4:thinking` | GLM 5.4 Thinking | 1048576 | 131072 | text, image, video | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `z-ai/glm-5.1:thinking` | GLM 5.1 Thinking | 204800 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `z-ai/glm-4.5` | GLM 4.5 | 128000 | 65536 | text | yes | no | 0.6 | 2.2 | 2025-07-28 |
| `z-ai/glm-5-turbo` | GLM 5 Turbo | 202800 | 131072 | text | yes | no | 1.2 | 4 | 2026-03-16 |
| `z-ai/glm-4.6:thinking` | GLM 4.6 Thinking | 200000 | 65535 | text | yes | yes | 0.55 | 2.2 | 2025-09-30 |
| `z-ai/glm-4.6v` | GLM 4.6V | 128000 | 24000 | text, image, video | no | no | 0.3 | 0.9 | 2025-12-08 |
| `z-ai/glm-5-original:thinking` | GLM 5 Original Thinking | 200000 | 128000 | text | yes | yes | 0.86 | 2.74 | 2026-02-12 |
| `z-ai/glm-5.2` | GLM 5.2 | 1048576 | 131072 | text | yes | yes | 0.53 | 1.79 | 2026-06-13 |
| `z-ai/glm-5.4` | GLM 5.4 | 1048576 | 131072 | text, image, video | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `z-ai/glm-5:thinking` | GLM 5 Thinking | 200000 | 128000 | text | yes | yes | 0.86 | 2.74 | 2026-02-12 |
| `z-ai/glm-5.3-flashx-legal` | GLM 5.3 FlashX Legal | 1048576 | 131072 | text, image | yes | yes | 0.37 | 1.25 | 2026-11-02 |
| `z-ai/glm-4.7` | GLM 4.7 | 200000 | 65535 | text | yes | yes | 0.4004 | 1.9292 | 2025-12-22 |
| `z-ai/glm-5.3-abliterated` | GLM 5.3 Abliterated | 262144 | 128000 | text | yes | yes | 0.429 | 1.452 | 2026-11-14 |
| `z-ai/GLM-4.6-turbo:thinking` | GLM 4.6 Turbo (Thinking) | 204800 | 131072 | text | no | yes | 0.55 | 2.2 | 2025-10-02 |
| `z-ai/glm-5v-turbo` | GLM 5V Turbo | 202800 | 131072 | text, image, video | yes | yes | 1.2 | 4 | 2026-04-01 |
| `z-ai/glm-5.3-flash-apex` | Apex Flash 1 | 1048576 | 32768 | text, image | yes | yes | 0.15 | 0.5 | 2026-10-05 |
| `z-ai/glm-4.6v-original` | GLM 4.6V Original | 128000 | 24000 | text, image | no | no | 0.3 | 0.9 | 2025-12-08 |
| `yetalabs/kimi-k3.1-pro-abliterated` | Kimi K3.1 Pro Abliterated (YetaLabs) | 1048576 | 262144 | text, image | yes | yes | 1.4 | 2.8 | 2026-11-25 |
| `xiaomi/mimo-v2.6-pro` | MiMo V2.6 Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `xiaomi/mimo-v2.5-pro:thinking` | MiMo V2.5 Pro Thinking | 262144 | 131072 | text | yes | yes | 0.48 | 1.8 | 2026-04-22 |
| `xiaomi/mimo-v2.5:thinking` | MiMo V2.5 Thinking | 1048576 | 131072 | text, image | yes | yes | 0.422 | 2.11 | 2026-04-22 |
| `xiaomi/mimo-v2.6-flash-uncensored` | MiMo V2.6 Flash Uncensored | 1048576 | 65536 | text | yes | yes | 0.5 | 1.5 | 2026-09-25 |
| `xiaomi/mimo-v2.6-pro-ultraspeed` | MiMo V2.6 Pro UltraSpeed | 1048576 | 131072 | text, image, audio, video | yes | yes | 4.35 | 8.7 | 2026-09-22 |
| `xiaomi/mimo-v2.6-flash-uncensored:thinking` | MiMo V2.6 Flash Uncensored Thinking | 1048576 | 65536 | text | yes | yes | 0.5 | 1.5 | 2026-09-26 |
| `xiaomi/mimo-v2.5-pro` | MiMo V2.5 Pro | 262144 | 131072 | text | yes | yes | 0.48 | 1.8 | 2026-04-22 |
| `xiaomi/mimo-v2.5` | MiMo V2.5 | 1048576 | 131072 | text, image | yes | yes | 0.422 | 2.11 | 2026-04-22 |
| `xiaomi/mimo-v2.6-flash-abliterated` | MiMo V2.6 Flash Abliterated | 1048576 | 65536 | text, image | yes | yes | 0.5 | 1.5 | 2026-09-25 |
| `xiaomi/mimo-v2.6-flash` | MiMo V2.6 Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `nanogpt/coding-router:high` | Coding Router High | 1000000 | 128000 | text | yes | yes | 1.1 | 2.2 | 2026-05-12 |
| `nanogpt/coding-router` | Coding Router | 1000000 | 128000 | text | yes | yes | 1.1 | 2.2 | 2026-05-12 |
| `nanogpt/coding-router:max` | Coding Router Max | 1000000 | 128000 | text | yes | yes | 5 | 30 | 2026-05-12 |
| `nanogpt/coding-router:low` | Coding Router Low | 1000000 | 128000 | text | yes | yes | 0.14 | 0.28 | 2026-05-12 |
| `nanogpt/coding-router:medium` | Coding Router Medium | 1000000 | 128000 | text | yes | yes | 0.14 | 0.28 | 2026-05-12 |
| `stepfun/step-3.7-flash:thinking` | Step 3.7 Flash Thinking | 262144 | 256000 | text, image, video | yes | yes | 0.2 | 1.15 | 2026-05-29 |
| `stepfun/step-5-preview` | Step 5 Preview | 1048576 | 65536 | text, image, video | yes | yes | 1 | 2.7 | 2026-09-16 |
| `stepfun/step-5` | Step 5 | 1000000 | 64000 | text, image, video | yes | yes | 1 | 2.7 | 2026-12-01 |
| `meituan/longcat-2.5-preview` | LongCat 2.5 Preview | 1000000 | 131072 | text, image | yes | yes | 0.7875 | 3.0975 | 2026-09-25 |
| `nex-agi/nex-n2.5-pro` | Nex N2.5 Pro | 262144 | 262144 | text, image | yes | yes | 0.075 | 0.25 | 2026-09-22 |
| `nex-agi/nex-n2.5-mini` | Nex N2.5 Mini | 262144 | 262144 | text, image | no | yes | 0.025 | 0.1 | 2026-09-22 |
| `nex-agi/nex-n2.6` | Nex N2.6 | 262144 | 262144 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-10 |
| `ornith-ai/ornith-1.5-122b` | Ornith 1.5 122B | 262144 | 32768 | text, image | yes | yes | 0.26 | 2.08 | 2026-10-20 |
| `ornith-ai/ornith-1.5-35b-a3b:thinking` | Ornith 1.5 35B Thinking | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.4 | 2026-07-29 |
| `ornith-ai/ornith-1.5-35b-a3b` | Ornith 1.5 35B | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.4 | 2026-07-29 |
| `google/gemini-4-argon` | Gemini 4 Argon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-10-13 |
| `google/gemma-4-26b-a4b-it-cybersecurity` | Gemma 4 26B A4B Cybersecurity | 262144 | 32768 | text, image | yes | yes | 0.1056 | 0.3344 | 2026-09-19 |
| `google/gemini-3.1-pro-preview-low` | Gemini 3.1 Pro (Preview Low) | 1048576 | 65536 | text, image, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `google/gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `google/gemma-4-31b-it` | Gemma 4 31B | 262144 | 131072 | text, image, video | yes | yes | 0.11 | 0.33 | 2026-04-02 |
| `google/gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `google/gemini-3.1-pro-preview-customtools` | Gemini 3.1 Pro (Preview Custom Tools) | 1048576 | 65536 | text, image, video, audio | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemma4-31b-splituntied` | Gemma 4 31B Split-Untied | 32768 | 32768 | text | yes | no | 0.1 | 0.3 | 2026-09-17 |
| `google/gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 32768 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `google/gemini-3.1-pro-preview` | Gemini 3.1 Pro (Preview) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-3-flash-preview` | Gemini 3 Flash (Preview) | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.5 | 3 | 2025-12-17 |
| `google/gemini-flash-latest` | Gemini Flash Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `google/gemini-3-flash-preview-thinking` | Gemini 3 Flash Thinking | 1048576 | 65536 | text, image, video, audio | yes | yes | 0.5 | 3 | 2025-12-17 |
| `google/gemini-3.1-pro-preview-high` | Gemini 3.1 Pro (Preview High) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `google/gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `google/gemini-flash-lite-latest` | Gemini Flash Lite Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `google/gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `google/gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `google/gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio | yes | yes | 1.5 | 9 | 2026-05-19 |
| `google/gemma-4-31b-it:thinking` | Gemma 4 31B Thinking | 262144 | 131072 | text, image, video | yes | yes | 0.1 | 0.34 | 2026-04-02 |
| `google/gemini-pro-latest` | Gemini Pro Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-03-29 |
| `google/gemma-4-26b-a4b-it` | Gemma 4 26B A4B | 262144 | 131072 | text, image, video | yes | yes | 0.0354 | 0.0943 | 2026-04-02 |
| `google/gemma-4-26b-a4b-it:thinking` | Gemma 4 26B A4B Thinking | 262144 | 131072 | text, image, video | yes | yes | 0.0675 | 0.225 | 2026-04-02 |
| `google/gemini-3.5-flash-thinking` | Gemini 3.5 Flash Thinking | 1048576 | 65536 | text, image, video, audio | yes | yes | 1.5 | 9 | 2026-05-19 |
| `google/gemini-4-neon` | Gemini 4 Neon | 983040 | 65536 | text, image, pdf | yes | yes | 3 | 15 | 2026-11-18 |
| `amazon/nova-lite-v1` | Amazon Nova Lite 1.0 | 300000 | 5120 | text | no | no | 0.0595 | 0.238 | 2024-12-05 |
| `amazon/nova-2-lite-v1` | Amazon Nova 2 Lite | 1000000 | 65535 | text | no | no | 0.51 | 4.25 | 2025-12-02 |
| `amazon/nova-pro-v1` | Amazon Nova Pro 1.0 | 300000 | 32000 | text | no | no | 0.799 | 3.196 | 2024-12-05 |
| `amazon/ergo-1.0` | Amazon Ergo 1.0 | 1000000 | 131072 | text | yes | yes | 1 | 3 | 2026-12-01 |
| `Steelskull/L3.3-MS-Nevoria-70b` | Steelskull Nevoria 70b | 32768 | 16384 | text | no | no | 0.493 | 0.493 | 2024-01-01 |
| `Steelskull/L3.3-Cu-Mai-R1-70b` | Llama 3.3 70B Cu Mai | 32768 | 16384 | text | no | no | 0.493 | 0.493 | 2024-01-01 |
| `Steelskull/L3.3-Nevoria-R1-70b` | Steelskull Nevoria R1 70b | 32768 | 16384 | text | no | no | 0.493 | 0.493 | 2024-01-01 |
| `Steelskull/L3.3-Electra-R1-70b` | Steelskull Electra R1 70b | 32768 | 16384 | text | no | no | 0.69989 | 0.69989 | 2024-01-01 |
| `reflection/beam-1.0` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | 0.5 | 1.5 | 2026-10-05 |
| `nvidia/nemotron-3-ultra-550b-a55b:thinking` | Nvidia Nemotron 3 Ultra 550B Thinking | 1000000 | 65536 | text | yes | yes | 0.5 | 2.5 | 2026-06-04 |
| `nvidia/nemotron-3-super-120b-a12b` | Nvidia Nemotron 3 Super 120B | 262144 | 16384 | text | yes | yes | 0.05 | 0.25 | 2026-03-11 |
| `nvidia/nemotron-3.5-lightning:thinking` | Nvidia Nemotron 3.5 Lightning Thinking | 262144 | 65536 | text | yes | yes | 0.05 | 0.2 | 2026-08-11 |
| `nvidia/Llama-3.1-Nemotron-70B-Instruct-HF` | Nvidia Nemotron 70b | 16384 | 8192 | text | no | no | 0.357 | 0.408 | 2025-04-15 |
| `nvidia/nemotron-3-super-120b-a12b:thinking` | Nvidia Nemotron 3 Super 120B Thinking | 262144 | 16384 | text | yes | yes | 0.05 | 0.25 | 2026-03-11 |
| `nvidia/nemotron-3.5-super-vl` | Nvidia Nemotron 3.5 Super VL | 262144 | 16384 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-10-15 |
| `nvidia/nemotron-3.5-content-safety` | Nemotron 3.5 Content Safety | 131072 | 32768 | text | no | yes | 0.05 | 0.15 | 2026-06-02 |
| `nvidia/nemotron-3-nano-30b-a3b` | Nvidia Nemotron 3 Nano 30B | 262144 | 235929 | text | no | no | 0.06 | 0.24 | 2025-12-15 |
| `nvidia/nemotron-3.5-lightning` | Nvidia Nemotron 3.5 Lightning | 262144 | 65536 | text | yes | yes | 0.05 | 0.2 | 2026-08-11 |
| `nvidia/nemotron-3-ultra-550b-a55b` | Nvidia Nemotron 3 Ultra 550B | 512288 | 65536 | text | yes | yes | 0.5 | 2.5 | 2026-06-04 |
| `orca/orcacyber-ergo-1.0` | OrcaCyber Ergo 1.0 | 1048064 | 131072 | text | yes | yes | 1.5 | 4.5 | 2026-12-03 |
| `orca/orcacyber-hy4-flash` | OrcaCyber Hy4 Flash | 1048064 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-23 |
| `orca/orcacyber-qwen3.8-flash-next` | OrcaCyber Qwen3.8 Flash Next Uncensored | 261632 | 131072 | text, image | yes | yes | 0.8 | 1.6 | 2026-11-02 |
| `orca/orcacyber-flash-1.0` | OrcaCyber DeepSeek V4.1 Flash | 1048064 | 393216 | text, image | yes | yes | 0.8 | 1.6 | 2026-11-09 |
| `orca/orcacyber-step-5-preview` | OrcaCyber Step 5 Preview | 999488 | 64000 | text, image | yes | yes | 2 | 5.4 | 2026-11-23 |
| `orca/orcacyber-ultra-1.0` | OrcaCyber Ultra 1.0 | 1048064 | 131072 | text | yes | yes | 5 | 10 | 2026-11-18 |
| `orca/orcacyber-zero-1.5` | OrcaCyber Zero 1.5 | 999488 | 128000 | text | yes | yes | 3 | 7.5 | 2026-10-30 |
| `orca/orcacyber-minimax-m3.1-flash` | OrcaCyber MiniMax M3.1 Flash Uncensored | 261632 | 131072 | text | yes | yes | 0.8 | 1.6 | 2026-11-02 |
| `orca/orcacyber-zero-1.0` | OrcaCyber Zero 1.0 | 999488 | 128000 | text | yes | yes | 3 | 7.5 | 2026-11-18 |
| `orca/orcacyber-mimo-flash` | OrcaCyber MiMo V2.6 Flash | 1048064 | 131072 | text | yes | yes | 0.8 | 1.6 | 2026-11-09 |
| `orca/orcacyber-hy4` | OrcaCyber Hy4 | 1048064 | 65536 | text | yes | yes | 0.8 | 1.6 | 2026-11-18 |
| `orca/orcacyber-ling-3.2-flash` | OrcaCyber Ling 3.2 Flash | 1048064 | 262144 | text, image | yes | yes | 0.6 | 1.8 | 2026-11-23 |
| `orca/orcacyber-inkling-2-mini` | OrcaCyber Inkling 2 Mini | 1048064 | 65536 | text, image | yes | yes | 0.2 | 0.5 | 2026-11-23 |
| `orca/orcacyber-glm-5.3` | OrcaCyber GLM 5.3 | 999488 | 128000 | text | yes | yes | 3 | 5 | 2026-11-18 |
| `orca/orcacyber-k3.1-pro` | OrcaCyber K3.1 Pro Uncensored | 1048064 | 943718 | text, image | yes | yes | 2 | 5 | 2026-11-05 |
| `orca/orcacyber-glm-5.3-flash` | OrcaCyber GLM 5.3 Flash | 1048064 | 131072 | text, image | yes | yes | 0.8 | 1.6 | 2026-11-09 |
| `orca/orcacyber-flash-1.0:thinking` | OrcaCyber DeepSeek V4.1 Flash Thinking | 1048064 | 393216 | text, image | yes | yes | 0.8 | 1.6 | 2026-11-09 |
| `TEE/glm-5.2:thinking` | GLM 5.2 Thinking TEE | 1048576 | 131072 | text | yes | yes | 1.25 | 3.95 | 2026-06-13 |
| `TEE/qwen3.6-27b` | Qwen3.6 27B TEE | 262144 | 65536 | text, image | yes | yes | 0.25 | 2 | 2026-04-22 |
| `TEE/qwen3.8-27b` | Qwen3.8 27B TEE | 262144 | 262144 | text, image, video | yes | yes | 0.2 | 2.5 | 2026-08-14 |
| `TEE/glm-5.1-thinking` | GLM 5.1 Thinking TEE | 202752 | 65535 | text | yes | yes | 0.9 | 2.9 | 2026-04-07 |
| `TEE/glm-5.1` | GLM 5.1 TEE | 202752 | 65535 | text | yes | yes | 0.9 | 2.9 | 2026-04-07 |
| `TEE/glm-5.3-uncensored` | GLM 5.3 Uncensored TEE | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-11-25 |
| `TEE/gemma-4-31b-it` | Gemma 4 31B IT TEE | 262144 | 262144 | text | yes | yes | 0.15 | 0.46 | 2026-04-02 |
| `TEE/inkling-2-small` | Inkling 2 Small TEE | 524288 | 131072 | text, image | yes | yes | 0.3 | 1 | 2026-11-05 |
| `TEE/inkling-2-mini-uncensored` | Inkling 2 Mini Uncensored TEE | 262144 | 65536 | text, image | yes | yes | 0.1 | 0.4 | 2026-12-01 |
| `TEE/gemma4-31b` | Gemma 4 31B | 262144 | 131072 | text, image | yes | no | 0.4 | 1 | 2026-04-02 |
| `TEE/glm-5.3-flash` | GLM 5.3 Flash TEE | 1048576 | 131072 | text, image | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `TEE/qwen3.8-27b-uncensored-fp8` | Qwen3.8 27B Uncensored FP8 TEE | 262144 | 65536 | text, image | yes | yes | 0.039 | 1.25 | 2026-12-01 |
| `TEE/kimi-k3` | Kimi K3 TEE | 1048576 | 65535 | text, image | yes | yes | 1.85 | 9.5 | 2026-07-16 |
| `TEE/gpt-oss-120b` | GPT-OSS 120B TEE | 131072 | 16384 | text | no | no | 0.15 | 0.6 | 2025-08-05 |
| `TEE/llama3-3-70b` | Llama 3.3 70B | 128000 | 16384 | text | no | no | 1.75 | 2.75 | 2024-12-06 |
| `TEE/deepseek-v4.1-flash-1017-uncensored` | DeepSeek V4.1 Flash 1017 Uncensored TEE | 1048576 | 65536 | text | yes | yes | 0.25 | 1.07 | 2026-11-29 |
| `TEE/deepseek-v3.2` | DeepSeek V3.2 TEE | 128000 | 65536 | text | yes | no | 1 | 1 | 2025-12-01 |
| `TEE/glm-5.3` | GLM 5.3 TEE | 1048576 | 131072 | text | yes | yes | 1.8 | 5.75 | 2026-08-14 |
| `TEE/kimi-k3.1-pro` | Kimi K3.1 Pro TEE | 262144 | 262144 | text, image | yes | yes | 4 | 20 | 2026-10-23 |
| `TEE/glm-5.2` | GLM 5.2 TEE | 1048576 | 131072 | text | yes | yes | 1.25 | 3.95 | 2026-06-13 |
| `TEE/kimi-k2.6` | Kimi K2.6 TEE | 262144 | 65536 | text, image | yes | no | 0.39 | 1.8 | 2026-04-20 |
| `TEE/deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 TEE | 1048576 | 393216 | text, image | yes | yes | 0.25 | 1.07 | 2026-10-17 |
| `TEE/deepseek-v4.1-flash` | DeepSeek V4.1 Flash TEE | 1048576 | 384000 | text, image | yes | yes | 0.6 | 1.45 | 2026-09-10 |
| `TEE/gemma-4-26b-a4b-uncensored` | Gemma 4 26B A4B Uncensored TEE | 65536 | 65536 | text | yes | no | 0.15 | 0.7 | 2026-05-23 |
| `TEE/gemma4-31b:thinking` | Gemma 4 31B Thinking TEE | 262144 | 131072 | text, image | yes | yes | 0.4 | 1 | 2026-04-02 |
| `TEE/qwen3.6-35b-a3b` | Qwen3.6 35B A3B TEE | 262144 | 262144 | text | no | no | 0.2 | 1.27 | 2026-04-17 |
| `TEE/gemma4-31b-heretic` | Gemma 4 31B Heretic TEE | 131072 | 65536 | text, image | yes | yes | 0.12 | 0.37 | 2026-12-01 |
| `TEE/ergo-1.0` | Amazon Ergo 1.0 TEE | 1048576 | 131072 | text | yes | yes | 0.85 | 2.65 | 2026-12-01 |
| `nothingiisreal/L3.1-70B-Celeste-V0.1-BF16` | Llama 3.1 70B Celeste v0.1 | 32768 | 16384 | text | no | no | 0.493 | 0.493 | 2024-01-01 |
| `moondream/moondream3.1-9b-a2b` | Moondream 3.1 9B A2B | 32000 | 4096 | text, image | no | yes | 0.3 | 2.5 | 2026-07-07 |
| `moondream/moondream3-preview` | Moondream 3 Preview | 32000 | 4096 | text, image | no | yes | 0.3 | 2.5 | 2026-10-16 |
| `Gryphe/MythoMax-L2-13b` | MythoMax 13B | 4096 | 3686 | text | no | no | 0.1003 | 0.1003 | 2023-08-10 |
| `inference-net/schematron-v2-small` | Schematron V2 Small | 128000 | 4096 | text | no | no | 0.05 | 0.23 | 2026-04-16 |
| `inference-net/schematron-v2-turbo` | Schematron V2 Turbo | 128000 | 8192 | text | no | no | 0.03 | 0.15 | 2026-04-16 |
| `scaledown/toolcall` | ScaleDown Toolcall | 1000000 | 1000000 | text | yes | no | 0.05 | 0 | 2026-12-01 |
| `inception/mercury-3` | Mercury 3 | 1000000 | 131072 | text | yes | yes | 0.1 | 0.35 | 2026-10-16 |
| `inception/mercury-2.5-preview` | Mercury 2.5 Preview | 260000 | 65536 | text | yes | yes | 0.04 | 0.15 | 2026-09-01 |
| `microsoft/wizardlm-2-8x22b` | WizardLM-2 8x22B | 65536 | 8192 | text, pdf | no | no | 0.493 | 0.493 | 2024-04-15 |
| `TheDrummer/artemis-31b-v1.2` | Artemis 31B v1.2 | 65536 | 8192 | text | no | no | 0.1 | 0.45 | 2026-11-06 |
| `openai/gpt-5.2` | GPT 5.2 | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-5.2-codex` | GPT 5.2 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `openai/gpt-6-luna-pro` | GPT 6 Luna Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-6.1-terra` | GPT 6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-5.4-nano` | GPT 5.4 Nano | 400000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `openai/gpt-oss-20b` | GPT OSS 20B | 131072 | 16384 | text | yes | yes | 0.018 | 0.09 | 2025-08-05 |
| `openai/gpt-4.1` | GPT 4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `openai/gpt-5.3-codex` | GPT 5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `openai/gpt-5.6-terra-pro` | GPT 5.6 Terra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `openai/gpt-6-astra` | GPT 6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/gpt-luna-latest` | GPT Luna Latest | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-11 |
| `openai/gpt-6.2-sol` | GPT 6.2 Sol | 922000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-11-17 |
| `openai/gpt-5.6-sol` | GPT 5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `openai/gpt-chat-latest` | GPT Chat Latest | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-05-03 |
| `openai/gpt-4o-2024-08-06` | GPT-4o (2024-08-06) | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-08-06 |
| `openai/gpt-5.1` | GPT 5.1 | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5-pro` | GPT 5 Pro | 400000 | 128000 | text, image | no | yes | 15 | 120 | 2025-10-06 |
| `openai/gpt-5.1-codex-max` | GPT 5.1 Codex Max | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.1-codex` | GPT 5.1 Codex | 400000 | 128000 | text, image, pdf | no | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-5.6-luna-pro` | GPT 5.6 Luna Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-4o-mini` | GPT-4o mini | 128000 | 16384 | text, image | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `openai/gpt-5.6-luna` | GPT 5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `openai/gpt-5` | GPT 5 | 400000 | 128000 | text, image, pdf | yes | yes | 1.25 | 10 | 2025-08-07 |
| `openai/gpt-5.5` | GPT 5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `openai/gpt-sol-latest` | GPT Sol Latest | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-11 |
| `openai/gpt-oss-120b` | GPT OSS 120B | 128000 | 16384 | text | yes | yes | 0.03 | 0.15 | 2025-08-05 |
| `openai/gpt-5.4-mini` | GPT 5.4 Mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `openai/gpt-6-astra-pro` | GPT 6 Astra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `openai/o1` | OpenAI o1 | 200000 | 100000 | text | no | yes | 15 | 60 | 2024-12-05 |
| `openai/gpt-5.4` | GPT 5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `openai/gpt-4.1-mini` | GPT 4.1 Mini | 1047576 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `openai/gpt-5.1-codex-mini` | GPT 5.1 Codex Mini | 400000 | 128000 | text, image, pdf | no | yes | 0.25 | 2 | 2025-11-13 |
| `openai/gpt-5-mini` | GPT 5 Mini | 400000 | 128000 | text, image, pdf | no | yes | 0.25 | 2 | 2025-08-07 |
| `openai/o3` | OpenAI o3 | 200000 | 100000 | text | no | yes | 2 | 8 | 2025-04-16 |
| `openai/gpt-terra-latest` | GPT Terra Latest | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-09-11 |
| `openai/gpt-6.2-sol-pro` | GPT 6.2 Sol Pro | 922000 | 128000 | text, image | yes | yes | 2 | 10 | 2026-11-17 |
| `openai/gpt-6.1-sol-pro` | GPT 6.1 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `openai/gpt-6.1-terra-pro` | GPT 6.1 Terra Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `openai/gpt-6.2-astra-pro` | GPT 6.2 Astra Pro | 922000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-17 |
| `openai/gpt-5.1-2025-11-13` | GPT-5.1 (2025-11-13) | 400000 | 128000 | text | yes | yes | 1.25 | 10 | 2025-11-13 |
| `openai/gpt-4o-2024-11-20` | GPT-4o (2024-11-20) | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-11-20 |
| `openai/gpt-6.2-astra` | GPT 6.2 Astra | 922000 | 128000 | text, image | yes | yes | 8 | 40 | 2026-11-17 |
| `openai/gpt-astra-latest` | GPT Astra Latest | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-11 |
| `openai/gpt-5.6-sol-pro` | GPT 5.6 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `openai/gpt-6-luna` | GPT 6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `openai/gpt-5-nano` | GPT 5 Nano | 400000 | 128000 | text, image, pdf | no | yes | 0.05 | 0.4 | 2025-08-07 |
| `openai/gpt-4o` | GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-05-13 |
| `openai/gpt-6.1-sol` | GPT 6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `openai/gpt-6-sol` | GPT 6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `openai/gpt-5.6-terra` | GPT 5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `openai/gpt-latest` | GPT Latest | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-03-29 |
| `openai/gpt-6-sol-pro` | GPT 6 Sol Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `mistralai/devstral-2-123b-instruct-2512` | Devstral 2 123B | 262144 | 65536 | text | no | no | 0.4 | 1.4 | 2025-12-09 |
| `mistralai/codestral-2508` | Codestral 2508 | 256000 | 32768 | text | no | no | 0.3 | 0.9 | 2025-07-30 |
| `mistralai/mixtral-8x22b-instruct-v0.1` | Mixtral 8x22B | 65536 | 52428 | text | no | no | 2 | 6 | 2024-04-17 |
| `mistralai/mistral-small-24b-instruct-2501` | Mistral Small 24B | 32768 | 8192 | text | yes | no | 0.1155 | 0.3465 | 2025-01-30 |
| `mistralai/ministral-14b-instruct-2512` | Ministral 3 14B | 262144 | 32768 | text, image | no | no | 0.2 | 0.2 | 2025-12-02 |
| `mistralai/mistral-small-3.1-24b-instruct` | Mistral Small 3.1 24B (2503) | 128000 | 102400 | text, image | no | no | 0.1 | 0.3 | 2025-03-17 |
| `mistralai/ministral-14b-2512` | Ministral 14B | 262144 | 32768 | text | no | no | 0.2 | 0.2 | 2025-12-02 |
| `mistralai/mistral-nemo-instruct-2407` | Mistral Nemo | 16384 | 8192 | text | no | no | 0.1003 | 0.1207 | 2024-07-18 |
| `mistralai/mistral-medium-3.5` | Mistral Medium 3.5 | 256000 | 32768 | text, image | yes | yes | 1.5 | 7.5 | 2026-04-29 |
| `mistralai/mistral-small-4-119b-2603` | Mistral Small 4 119B | 262144 | 16384 | text, image | yes | yes | 0.4 | 1.4 | 2026-03-16 |
| `mistralai/mistral-medium-3.5:thinking` | Mistral Medium 3.5 Thinking | 256000 | 32768 | text, image | yes | yes | 1.5 | 7.5 | 2026-04-30 |
| `mistralai/mistral-saba` | Mistral Saba | 32768 | 26214 | text | no | no | 0.1989 | 0.595 | 2025-02-17 |
| `mistralai/ministral-3b-2512` | Ministral 3B | 131072 | 32768 | text | no | no | 0.1 | 0.1 | 2025-12-02 |
| `mistralai/mistral-small-3.2-24b-instruct` | Mistral Small 3.2 24B (2506) | 128000 | 16384 | text | no | no | 0.075 | 0.2 | 2025-06-20 |
| `mistralai/ministral-8b-2512` | Ministral 8B | 262144 | 32768 | text | no | no | 0.15 | 0.15 | 2025-12-02 |
| `mistralai/mistral-large` | Mistral Large 2411 | 128000 | 102400 | text | no | no | 2.006 | 6.001 | 2024-02-26 |
| `mistralai/devstral-small-2505` | Mistral Devstral Small 2505 | 32768 | 8192 | text | no | no | 0.06 | 0.06 | 2025-08-02 |
| `mistralai/mistral-small-4-119b-2603:thinking` | Mistral Small 4 119B Thinking | 262144 | 16384 | text, image | yes | yes | 0.4 | 1.4 | 2026-03-16 |
| `mistralai/mistral-medium-3` | Mistral Medium 3 | 131072 | 32768 | text, image | no | no | 0.44 | 2.2 | 2025-05-07 |
| `mistralai/mistral-large-4` | Mistral Large 4 | 524288 | 262144 | text, image | yes | yes | 0.68 | 2.09 | 2026-10-05 |
| `bytedance-seed/seed-2-1-turbo` | ByteDance Seed 2.1 Turbo | 262144 | 235929 | text, image, video | yes | yes | 0.5 | 2.5 | 2026-06-23 |
| `bytedance-seed/seed-2.0-code` | ByteDance Seed 2.0 Code | 262144 | 131072 | text, image, video | yes | yes | 0.5 | 3 | 2026-02-14 |
| `bytedance-seed/seed-2.0-lite` | ByteDance Seed 2.0 Lite | 262144 | 131072 | text, image, video | no | no | 0.25 | 2 | 2026-02-14 |
| `speakleash/bielik-11b-v3.0-instruct` | Bielik 11B v3.0 | 32768 | 32768 | text | yes | no | 0.48 | 0.48 | 2026-10-15 |
| `paperinstruments/ultramarine-1-flash` | Ultramarine 1 Flash | 1048576 | 32768 | text, image | yes | yes | 0.15 | 0.5 | 2026-11-12 |
| `minimax/minimax-m3:thinking` | MiniMax M3 Thinking | 512000 | 80000 | text, image | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `minimax/minimax-m3.1-flash` | MiniMax M3.1 Flash | 1048576 | 524288 | text, image, video | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `minimax/minimax-m2.7` | MiniMax M2.7 | 204800 | 131072 | text | yes | yes | 0.6543 | 2.7625 | 2026-03-18 |
| `minimax/minimax-01` | MiniMax 01 | 1000192 | 16384 | text, pdf | no | no | 0.1394 | 1.122 | 2024-01-01 |
| `minimax/minimax-m2.1` | MiniMax M2.1 | 200000 | 131072 | text | yes | yes | 0.33 | 1.32 | 2025-12-23 |
| `minimax/minimax-latest` | MiniMax Latest | 512000 | 80000 | text, image | yes | yes | 0.3 | 1.2 | 2026-05-03 |
| `minimax/minimax-m2` | MiniMax M2 | 200000 | 131072 | text | no | yes | 0.17 | 1.53 | 2025-10-27 |
| `minimax/minimax-m2.5` | MiniMax M2.5 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `minimax/minimax-m3` | MiniMax M3 | 512000 | 80000 | text, image | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `minimax/minimax-m4` | MiniMax M4 | 1000000 | 524288 | text, image, video | yes | yes | 0.8 | 3.1 | 2026-12-03 |
| `prism-ml/ternary-bonsai-2-27b` | Ternary Bonsai 2 27B | 262144 | 32768 | text, image | yes | yes | 0.075 | 0.5 | 2026-09-18 |
| `prism-ml/ternary-bonsai-2-9b` | Ternary Bonsai2 9B | 262144 | 65536 | text | yes | yes | 0.08 | 0.13 | 2026-10-23 |
| `ibm-granite/granite-4.2-8b` | Granite 4.2 8B | 131072 | 117964 | text | yes | yes | 0.06 | 0.15 | 2026-08-25 |
| `bytedance/doubao-seed-character` | Doubao Seed Character | 128000 | 32768 | text, image | yes | yes | 0.15 | 0.37 | 2026-06-23 |
| `fireworks/ember-1` | Ember 1 | 1048576 | 131072 | text, image | yes | yes | 3 | 15 | 2026-09-22 |
| `radixark/daisyrose-27b` | DaisyRose 27B | 262144 | 65536 | text, image | yes | yes | 0.15 | 1.875 | 2026-11-18 |
| `inclusionai/ling-3.0-flash-vl` | Ling 3.0 Flash VL | 262144 | 32768 | text, image, video | yes | yes | 0.06 | 0.18 | 2026-09-10 |
| `inclusionai/ling-3.0-flash-sante` | Ling-3.0-flash-Sante | 262144 | 32768 | text | yes | yes | 0.075 | 0.22 | 2026-09-04 |
| `inclusionai/ling-3.1-flash` | Ling 3.1 Flash | 262144 | 32768 | text | yes | yes | 0.085 | 0.25 | 2026-09-29 |
| `inclusionai/ling-3.0-flash` | Ling 3.0 Flash | 262144 | 32768 | text | yes | no | 0.075 | 0.22 | 2026-07-23 |
| `inclusionai/ling-3.0-flash:thinking` | Ling 3.0 Flash Thinking | 262144 | 32768 | text | yes | yes | 0.075 | 0.22 | 2026-07-23 |
| `inclusionai/lingsante-3.1-air-vl` | LingSante 3.1 Air VL | 131072 | 32768 | text, image | yes | yes | 0.06 | 0.18 | 2026-11-19 |
| `inclusionai/ling-3.2-air` | Ling 3.2 Air | 262144 | 32768 | text, image | yes | yes | 0.5275 | 1.055 | 2026-12-03 |
| `Doctor-Shotgun/MS3.2-24B-Magnum-Diamond` | MS3.2 24B Magnum Diamond | 32768 | 32768 | text | no | no | 0.493 | 0.493 | 2025-11-24 |
| `meganova-ai/manta-mini-1.0` | Manta Mini 1.0 | 8192 | 8192 | text | no | no | 0.02 | 0.16 | 2025-09-20 |
| `meganova-ai/manta-flash-1.0` | Manta Flash 1.0 | 16384 | 16384 | text | no | no | 0.02 | 0.16 | 2025-09-20 |
| `meganova-ai/manta-pro-1.0` | Manta Pro 1.0 | 65536 | 32768 | text | no | no | 0.06 | 0.5 | 2025-09-20 |
| `aisingapore/gemma-sea-lion-v4-27b-it` | Gemma SEA-LION v4 27B | 131072 | 128000 | text | no | no | 0.24 | 0.48 | 2025-09-23 |
| `aisingapore/qwen-sea-lion-v4-32b-it` | Qwen SEA-LION v4 32B | 131072 | 131072 | text | yes | no | 0.3 | 0.6 | 2026-10-15 |
| `huihui-ai/Qwen2.5-32B-Instruct-abliterated` | Qwen 2.5 32B Abliterated | 32768 | 8192 | text | no | no | 0.7 | 0.7 | 2025-01-06 |
| `huihui-ai/Llama-3.3-70B-Instruct-abliterated` | Llama 3.3 70B Instruct abliterated | 32768 | 16384 | text | no | no | 0.7 | 0.7 | 2025-08-08 |
| `huihui-ai/DeepSeek-R1-Distill-Qwen-32B-abliterated` | DeepSeek R1 Qwen Abliterated | 16384 | 8192 | text | no | yes | 1.4 | 1.4 | 2024-01-01 |
| `huihui-ai/DeepSeek-R1-Distill-Llama-70B-abliterated` | DeepSeek R1 Llama 70B Abliterated | 16384 | 8192 | text | no | yes | 0.7 | 0.7 | 2024-01-01 |
| `baidu/ernie-light-dt-1.0-intl` | ERNIE Light DT 1.0 (Intl) | 1024000 | 131072 | text | yes | yes | 1.3 | 4.5 | 2026-11-11 |
| `hemmingway/hemmingway-1` | Hemmingway-1 | 262144 | 32768 | text | yes | yes | 0.72 | 2.7 | 2026-11-30 |
| `hemmingway/hemmingway-1.5` | Hemmingway-1.5 | 262144 | 32768 | text | yes | yes | 0.72 | 2.7 | 2026-11-30 |
| `cohere/command-r-plus-08-2024` | Cohere: Command R+ | 128000 | 4096 | text | no | no | 2.856 | 14.246 | 2024-08-30 |
| `soob3123/GrayLine-Qwen3-8B` | Grayline Qwen3 8B | 32768 | 32768 | text | no | no | 0.3 | 0.3 | 2025-09-25 |
| `soob3123/Veiled-Calla-12B` | Veiled Calla 12B | 32768 | 8192 | text | no | no | 0.3 | 0.3 | 2025-04-13 |
| `elorian/glimpse` | Elorian Glimpse | 262144 | 256000 | text, image, video | yes | yes | 0.63 | 3.15 | 2026-10-17 |
| `xtools-at/deepseek-v4-pro-qwen3.5-9b-uncensored-heretic` | DeepSeek V4 Pro Qwen3.5 9B Uncensored Heretic | 32768 | 8192 | text | no | no | 0.28 | 0.28 | 2026-11-07 |
| `inflatebot/MN-12B-Mag-Mell-R1` | Mag Mell R1 | 16384 | 8192 | text | no | no | 0.493 | 0.493 | 2024-01-01 |
| `Sao10K/L3.3-70B-Euryale-v2.3` | Llama 3.3 70B Euryale | 20480 | 16384 | text | no | no | 0.493 | 0.493 | 2024-12-18 |
| `featherless-ai/Qwerky-72B` | Qwerky 72B | 32000 | 8192 | text | no | no | 0.5 | 0.5 | 2024-01-01 |
| `EVA-UNIT-01/EVA-Qwen2.5-32B-v0.2` | EVA-Qwen2.5-32B-v0.2 | 16384 | 8192 | text | no | no | 0.799 | 0.799 | 2025-07-26 |
| `EVA-UNIT-01/EVA-Qwen2.5-72B-v0.2` | EVA-Qwen2.5-72B-v0.2 | 16384 | 8192 | text | no | no | 0.799 | 0.799 | 2025-09-25 |
| `EVA-UNIT-01/EVA-LLaMA-3.33-70B-v0.1` | EVA-LLaMA-3.33-70B-v0.1 | 32768 | 16384 | text | no | no | 2.006 | 2.006 | 2025-09-25 |
| `EVA-UNIT-01/EVA-LLaMA-3.33-70B-v0.0` | EVA Llama 3.33 70B | 32768 | 16384 | text | no | no | 2.006 | 2.006 | 2025-07-26 |
| `ricursiveai/ripple-65b-preview` | Ripple 65B Preview | 16384 | 16384 | text | yes | yes | 0.2 | 0.6 | 2026-11-04 |
| `tencent/hy4-flash` | Tencent Hy4 Flash | 1048576 | 65536 | text, image | yes | yes | 0.07 | 0.281 | 2026-11-16 |
| `tencent/hy3` | Tencent Hy3 | 262144 | 128000 | text | yes | yes | 0.066 | 0.26 | 2026-07-06 |
| `tencent/hy4` | Tencent Hy4 | 1048576 | 65536 | text, image | yes | yes | 0.417 | 1.2505 | 2026-11-04 |
| `lyber/kimi-k3.1-pro-abliterated` | Kimi K3.1 Pro Abliterated (Lyber) | 1048576 | 262144 | text | yes | yes | 4 | 15 | 2026-11-16 |
| `lyber/ling-3.1-flash-abliterated` | Ling 3.1 Flash Uncensored (Lyber) | 1048576 | 262144 | text | yes | yes | 0.29 | 0.99 | 2026-12-02 |
| `lyber/deepseek-v4.1-flash-1017-abliterated` | DeepSeek V4.1 Flash 1017 Abliterated (Lyber) | 1048576 | 126976 | text, image | yes | yes | 0.29 | 0.99 | 2026-11-16 |
| `aleph-alpha/kolibri-1` | Kolibri 1 | 1048576 | 943718 | text | yes | yes | 0.168 | 0.588 | 2026-10-03 |
| `shisa-ai/shisa-v2.1-llama3.3-70b` | Shisa V2.1 Llama 3.3 70B | 32768 | 4096 | text | no | no | 0.5 | 0.5 | 2024-01-01 |
| `shisa-ai/shisa-v2-llama3.3-70b` | Shisa V2 Llama 3.3 70B | 128000 | 16384 | text | no | no | 0.5 | 0.5 | 2025-07-26 |
| `kitani/clover-2` | Clover 2 | 200000 | 8192 | text | yes | yes | 0.75 | 1.5 | 2026-11-17 |
| `kitani/clover-2:thinking` | Clover 2 Thinking | 200000 | 8192 | text | yes | yes | 0.75 | 1.5 | 2026-11-17 |
| `aion-labs/aion-3.5` | AionLabs: Aion 3.5 | 262144 | 32768 | text | yes | yes | 3 | 6 | 2026-09-23 |
| `aion-labs/aion-3.0` | AionLabs: Aion 3.0 | 131072 | 32768 | text | yes | yes | 3 | 6 | 2026-05-05 |
| `aion-labs/aion-3.0-mini` | AionLabs: Aion 3.0 Mini | 131072 | 32768 | text | yes | yes | 0.7 | 1.4 | 2026-05-14 |
| `aion-labs/aion-2.0` | AionLabs: Aion-2.0 | 131072 | 32768 | text | yes | no | 0.8 | 1.6 | 2025-12-21 |
| `aion-labs/aion-rp-llama-3.1-8b` | Llama 3.1 8b (uncensored) | 32768 | 16384 | text | no | no | 0.8 | 1.6 | 2025-02-04 |
| `aion-labs/aion-3.5-mini` | AionLabs: Aion 3.5 Mini | 262144 | 32768 | text | yes | yes | 0.7 | 1.4 | 2026-09-23 |
| `mlabonne/NeuralDaredevil-8B-abliterated` | Neural Daredevil 8B abliterated | 8192 | 8192 | text | no | no | 0.44 | 0.44 | 2024-01-01 |
| `abliteration-ai/abliterated-model-large` | Abliterated Model Large | 1000000 | 999990 | text | yes | yes | 3 | 5 | 2026-08-27 |
| `abliteration-ai/abliterated-model-large-flash` | Abliterated Large Flash | 1048576 | 262144 | text, image | yes | yes | 1 | 2 | 2026-10-23 |
| `abliteration-ai/abliterated-model` | Abliterated Model | 262144 | 262134 | text, image | no | yes | 1 | 3 | 2026-08-27 |
| `abliteration-ai/abliterated-model-large-v2` | Abliterated Model Large V2 | 1000000 | 999990 | text | yes | yes | 3 | 5 | 2026-08-31 |
| `deepseek/deepseek-v4-flash-0731` | DeepSeek V4 Flash 0731 | 1048576 | 131072 | text | yes | yes | 0.05 | 0.16 | 2026-07-31 |
| `deepseek/deepseek-v4.1-flash-abliterated` | DeepSeek V4.1 Flash Abliterated | 262144 | 128000 | text | yes | yes | 0.297 | 1.045 | 2026-11-14 |
| `deepseek/deepseek-latest` | DeepSeek Latest | 1048576 | 384000 | text | yes | yes | 0.66 | 2.5 | 2026-05-03 |
| `deepseek/deepseek-v4-pro-20260423` | DeepSeek V4 Pro (April preview) | 1048576 | 384000 | text | yes | yes | 0.86979 | 1.77565 | 2026-04-24 |
| `deepseek/deepseek-v4-flash-latest` | DeepSeek V4 Flash Latest | 1048576 | 393216 | text, image | yes | yes | 0.1 | 0.6 | 2026-08-02 |
| `deepseek/deepseek-v4.1-flash-1017:thinking` | DeepSeek V4.1 Flash 1017 Thinking | 1048576 | 393216 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-17 |
| `deepseek/deepseek-v4.1-flash:thinking` | DeepSeek V4.1 Flash Thinking | 1048576 | 384000 | text, image | yes | yes | 0.0387 | 0.4 | 2026-09-10 |
| `deepseek/deepseek-v4.1-flash-0910-uncensored:thinking` | DeepSeek V4.1 Flash 0910 Uncensored Thinking | 524288 | 32768 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-27 |
| `deepseek/deepseek-v4-pro-0813:thinking` | DeepSeek V4 Pro 0813 Thinking | 1048576 | 384000 | text | yes | yes | 0.66 | 2.5 | 2026-08-13 |
| `deepseek/deepseek-v4-pro-0813` | DeepSeek V4 Pro 0813 | 1048576 | 384000 | text | yes | yes | 0.66 | 2.5 | 2026-08-13 |
| `deepseek/deepseek-v4-flash` | DeepSeek V4 Flash | 1048576 | 384000 | text | yes | yes | 0.14 | 0.28 | 2026-04-24 |
| `deepseek/deepseek-v4.1-flash-1017-abliterated` | DeepSeek V4.1 Flash 1017 Abliterated | 1000000 | 131072 | text | yes | yes | 0.375 | 1.5 | 2026-11-16 |
| `deepseek/deepseek-v4-pro-20260423:thinking` | DeepSeek V4 Pro (April preview, Thinking) | 1048576 | 384000 | text | yes | yes | 0.95124 | 1.79607 | 2026-04-24 |
| `deepseek/deepseek-v3.2:thinking` | DeepSeek V3.2 Thinking | 163000 | 65536 | text | yes | yes | 0.26 | 0.38 | 2025-12-01 |
| `deepseek/deepseek-v4.1-flash-1017-uncensored:thinking` | DeepSeek V4.1 Flash 1017 Uncensored Thinking | 1048576 | 65536 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-27 |
| `deepseek/deepseek-v4.1-flash-1017-uncensored` | DeepSeek V4.1 Flash 1017 Uncensored | 1048576 | 65536 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-27 |
| `deepseek/deepseek-v3.2` | DeepSeek V3.2 | 163000 | 65536 | text | yes | no | 0.26 | 0.38 | 2025-12-01 |
| `deepseek/deepseek-v4-flash-0423:thinking` | DeepSeek V4 Flash 0423 (Thinking) | 1048576 | 384000 | text | yes | yes | 0.14 | 0.28 | 2026-04-23 |
| `deepseek/deepseek-v4-flash-0423` | DeepSeek V4 Flash 0423 | 1048576 | 384000 | text | yes | yes | 0.14 | 0.28 | 2026-04-23 |
| `deepseek/deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1048576 | 384000 | text, image | yes | yes | 0.238238 | 0.714714 | 2026-08-21 |
| `deepseek/deepseek-v4.1-flash-0910-uncensored` | DeepSeek V4.1 Flash 0910 Uncensored | 524288 | 32768 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-27 |
| `deepseek/deepseek-v4.1-flash-uncensored:thinking` | DeepSeek V4.1 Flash Uncensored Thinking | 1048576 | 65536 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-01 |
| `deepseek/deepseek-v4-flash-0731:thinking` | DeepSeek V4 Flash 0731 (Thinking) | 1048576 | 131072 | text | yes | yes | 0.05 | 0.16 | 2026-07-31 |
| `deepseek/deepseek-v4.1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 393216 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-17 |
| `deepseek/deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.0387 | 0.4 | 2026-09-10 |
| `deepseek/deepseek-v4.1-flash-uncensored` | DeepSeek V4.1 Flash Uncensored | 1048576 | 65536 | text, image | yes | yes | 0.33 | 1.32 | 2026-10-01 |
| `deepseek/deepseek-v4-flash:thinking` | DeepSeek V4 Flash (Thinking) | 1048576 | 384000 | text | yes | yes | 0.14 | 0.28 | 2026-04-24 |
| `deepseek/deepseek-v4.1-flash-1017-abliterated:thinking` | DeepSeek V4.1 Flash 1017 Abliterated Thinking | 1000000 | 131072 | text | yes | yes | 0.375 | 1.5 | 2026-11-16 |
| `perceptron/perceptron-mk1` | Perceptron Mk1 | 32768 | 8192 | text, image, video | no | yes | 0.15 | 1.5 | 2026-05-12 |
| `perceptron/perceptron-mk1.5` | Perceptron Mk1.5 | 36864 | 8192 | text, image, video, audio | yes | yes | 0.15 | 1.5 | 2026-09-25 |
| `astorias/kimi-k3.1-pro-uncensored` | Kimi K3.1 Pro Uncensored (Astorias) | 1048576 | 131072 | text, image | yes | yes | 2.6 | 12.5 | 2026-12-05 |
| `astorias/kimi-k3.1-pro-uncensored:non-zdr` | Kimi K3.1 Pro Uncensored (Astorias, Non-ZDR) | 1048576 | 131072 | text, image | yes | yes | 1.8 | 12 | 2026-12-06 |
| `sicariussicariistuff/assistant-pepe-32b` | Assistant Pepe 32B | 40960 | 8192 | text | no | no | 0.1 | 0.45 | 2026-11-03 |
| `qwen/qwen3.8-27b-queen` | Qwen 3.8 27B Queen | 1048576 | 32768 | text, image | yes | yes | 0.25 | 1.5 | 2026-09-09 |
| `qwen/qwen3.6-27b` | Qwen3.6 27B | 262144 | 65536 | text, image, video | yes | no | 0.25 | 2 | 2026-04-22 |
| `qwen/qwen4-35b-a3b-abliterated` | Qwen4 35B A3B Abliterated | 524288 | 32768 | text | yes | yes | 0.2 | 1.2 | 2026-12-05 |
| `qwen/qwen3.6-35b-a3b:thinking` | Qwen3.6 35B A3B Thinking | 1048576 | 65536 | text, image, video | yes | yes | 0.112 | 0.8 | 2026-04-17 |
| `qwen/qwen3.8-27b` | Qwen3.8 27B | 1048576 | 65536 | text, image, video | yes | yes | 0.15 | 0.7 | 2026-08-14 |
| `qwen/qwen3-vl-235b-a22b-instruct` | Qwen3 VL 235B A22B Instruct | 131072 | 32768 | text, image | no | no | 0.3 | 1.9 | 2025-09-23 |
| `qwen/qwen3.5-397b-a17b` | Qwen3.5 397B A17B | 262144 | 65536 | text, image, video | yes | no | 0.45 | 3 | 2026-02-15 |
| `qwen/qwen3.8-27b-fable` | Qwen 3.8 27B Fable | 1048576 | 32768 | text, image | yes | yes | 0.25 | 1.5 | 2026-07-29 |
| `qwen/qwen3.7-flash:thinking` | Qwen3.7 Flash Thinking | 983616 | 65536 | text, image, video | yes | yes | 0.03 | 0.13 | 2026-07-15 |
| `qwen/qwen3.7-plus` | Qwen3.7 Plus | 991808 | 65536 | text, image, video | yes | yes | 0.4 | 1.6 | 2026-06-02 |
| `qwen/qwen3.5-omni-plus` | Qwen3.5 Omni Plus | 983616 | 65536 | text, image, audio, video | no | no | - | - | 2026-03-30 |
| `qwen/qwen4-max` | Qwen 4 Max | 1000000 | 131072 | text, image, video | yes | yes | 1.413 | 4.24 | 2026-11-16 |
| `qwen/qwen3.5-omni-flash` | Qwen3.5 Omni Flash | 49152 | 16384 | text, image, audio, video | no | no | - | - | 2026-03-30 |
| `qwen/qwen3.7-max:thinking` | Qwen3.7 Max Thinking | 1000000 | 65536 | text | yes | yes | 1.475 | 4.425 | 2026-05-21 |
| `qwen/qwen4-35b-a3b-uncensored` | Qwen4 35B A3B Uncensored | 262144 | 32768 | text | yes | yes | 0.1 | 0.6 | 2026-12-04 |
| `qwen/qwen3-next-80b-a3b-instruct` | Qwen3 Next 80B A3B (Instruct) | 262144 | 32768 | text | yes | no | 0.09 | 1.1 | 2025-09 |
| `qwen/qwen3.8-27b-cybersecurity` | Qwen 3.8 27B Cybersecurity | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-09-19 |
| `qwen/qwen3.5-plus:thinking` | Qwen3.5 Plus Thinking | 983616 | 65536 | text, image, video | no | yes | 0.4 | 2.4 | 2026-02-16 |
| `qwen/qwen3.8-27b-kiwen` | Qwen 3.8 27B Kiwen | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3.5-plus` | Qwen3.5 Plus | 983616 | 65536 | text, image, video | no | no | 0.4 | 2.4 | 2026-02-16 |
| `qwen/qwen3.5-397b-a17b:thinking` | Qwen3.5 397B A17B Thinking | 262144 | 65536 | text, image | yes | yes | 0.45 | 3 | 2026-02-15 |
| `qwen/qwen3.6-27b:thinking` | Qwen3.6 27B Thinking | 262144 | 65536 | text, image, video | yes | yes | 0.25 | 2 | 2026-04-22 |
| `qwen/qwen3.5-35b-a3b` | Qwen3.5 35B A3B | 260096 | 65536 | text, image, video | yes | yes | 0.14 | 1 | 2026-02-23 |
| `qwen/qwen3.7-max` | Qwen3.7 Max | 1000000 | 65536 | text | yes | yes | 1.475 | 4.425 | 2026-05-21 |
| `qwen/qwen3-30b-a3b-instruct-2507` | Qwen3 30B A3B Instruct 2507 | 256000 | 32768 | text | no | no | 0.2 | 0.5 | 2025-07-28 |
| `qwen/qwen3-coder-30b-a3b-instruct` | Qwen3 Coder 30B A3B Instruct | 128000 | 65536 | text | yes | no | 0.1 | 0.4 | 2025-07-31 |
| `qwen/qwen3.5-27b:thinking` | Qwen3.5 27B Thinking | 260096 | 65536 | text, image, video | yes | yes | 0.18 | 1.5 | 2026-02-23 |
| `qwen/qwen3.6-plus` | Qwen 3.6 Plus | 991808 | 65536 | text, image, video | yes | no | 0.325 | 1.95 | 2026-04-02 |
| `qwen/qwen3-235b-a22b-instruct-2507` | Qwen 3 235b A22B 2507 | 262144 | 16384 | text | yes | no | 0.09495 | 0.58025 | 2025-07-21 |
| `qwen/qwen2.5-coder-32b-instruct` | Qwen 2.5 Coder 32b | 32000 | 8192 | text | no | no | 0.2006 | 0.2006 | 2024-11-12 |
| `qwen/qwen3-30b-a3b` | Qwen3 30B A3B | 41000 | 32768 | text | no | no | 0.12 | 0.5 | 2025-04-28 |
| `qwen/qwen3-8b` | Qwen 3 8B | 41000 | 32768 | text | yes | no | 0.47 | 0.47 | 2025-04-29 |
| `qwen/qwen4-35b-a3b` | Qwen4 35B A3B | 262144 | 32768 | text | yes | yes | 0.0225 | 0.15 | 2026-12-04 |
| `qwen/qwen3.8-omni-flash` | Qwen3.8 Omni Flash | 991808 | 131072 | text, image, audio, video | yes | yes | 0.15 | 0.47 | 2026-09-17 |
| `qwen/qwen3.6-max-preview` | Qwen3.6 Max Preview | 245760 | 65536 | text | no | no | 1.04 | 6.24 | 2026-04-20 |
| `qwen/qwen3.5-27b` | Qwen3.5 27B | 260096 | 65536 | text, image, video | yes | yes | 0.18 | 1.5 | 2026-02-23 |
| `qwen/qwen3-235b-a22b-thinking-2507` | Qwen 3 235b A22B 2507 Thinking | 131072 | 81920 | text | yes | no | 0.3 | 0.5 | 2025-07-25 |
| `qwen/qwen3.5-122b-a10b:thinking` | Qwen3.5 122B A10B Thinking | 131072 | 32768 | text | yes | yes | 0.4 | 3.2 | 2026-02-23 |
| `qwen/qwen3.8-27b-uncensored:thinking` | Qwen 3.8 27B Uncensored Thinking | 1048576 | 65536 | text, image | yes | yes | 1 | 3 | 2026-07-29 |
| `qwen/qwen3.8-max-prime` | Qwen3.8 Max Prime | 1000000 | 131072 | text, image, video | yes | yes | 4 | 12 | 2026-09-23 |
| `qwen/qwen3.8-max:thinking` | Qwen3.8 Max Thinking | 991000 | 131072 | text, image, video, pdf | yes | yes | 2 | 6 | 2026-08-03 |
| `qwen/qwen3.5-122b-a10b` | Qwen3.5 122B A10B | 131072 | 32768 | text | yes | yes | 0.4 | 3.2 | 2026-02-23 |
| `qwen/qwen3.8-27b-swift` | Qwen 3.8 27B Swift | 65536 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3.5-flash:thinking` | Qwen3.5 Flash Thinking | 991808 | 65536 | text, image, video | no | yes | 0.1 | 0.4 | 2026-02-23 |
| `qwen/qwen3.7-plus:thinking` | Qwen3.7 Plus Thinking | 983616 | 65536 | text, image, video | yes | yes | 0.4 | 1.6 | 2026-06-02 |
| `qwen/qwen3.5-35b-a3b:thinking` | Qwen3.5 35B A3B Thinking | 260096 | 65536 | text, image, video | yes | yes | 0.14 | 1 | 2026-02-23 |
| `qwen/qwen3.8-27b-fimi` | Qwen 3.8 27B Fimi | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3.8-max` | Qwen3.8 Max | 991000 | 65536 | text, image, pdf | yes | no | 2 | 6 | 2026-08-03 |
| `qwen/qwen3.5-flash` | Qwen3.5 Flash | 991808 | 65536 | text, image, video | no | no | 0.1 | 0.4 | 2026-02-23 |
| `qwen/qwen3.8-27b-novelist` | Qwen 3.8 27B Novelist | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3-32b` | Qwen 3 32b | 41000 | 32768 | text, pdf | yes | no | 0.08 | 0.28 | 2025-04-28 |
| `qwen/qwen3.8-27b-darkidol` | Qwen 3.8 27B DarkIdol | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3.6-flash` | Qwen3.6 Flash | 991808 | 65536 | text, image, video | no | no | 0.19 | 1.16 | 2026-04-27 |
| `qwen/qwen-turbo` | Qwen Turbo | 1000000 | 8192 | text | no | no | 0.04998 | 0.2006 | 2024-11-01 |
| `qwen/qwen3.8-27b:thinking` | Qwen3.8 27B Thinking | 1048576 | 65536 | text, image, video | yes | yes | 0.15 | 0.7 | 2026-08-14 |
| `qwen/qwen3-14b` | Qwen 3 14b | 41000 | 32768 | text | yes | no | 0.08 | 0.24 | 2025-04-28 |
| `qwen/qwen3.7-flash` | Qwen3.7 Flash | 991808 | 65536 | text, image, video | yes | yes | 0.03 | 0.13 | 2026-07-15 |
| `qwen/qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `qwen/qwen3.8-27b-antislop` | Qwen 3.8 27B Antislop | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen4-max:thinking` | Qwen 4 Max Thinking | 1000000 | 262144 | text, image, video | yes | yes | 1.413 | 4.24 | 2026-11-16 |
| `qwen/qwen-max` | Qwen 2.5 Max | 32000 | 8192 | text | no | no | 1.5997 | 6.392 | 2024-04-03 |
| `qwen/qwen-plus` | Qwen Plus | 995904 | 32768 | text | no | yes | 0.3995 | 1.2002 | 2024-01-25 |
| `qwen/qwen3.8-27b-kimiko` | Qwen 3.8 27B Kimiko | 262144 | 32768 | text, image | yes | yes | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3-coder-flash` | Qwen3 Coder Flash | 128000 | 65536 | text | no | no | 0.3 | 1.5 | 2025-07-28 |
| `qwen/qwen3-coder-next` | Qwen3 Coder Next | 262144 | 65536 | text | yes | no | 0.12 | 0.8 | 2026-02-03 |
| `qwen/qwen3.5-9b` | Qwen3.5 9B | 262144 | 65536 | text, image, video | yes | yes | 0.1 | 0.15 | 2026-02-23 |
| `qwen/qwen3-coder` | Qwen 3 Coder 480B | 262000 | 65536 | text | yes | no | 0.3 | 1 | 2025-07-22 |
| `qwen/qwen3.6-35b-a3b` | Qwen3.6 35B A3B | 1048576 | 65536 | text, image, video | yes | no | 0.112 | 0.8 | 2026-04-17 |
| `qwen/qwen-2.5-72b-instruct` | Qwen2.5 72B | 131072 | 8192 | text | yes | no | 0.36 | 0.4 | 2025-07-03 |
| `qwen/qwen3.8-27b-uncensored` | Qwen 3.8 27B Uncensored | 1048576 | 65536 | text, image | yes | yes | 1 | 3 | 2026-07-29 |
| `qwen/qwen3.8-27b-synthia` | Qwen 3.8 27B Synthia | 262144 | 32768 | text | no | no | 0.1 | 0.6 | 2026-10-05 |
| `qwen/qwen3.8-max-0902` | Qwen3.8 Max 0902 | 991808 | 131072 | text, image, video, pdf | yes | yes | 2 | 6 | 2026-09-02 |
| `qwen/qwen2.5-vl-72b-instruct` | Qwen25 VL 72b | 32000 | 32000 | text, image | no | no | 0.69989 | 0.69989 | 2025-05-10 |
| `heabsy/qwen3.8-27b-uncensored-fast` | Qwen 3.8 27B Uncensored Fast by Heabsy | 1048576 | 235929 | text | yes | yes | 1 | 3 | 2026-10-16 |
| `heabsy/cyberheabsy` | CyberHeabsy | 1048576 | 65536 | text | yes | yes | 1.5 | 4.5 | 2026-09-27 |
| `pqhaz/DeepSeek-V4.1-Flash-1017-heretic` | DeepSeek V4.1 Flash Heretic | 512000 | 128000 | text, image | yes | yes | 0.198 | 0.792 | 2026-10-31 |
| `pqhaz/DeepSeek-V4.1-Flash-1017-heretic:thinking` | DeepSeek V4.1 Flash Heretic Thinking | 512000 | 128000 | text, image | yes | yes | 0.198 | 0.792 | 2026-10-31 |
| `failspy/Meta-Llama-3-70B-Instruct-abliterated-v3.5` | Llama 3 70B abliterated | 8192 | 8192 | text | no | no | 0.7 | 0.7 | 2025-07-26 |
| `anthropic/claude-opus-4.6:thinking:medium` | Claude 4.6 Opus Thinking Medium | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-opus-4.6:thinking:low` | Claude 4.6 Opus Thinking Low | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-sonnet-5.5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `anthropic/claude-opus-latest` | Claude Opus Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-03-29 |
| `anthropic/claude-sonnet-latest` | Claude Sonnet Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-03-01 |
| `anthropic/claude-opus-4.5:thinking` | Claude 4.5 Opus Thinking | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `anthropic/claude-opus-4.5` | Claude 4.5 Opus | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `anthropic/claude-sonnet-5:thinking` | Claude Sonnet 5 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `anthropic/claude-opus-4.8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-opus-4.1` | Claude 4.1 Opus | 200000 | 32000 | text, image | yes | no | 15 | 75 | 2025-08-05 |
| `anthropic/claude-fable-5.2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `anthropic/claude-haiku-4.5:thinking` | Claude Haiku 4.5 Thinking | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `anthropic/claude-opus-4.7` | Claude 4.7 Opus | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `anthropic/claude-haiku-5.5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `anthropic/claude-sonnet-4.5:thinking` | Claude Sonnet 4.5 Thinking | 200000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `anthropic/claude-fable-latest` | Claude Fable Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-06-09 |
| `anthropic/claude-opus-4.8:thinking` | Claude Opus 4.8 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `anthropic/claude-sonnet-4.6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `anthropic/claude-haiku-latest` | Claude Haiku Latest | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-03-29 |
| `anthropic/claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | no | 2 | 10 | 2026-06-30 |
| `anthropic/claude-sonnet-4.5` | Claude Sonnet 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `anthropic/claude-sonnet-4.6:thinking` | Claude Sonnet 4.6 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `anthropic/claude-opus-4.6` | Claude 4.6 Opus | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-fable-5.1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `anthropic/claude-opus-4.6:thinking:max` | Claude 4.6 Opus Thinking Max | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-sonnet-5.5:thinking` | Claude Sonnet 5.5 Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `anthropic/claude-opus-4.6:thinking` | Claude 4.6 Opus Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `anthropic/claude-opus-5.5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `anthropic/claude-opus-4.7:thinking` | Claude 4.7 Opus Thinking | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `anthropic/claude-haiku-4.5` | Claude Haiku 4.5 | 200000 | 64000 | text, image, pdf | yes | no | 1 | 5 | 2025-10-15 |
| `anthropic/claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |
| `sakana/fugu-max` | Fugu Max | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 6 | 2026-09-11 |
| `sakana/fugu-ultra-v1.1` | Fugu Ultra v1.1 | 1000000 | 16384 | text, image | yes | yes | 5 | 30 | 2026-07-24 |
| `sakana/fugu-ultra` | Fugu Ultra | 1000000 | 16384 | text, image | yes | yes | 5 | 30 | 2026-06-15 |
| `jcartu/deepseek-v4.1-flash-1017-abliterated-lossless-csf` | DeepSeek V4.1 Flash 1017 Abliterated CSF (jcartu) | 1048576 | 943718 | text | yes | yes | 0.315 | 1.05 | 2026-11-18 |
| `abacusai/Dracarys-72B-Instruct` | Llama 3.1 70B Dracarys 2 | 32768 | 8192 | text | no | no | 0.493 | 0.493 | 2025-08-02 |
| `unsloth/gemma-3-12b-it` | Gemma 3 12B IT | 131072 | 16384 | text, pdf | no | no | 0.272 | 0.272 | 2025-03-12 |
| `unsloth/gemma-3-27b-it` | Gemma 3 27B IT | 128000 | 96000 | text, pdf | no | no | 0.2992 | 0.2992 | 2025-03-12 |
| `unsloth/gemma-3-4b-it` | Gemma 3 4B IT | 128000 | 8192 | text, pdf | no | no | 0.2006 | 0.2006 | 2025-03-12 |
| `liquid/lfm-2.5-2.6b` | LFM2.5 2.6B | 8192 | 4096 | text | no | yes | 0.1 | 0.2 | 2026-08-12 |
| `liquid/lfm-2.5-24b-a2b` | LFM2.5 24B A2B | 128000 | 8192 | text | yes | yes | 0.05 | 0.7 | 2026-10-13 |
| `thinkingmachines/inkling:thinking` | Inkling Thinking | 1040000 | 32768 | text, image, audio | yes | yes | 1 | 4.05 | 2026-07-15 |
| `thinkingmachines/inkling` | Inkling | 1040000 | 32768 | text, image, audio | yes | no | 1 | 4.05 | 2026-07-15 |
| `thinkingmachines/inkling-2-mini` | Inkling 2 Mini | 1048576 | 65536 | text, image | yes | yes | 0.0375 | 0.15 | 2026-11-20 |
| `thinkingmachines/Inkling-Small:thinking` | Inkling Small Thinking | 524288 | 32768 | text, image | yes | yes | 0.45 | 1.2 | 2026-07-30 |
| `thinkingmachines/Inkling-Small` | Inkling Small | 524288 | 32768 | text, image | yes | no | 0.45 | 1.2 | 2026-07-30 |
| `LatitudeGames/Wayfarer-Large-70B-Llama-3.3` | Llama 3.3 70B Wayfarer | 32768 | 16384 | text | no | no | 0.7 | 0.7 | 2025-02-20 |
| `particle-ai/particle-1` | Particle-1 | 1048576 | 131072 | text, image | yes | yes | 0.25 | 1 | 2026-10-28 |

## Requirements

- A key from the provider's console, exported as `NANOGPT_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://nano-gpt.com/api/v1`; `NANO_GPT_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
