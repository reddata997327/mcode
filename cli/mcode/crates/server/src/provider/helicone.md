# Helicone AI Gateway

- **id** `helicone`
- **kind** `openai` — `POST https://ai-gateway.helicone.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://ai-gateway.helicone.ai/v1`
- **base override** `HELICONE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `HELICONE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 86 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-4.1-nano` | OpenAI GPT-4.1 Nano | 1047576 | 32768 | text, image | yes | no | 0.1 | 0.4 | 2025-04-14 |
| `llama-3.1-8b-instant` | Meta Llama 3.1 8B Instant | 131072 | 32678 | text | yes | no | 0.05 | 0.08 | 2024-07-23 |
| `llama-3.3-70b-instruct` | Meta Llama 3.3 70B Instruct | 128000 | 16400 | text | yes | no | 0.13 | 0.39 | 2024-12-06 |
| `gemma2-9b-it` | Google Gemma 2 | 8192 | 8192 | text | no | no | 0.01 | 0.03 | 2024-06-25 |
| `qwen3-vl-235b-a22b-instruct` | Qwen3 VL 235B A22B Instruct | 256000 | 16384 | text, image, video | yes | no | 0.3 | 1.5 | 2025-09-23 |
| `ernie-4.5-21b-a3b-thinking` | Baidu Ernie 4.5 21B A3B Thinking | 128000 | 8000 | text | no | yes | 0.07 | 0.28 | 2025-03-16 |
| `claude-3-haiku-20240307` | Anthropic: Claude 3 Haiku | 200000 | 4096 | text, image | yes | no | 0.25 | 1.25 | 2024-03-13 |
| `claude-4.5-haiku` | Anthropic: Claude 4.5 Haiku | 200000 | 8192 | text, image | yes | yes | 1 | 5 | 2025-10-15 |
| `deepseek-v3.1-terminus` | DeepSeek V3.1 Terminus | 128000 | 16384 | text | yes | yes | 0.27 | 1 | 2025-09-22 |
| `llama-3.3-70b-versatile` | Meta Llama 3.3 70B Versatile | 131072 | 32678 | text | yes | no | 0.59 | 0.79 | 2024-12-06 |
| `gpt-oss-20b` | OpenAI GPT-OSS 20b | 131072 | 131072 | text | yes | yes | 0.05 | 0.2 | 2025-08-05 |
| `grok-4` | xAI Grok 4 | 256000 | 256000 | text | yes | no | 3 | 15 | 2024-07-09 |
| `gpt-4.1` | OpenAI GPT-4.1 | 1047576 | 32768 | text, image | yes | no | 2 | 8 | 2025-04-14 |
| `sonar-deep-research` | Perplexity Sonar Deep Research | 127000 | 4096 | text | no | yes | 2 | 8 | 2025-02-01 |
| `gpt-5-chat-latest` | OpenAI GPT-5 Chat Latest | 128000 | 16384 | text, image | yes | no | 1.25 | 10 | 2025-08-07 |
| `hermes-2-pro-llama-3-8b` | Hermes 2 Pro Llama 3 8B | 131072 | 131072 | text | yes | no | 0.14 | 0.14 | 2024-04-30 |
| `gemini-2.5-flash` | Google Gemini 2.5 Flash | 1048576 | 65535 | text, image | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `grok-3-mini` | xAI Grok 3 Mini | 131072 | 131072 | text | yes | no | 0.3 | 0.5 | 2024-06-01 |
| `qwen3-next-80b-a3b-instruct` | Qwen3 Next 80B A3B Instruct | 262000 | 16384 | text | yes | no | 0.14 | 1.4 | 2025-09 |
| `o3-mini` | OpenAI o3 Mini | 200000 | 100000 | text | yes | yes | 1.1 | 4.4 | 2024-12-20 |
| `sonar-reasoning` | Perplexity Sonar Reasoning | 127000 | 4096 | text | no | yes | 1 | 5 | 2025-01-27 |
| `gpt-5.1` | OpenAI GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `gpt-5-pro` | OpenAI: GPT-5 Pro | 128000 | 32768 | text | yes | yes | 15 | 120 | 2025-10-06 |
| `qwen3-235b-a22b-thinking` | Qwen3 235B A22B Thinking | 262144 | 81920 | text | no | yes | 0.3 | 2.9 | 2025-07-25 |
| `gemini-2.5-flash-lite` | Google Gemini 2.5 Flash Lite | 1048576 | 65535 | text, image | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `grok-4-1-fast-non-reasoning` | xAI Grok 4.1 Fast Non-Reasoning | 2000000 | 30000 | text, image | yes | no | 0.2 | 0.5 | 2025-11-19 |
| `gpt-5.1-codex` | OpenAI: GPT-5.1 Codex | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `o3-pro` | OpenAI o3 Pro | 200000 | 100000 | text, image | yes | yes | 20 | 80 | 2025-06-10 |
| `qwen3-coder-30b-a3b-instruct` | Qwen3 Coder 30B A3B Instruct | 262144 | 262144 | text | yes | no | 0.1 | 0.3 | 2025-07-31 |
| `gpt-4o-mini` | OpenAI GPT-4o-mini | 128000 | 16384 | text, image | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `gpt-5` | OpenAI GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `gemma-3-12b-it` | Google Gemma 3 12B | 131072 | 8192 | text, image | no | no | 0.05 | 0.1 | 2025-03-12 |
| `qwen3-30b-a3b` | Qwen3 30B A3B | 41000 | 41000 | text | yes | no | 0.08 | 0.29 | 2025-04-28 |
| `kimi-k2-0905` | Kimi K2 (09/05) | 262144 | 16384 | text | yes | no | 0.5 | 2 | 2025-09-05 |
| `mistral-small` | Mistral Small 3.2 | 128000 | 16384 | text, image | yes | no | 0.075 | 0.2 | 2025-06-20 |
| `gpt-5-codex` | OpenAI: GPT-5 Codex | 400000 | 128000 | text | yes | yes | 1.25 | 10 | 2025-09-15 |
| `glm-4.6` | Zai GLM-4.6 | 202752 | 131072 | text | yes | yes | 0.45 | 1.5 | 2025-09-30 |
| `gpt-oss-120b` | OpenAI GPT-OSS 120b | 131072 | 131072 | text | yes | yes | 0.04 | 0.16 | 2025-08-05 |
| `claude-3.5-sonnet-v2` | Anthropic: Claude 3.5 Sonnet v2 | 200000 | 8192 | text, image | yes | no | 3 | 15 | 2024-10-22 |
| `deepseek-v3.2` | DeepSeek V3.2 | 163840 | 65536 | text | yes | no | 0.27 | 0.41 | 2025-12-01 |
| `deepseek-v3` | DeepSeek V3 | 128000 | 8192 | text | yes | no | 0.56 | 1.68 | 2024-12-26 |
| `llama-3.1-8b-instruct` | Meta Llama 3.1 8B Instruct | 16384 | 16384 | text | yes | no | 0.02 | 0.05 | 2024-07-23 |
| `o1` | OpenAI: o1 | 200000 | 100000 | text | no | yes | 15 | 60 | 2024-12-05 |
| `grok-4-1-fast-reasoning` | xAI Grok 4.1 Fast Reasoning | 2000000 | 2000000 | text, image | yes | yes | 0.2 | 0.5 | 2025-11-19 |
| `claude-4.5-sonnet` | Anthropic: Claude Sonnet 4.5 | 200000 | 64000 | text, image | yes | yes | 3 | 15 | 2025-09-29 |
| `kimi-k2-thinking` | Kimi K2 Thinking | 256000 | 256000 | text | yes | yes | 0.48 | 2 | 2025-11-06 |
| `gpt-4.1-mini` | OpenAI GPT-4.1 Mini | 1047576 | 32768 | text, image | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `claude-sonnet-4` | Anthropic: Claude Sonnet 4 | 200000 | 64000 | text, image | yes | yes | 3 | 15 | 2025-05-22 |
| `llama-4-maverick` | Meta Llama 4 Maverick 17B 128E | 131072 | 8192 | text, image | yes | no | 0.15 | 0.6 | 2025-04-05 |
| `gemini-3-pro-preview` | Google Gemini 3 Pro Preview | 1048576 | 65536 | text, image, audio, video | yes | yes | 2 | 12 | 2025-11-18 |
| `chatgpt-4o-latest` | OpenAI ChatGPT-4o | 128000 | 16384 | text, image | yes | no | 5 | 20 | 2024-08-14 |
| `gpt-5.1-codex-mini` | OpenAI: GPT-5.1 Codex Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-11-13 |
| `gpt-5-mini` | OpenAI GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `o3` | OpenAI o3 | 200000 | 100000 | text, image | yes | yes | 2 | 8 | 2025-04-16 |
| `sonar-reasoning-pro` | Perplexity Sonar Reasoning Pro | 127000 | 4096 | text | no | yes | 2 | 8 | 2024-01-01 |
| `claude-3.7-sonnet` | Anthropic: Claude 3.7 Sonnet | 200000 | 64000 | text, image | yes | yes | 3 | 15 | 2025-02-19 |
| `sonar-pro` | Perplexity Sonar Pro | 200000 | 4096 | text | no | no | 3 | 15 | 2025-01-21 |
| `o4-mini` | OpenAI o4 Mini | 200000 | 100000 | text, image | yes | yes | 1.1 | 4.4 | 2025-04-16 |
| `deepseek-reasoner` | DeepSeek Reasoner | 128000 | 64000 | text | no | yes | 0.56 | 1.68 | 2025-12-01 |
| `sonar` | Perplexity Sonar | 127000 | 4096 | text | no | no | 1 | 1 | 2025-01-21 |
| `claude-haiku-4-5-20251001` | Anthropic: Claude 4.5 Haiku (20251001) | 200000 | 8192 | text, image | yes | yes | 1 | 5 | 2025-10-15 |
| `o1-mini` | OpenAI: o1-mini | 128000 | 65536 | text | no | yes | 1.1 | 4.4 | 2025-01-01 |
| `claude-3.5-haiku` | Anthropic: Claude 3.5 Haiku | 200000 | 8192 | text, image | yes | no | 0.8 | 4 | 2024-10-22 |
| `grok-4-fast-non-reasoning` | xAI Grok 4 Fast Non-Reasoning | 2000000 | 30000 | text, image, audio | yes | no | 0.2 | 0.5 | 2025-09-19 |
| `kimi-k2-0711` | Kimi K2 (07/11) | 131072 | 16384 | text | yes | no | 0.57 | 2.3 | 2025-07-11 |
| `llama-4-scout` | Meta Llama 4 Scout 17B 16E | 131072 | 8192 | text, image | yes | no | 0.08 | 0.3 | 2025-04-05 |
| `qwen3-32b` | Qwen3 32B | 131072 | 40960 | text | yes | yes | 0.29 | 0.59 | 2025-04-28 |
| `deepseek-tng-r1t2-chimera` | DeepSeek TNG R1T2 Chimera | 130000 | 130000 | text | yes | yes | 0.3 | 1.2 | 2025-07-02 |
| `claude-opus-4` | Anthropic: Claude Opus 4 | 200000 | 32000 | text, image | yes | yes | 15 | 75 | 2025-05-22 |
| `gpt-5-nano` | OpenAI GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `gpt-4o` | OpenAI GPT-4o | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-05-13 |
| `claude-4.5-opus` | Anthropic: Claude Opus 4.5 | 200000 | 64000 | text, image | yes | yes | 5 | 25 | 2025-11-24 |
| `qwen2.5-coder-7b-fast` | Qwen2.5 Coder 7B fast | 32000 | 8192 | text | no | no | 0.03 | 0.09 | 2024-09-15 |
| `deepseek-r1-distill-llama-70b` | DeepSeek R1 Distill Llama 70B | 128000 | 4096 | text | yes | yes | 0.03 | 0.13 | 2025-01-20 |
| `qwen3-coder` | Qwen3 Coder 480B A35B Instruct Turbo | 262144 | 16384 | text | yes | no | 0.22 | 0.95 | 2025-07-22 |
| `mistral-nemo` | Mistral Nemo | 128000 | 16400 | text | no | no | 20 | 40 | 2024-07-18 |
| `claude-opus-4-1` | Anthropic: Claude Opus 4.1 | 200000 | 32000 | text, image | yes | yes | 15 | 75 | 2025-08-05 |
| `claude-opus-4-1-20250805` | Anthropic: Claude Opus 4.1 (20250805) | 200000 | 32000 | text, image | yes | yes | 15 | 75 | 2025-08-05 |
| `mistral-large-2411` | Mistral-Large | 128000 | 32768 | text | yes | no | 2 | 6 | 2024-11-18 |
| `llama-3.1-8b-instruct-turbo` | Meta Llama 3.1 8B Instruct Turbo | 128000 | 128000 | text | yes | no | 0.02 | 0.03 | 2024-07-23 |
| `gemini-2.5-pro` | Google Gemini 2.5 Pro | 1048576 | 65536 | text, image | yes | yes | 1.25 | 10 | 2025-06-17 |
| `grok-code-fast-1` | xAI Grok Code Fast 1 | 256000 | 10000 | text | yes | yes | 0.2 | 1.5 | 2025-08-28 |
| `claude-sonnet-4-5-20250929` | Anthropic: Claude Sonnet 4.5 (20250929) | 200000 | 64000 | text, image | yes | yes | 3 | 15 | 2025-09-29 |
| `grok-4-fast-reasoning` | xAI: Grok 4 Fast Reasoning | 2000000 | 30000 | text, image | yes | yes | 0.2 | 0.5 | 2025-09-19 |
| `grok-3` | xAI Grok 3 | 131072 | 131072 | text | yes | no | 3 | 15 | 2024-06-01 |
| `gpt-5.1-chat-latest` | OpenAI GPT-5.1 Chat | 128000 | 16384 | text, image | yes | no | 1.25 | 10 | 2025-11-13 |

## Requirements

- A key from the provider's console, exported as `HELICONE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://ai-gateway.helicone.ai/v1`; `HELICONE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
