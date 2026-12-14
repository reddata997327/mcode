# OpenCode Zen

- **id** `opencode-zen`
- **kind** `openai` — `POST https://opencode.ai/zen/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://opencode.ai/zen/v1`
- **base override** `OPENCODE_ZEN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `OPENCODE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 149 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `muse-spark-1.3-contributor-free` | Muse Spark 1.3 Free | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 0 | 0 | 2026-09-02 |
| `gpt-5.2-codex` | GPT-5.2 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2025-12-11 |
| `gemini-3.1-pro` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `longcat-2.5-free` | LongCat 2.5 Free | 1000000 | 262144 | text, image | yes | yes | 0 | 0 | 2026-11-02 |
| `gemini-4-argon` | Gemini 4 Argon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-10-13 |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `glm-5.1` | GLM-5.1 | 204800 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `gpt-5.4-nano` | GPT-5.4 Nano | 400000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `muse-ember-1.0` | Muse Ember 1.0 | 1048576 | 270000 | text, image, video, pdf | yes | yes | 0.1 | 0.5 | 2026-11-09 |
| `deepseek-v4-flash-free` | DeepSeek V4 Flash Free | 200000 | 128000 | text | yes | yes | 0 | 0 | 2026-07-31 |
| `muse-spark-1.2-contributor-free` | Muse Spark 1.2 Free | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 0 | 0 | 2026-08-05 |
| `gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `hy4-flash-free` | Hy4 flash Free | 1048576 | 65536 | text, image | yes | yes | 0 | 0 | 2026-11-16 |
| `space-bunny-free` | Space Bunny Free | 1048576 | 524288 | text, image, video | yes | yes | 0 | 0 | 2026-09-23 |
| `nemotron-3.5-super-vl-free` | Nemotron 3.5 Super VL Free | 1048576 | 131072 | text, image | yes | yes | 0 | 0 | 2026-10-15 |
| `claude-sonnet-4-5` | Claude Sonnet 4.5 | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-09-29 |
| `minimax-m2.7` | MiniMax-M2.7 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `claude-3-5-haiku` | Claude Haiku 3.5 | 200000 | 8192 | text, image, pdf | yes | no | 0.8 | 4 | 2024-10-22 |
| `crouton-alpha-free` | Crouton Alpha Free | 1048576 | 270000 | text, image, video, pdf | yes | yes | 0 | 0 | 2026-11-03 |
| `tidepool-alpha-free` | Tidepool Alpha Free | 1048576 | 131072 | text | yes | yes | 0 | 0 | 2026-11-18 |
| `gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-07-09 |
| `muse-wonder-1.0` | Muse Wonder | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 4 | 20 | 2026-10-12 |
| `gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `ling-3.0-flash-fin-free` | Ling 3.0 Flash Fin Free | 262144 | 32768 | text | yes | yes | 0 | 0 | 2026-08-27 |
| `beam-free` | Beam Free | 1048576 | 131072 | text | yes | yes | 0 | 0 | 2026-10-05 |
| `ling-3.0-tiny-free` | Ling-3.0-tiny Free | 262144 | 32768 | text | yes | yes | 0 | 0 | 2026-08-06 |
| `gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.07 | 8.5 | 2025-11-13 |
| `ll-alpha-free` | LL Alpha Free | 262144 | 65536 | text | yes | yes | 0 | 0 | 2026-10-15 |
| `claude-opus-5-5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `gpt-5.1-codex-max` | GPT-5.1 Codex Max | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `qwen3.5-plus` | Qwen3.5 Plus | 262144 | 65536 | text, image, video | yes | yes | 0.2 | 1.2 | 2026-02-16 |
| `qwen3.6-plus-free` | Qwen3.6 Plus Free | 262144 | 65536 | text, image, video | yes | yes | 0 | 0 | 2026-04-02 |
| `glm-5` | GLM-5 | 202752 | 131072 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `laguna-s-2.1-free` | Laguna S 2.1 Free | 256000 | 32000 | text | yes | yes | 0 | 0 | 2026-07-21 |
| `minimax-m2.1-free` | MiniMax-M2.1 Free | 204800 | 131072 | text | yes | yes | 0 | 0 | 2025-12-23 |
| `deepseek-v4-flash` | DeepSeek V4 Flash | 1000000 | 384000 | text | yes | yes | 0.14 | 0.28 | 2026-07-31 |
| `minimax-m3.1-flash-free` | MiniMax M3.1 Flash Free | 1000000 | 524288 | text, image, video | yes | yes | 0 | 0 | 2026-10-19 |
| `gpt-5.1-codex` | GPT-5.1 Codex | 400000 | 128000 | text, image | yes | yes | 1.07 | 8.5 | 2025-11-13 |
| `kimi-k2` | Kimi K2 | 262144 | 262144 | text | yes | no | 0.4 | 2.5 | 2025-09-05 |
| `exo-free` | Exo Free | 1048576 | 131072 | text, image | yes | yes | 0 | 0 | 2026-10-06 |
| `big-pickle` | Big Pickle | 200000 | 32000 | text | yes | yes | 0 | 0 | 2025-10-17 |
| `glm-4.7-free` | GLM-4.7 Free | 202752 | 131072 | text | yes | yes | 0 | 0 | 2025-12-22 |
| `nemotron-3-ultra-free` | Nemotron 3 Ultra Free | 1000000 | 128000 | text | yes | yes | 0 | 0 | 2026-06-04 |
| `pulse-alpha-free` | Pulse Alpha Free | 1048576 | 131072 | text, image | yes | yes | 0 | 0 | 2026-11-02 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-16 |
| `gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-03-05 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `gemini-3-pro` | Gemini 3 Pro | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2025-11-18 |
| `deepseek-v4-pro` | DeepSeek V4 Pro | 1000000 | 384000 | text | yes | yes | 1.74 | 3.48 | 2026-04-24 |
| `qwen3.6-plus` | Qwen3.6 Plus | 262144 | 65536 | text, image, video | yes | yes | 0.5 | 3 | 2026-04-02 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.07 | 8.5 | 2025-08-07 |
| `nemotron-3.5-lightning-free` | Nemotron 3.5 Lightning Free | 262144 | 262144 | text | yes | yes | 0 | 0 | 2026-08-11 |
| `gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 3 | 15 | 2026-07-16 |
| `tinsel-alpha-free` | Tinsel Alpha Free | 1048576 | 524288 | text, image, video, audio, pdf | yes | yes | 0 | 0 | 2026-12-04 |
| `gpt-5-codex` | GPT-5 Codex | 400000 | 128000 | text, image | yes | yes | 1.07 | 8.5 | 2025-09-15 |
| `glm-4.6` | GLM-4.6 | 202752 | 131072 | text | yes | yes | 0.6 | 2.2 | 2025-09-30 |
| `claude-fable-5-1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `mimo-v2-flash-free` | MiMo V2 Flash Free | 262144 | 65536 | text | yes | yes | 0 | 0 | 2025-12-16 |
| `ring-2.6-1t-free` | Ring 2.6 1T Free | 262000 | 66000 | text | yes | yes | 0 | 0 | 2026-05-08 |
| `ling-2.6-flash-free` | Ling 2.6 Flash Free | 262100 | 32800 | text | yes | no | 0 | 0 | 2026-04-21 |
| `gpt-5.4-mini` | GPT-5.4 Mini | 400000 | 128000 | text, image, pdf | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `mimo-v2.5-free` | MiMo V2.5 Free | 200000 | 32000 | text, image, audio, video | yes | yes | 0 | 0 | 2026-04-22 |
| `subq-savant-1.4-free` | SubQ Savant 1.4 Free | 4194304 | 4194304 | text, image, pdf | yes | yes | 0 | 0 | 2026-12-04 |
| `deepseek-v4.1-flash-free` | DeepSeek V4.1 Flash Free | 200000 | 32000 | text, image | yes | yes | 0 | 0 | 2026-10-17 |
| `hy3-free` | Hy3 Free | 190000 | 64000 | text | yes | yes | 0 | 0 | 2026-07-06 |
| `minimax-m2.1` | MiniMax-M2.1 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2025-12-23 |
| `gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `kimi-k2-thinking` | Kimi K2 Thinking | 262144 | 262144 | text | yes | yes | 0.4 | 2.5 | 2025-11-06 |
| `glm-5.3` | GLM-5.3 | 1000000 | 131072 | text | yes | yes | 0.56 | 1.76 | 2026-08-14 |
| `deepseek-v4.1-flash-ultra-fast` | DeepSeek V4.1 Flash Ultra Fast | 1000000 | 384000 | text, image | yes | yes | 1.2 | 4.8 | 2026-12-07 |
| `nemotron-3-super-free` | Nemotron 3 Super Free | 204800 | 128000 | text | yes | yes | 0 | 0 | 2026-03-11 |
| `claude-sonnet-4` | Claude Sonnet 4 | 1000000 | 64000 | text, image, pdf | yes | yes | 3 | 15 | 2025-05-22 |
| `mimo-v2-pro-free` | MiMo V2 Pro Free | 1048576 | 64000 | text | yes | yes | 0 | 0 | 2026-03-18 |
| `kimi-k2.5` | Kimi K2.5 | 262144 | 65536 | text, image, video | yes | yes | 0.6 | 3 | 2026-01-27 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `grok-build-0.1` | Grok Build 0.1 | 256000 | 256000 | text, image, pdf | yes | yes | 1 | 2 | 2026-04-16 |
| `minimax-m3-free` | MiniMax-M3 Free | 200000 | 32000 | text, image, video | yes | yes | 0 | 0 | 2026-06-01 |
| `gpt-5.1-codex-mini` | GPT-5.1 Codex Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-11-13 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-30 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `gemini-3-flash` | Gemini 3 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `qwen4-max-free` | Qwen4 Max Free | 1000000 | 262144 | text, image, video | yes | yes | 0 | 0 | 2026-11-16 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-05 |
| `trinity-large-preview-free` | Trinity Large Preview | 131072 | 131072 | text | yes | no | 0 | 0 | 2026-01-27 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `deepseek-v4-flash-vision-exp` | DeepSeek V4 Flash Vision Exp | 1000000 | 384000 | text, image | yes | yes | 0.14 | 0.28 | 2026-08-21 |
| `claude-haiku-4-5` | Claude Haiku 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `ling-3.1-flash-free` | Ling 3.1 Flash Free | 262144 | 32768 | text | yes | yes | 0 | 0 | 2026-09-29 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 2 | 10 | 2026-10-23 |
| `longcat-2.5-preview-free` | LongCat 2.5 Preview Free | 1000000 | 131072 | text, image | yes | yes | 0 | 0 | 2026-09-25 |
| `step-5-preview-free` | Step 5 Preview Free | 1000000 | 65536 | text, image, video | yes | yes | 0 | 0 | 2026-09-16 |
| `glm-5.2` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `north-mini-code-free` | North Mini Code Free | 256000 | 64000 | text | yes | yes | 0 | 0 | 2026-06-09 |
| `qwen3.8-max` | Qwen3.8 Max | 262144 | 131072 | text, image | yes | yes | 2 | 6 | 2026-08-03 |
| `mimo-v2-omni-free` | MiMo V2 Omni Free | 262144 | 64000 | text, image, audio, pdf | yes | yes | 0 | 0 | 2026-03-18 |
| `gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `mimo-v2.6-flash-free` | MiMo-V2.6-Flash Free | 200000 | 32000 | text, image, audio, video | yes | yes | 0 | 0 | 2026-09-22 |
| `gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `grok-code` | Grok Code Fast 1 | 256000 | 256000 | text | yes | yes | 0 | 0 | 2025-08-28 |
| `grok-4.5` | Grok 4.5 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-07-08 |
| `iceman-free` | Iceman Free | 262144 | 131072 | text | yes | yes | 0 | 0 | 2026-11-06 |
| `gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `qwen3.8-flash` | Qwen3.8 Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.47 | 2026-08-26 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `grok-4.6` | Grok 4.6 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-08-12 |
| `x-preview-f-free` | Ox Alpha Free (Unlimited) | 1000000 | 131072 | text, image, video | yes | yes | 0 | 0 | 2026-08-21 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `minimax-m2.5` | MiniMax-M2.5 | 204800 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-02-12 |
| `gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `gpt-5.3-codex-spark` | GPT-5.3 Codex Spark | 128000 | 128000 | text | yes | yes | 1.75 | 14 | 2026-02-05 |
| `seaglass-alpha-free` | Seaglass Alpha Free | 1048576 | 131072 | text | yes | yes | 0 | 0 | 2026-11-26 |
| `ling-3.0-flash-free` | Ling-3.0-flash Free | 262144 | 32768 | text | yes | yes | 0 | 0 | 2026-07-23 |
| `claude-haiku-5-5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `hy3-preview-free` | Hy3 preview Free | 256000 | 64000 | text | yes | yes | 0 | 0 | 2026-04-20 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 65536 | text, image, video | yes | yes | 0.95 | 4 | 2026-04-20 |
| `gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `longcat-2.0-free` | LongCat-2.0 Free | 1000000 | 131072 | text | yes | yes | 0 | 0 | 2026-06-30 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash 1017 | 1000000 | 384000 | text, image | yes | yes | 0.12 | 0.48 | 2026-10-17 |
| `minimax-m3` | MiniMax-M3 | 512000 | 128000 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-06-01 |
| `claude-sonnet-5-5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `claude-opus-4-5` | Claude Opus 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `mistral-large-4` | Mistral Large 4 | 524288 | 262144 | text, image | yes | yes | 0.68 | 2.09 | 2026-10-05 |
| `gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `glm-5-free` | GLM-5 Free | 202752 | 131072 | text | yes | yes | 0 | 0 | 2026-02-12 |
| `qwen3-coder` | Qwen3 Coder | 262144 | 65536 | text | yes | no | 0.45 | 1.8 | 2025-07-22 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `claude-opus-4-1` | Claude Opus 4.1 | 200000 | 32000 | text, image, pdf | yes | yes | 15 | 75 | 2025-08-05 |
| `claude-fable-5-2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `glm-4.7` | GLM-4.7 | 202752 | 131072 | text | yes | yes | 0.6 | 2.2 | 2025-12-22 |
| `cat-jam-free` | Cat Jam Free | 1048576 | 131072 | text | yes | yes | 0 | 0 | 2026-10-12 |
| `flint-40b-free` | Flint 40B Free | 262144 | 65536 | text | yes | yes | 0 | 0 | 2026-10-21 |
| `minimax-m2.5-free` | MiniMax-M2.5 Free | 204800 | 131072 | text | yes | yes | 0 | 0 | 2026-02-12 |
| `gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3 | 15 | 2026-11-18 |
| `kimi-k2.5-free` | Kimi K2.5 Free | 262144 | 262144 | text, image, video | yes | yes | 0 | 0 | 2026-01-27 |
| `inkling-2-small-free` | Inkling 2 Small Free | 1048576 | 262144 | text, image | yes | yes | 0 | 0 | 2026-11-05 |
| `grok-4.7` | Grok 4.7 | 500000 | 500000 | text, image | yes | yes | 2 | 6 | 2026-09-21 |
| `glm-5.3-flash-free` | GLM-5.3-Flash Free | 200000 | 32000 | text, image, video | yes | yes | 0 | 0 | 2026-08-26 |
| `fledge-alpha-free` | Fledge Alpha Free | 1048576 | 131072 | text, image | yes | yes | 0 | 0 | 2026-10-01 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-09 |

## Requirements

- A key from the provider's console, exported as `OPENCODE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://opencode.ai/zen/v1`; `OPENCODE_ZEN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
