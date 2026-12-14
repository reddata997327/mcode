# Ollama Cloud

- **id** `ollama-cloud`
- **kind** `openai` — `POST https://ollama.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://ollama.com/v1`
- **base override** `OLLAMA_CLOUD_BASE_URL`
- **models endpoint** `GET /models`
- **key** `OLLAMA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 30 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `minimax-m3.1-flash` | MiniMax-M3.1-Flash | 1000000 | 524288 | text, image, video | yes | yes | 0.15 | 0.6 | 2026-10-19 |
| `mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `ergo` | Ergo 1.0 | 1048576 | 131072 | text | yes | yes | 1.1 | 3.3 | 2026-12-01 |
| `deepseek-v4.1-flash:1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-10-17 |
| `kimi-k2.7-code` | kimi-k2.7-code | 262144 | 262144 | text, image | yes | yes | 0.95 | 4 | 2026-06-12 |
| `minimax-m2.7` | minimax-m2.7 | 196608 | 196608 | text | yes | yes | 0.3 | 1.2 | 2026-03-18 |
| `gpt-oss:20b` | gpt-oss:20b | 131072 | 131072 | text | yes | yes | 0.07 | 0.3 | 2025-08-05 |
| `inkling-2-small` | Inkling 2 Small | 1048576 | 262144 | text, image | yes | yes | 0.3 | 1 | 2026-11-05 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 131072 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `deepseek-v4-pro` | deepseek-v4-pro | 1048576 | 65536 | text | yes | yes | 0.66 | 1.98 | 2026-04-24 |
| `kimi-k3` | kimi-k3 | 1048576 | 1048576 | text, image | yes | yes | 3 | 15 | 2026-07-16 |
| `muse-spark-open` | Muse Spark Open | 1048576 | 131072 | text, image | yes | yes | 1.25 | 4.25 | 2026-10-15 |
| `glm-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `gemma4:31b` | gemma4:31b | 262144 | 262144 | text, image | yes | yes | 0.14 | 0.4 | 2026-04-02 |
| `nemotron-3-nano:30b` | nemotron-3-nano:30b | 1048576 | 131072 | text | yes | yes | 0.06 | 0.24 | 2025-12-15 |
| `gpt-oss:120b` | gpt-oss:120b | 131072 | 131072 | text | yes | yes | 0.15 | 0.6 | 2025-08-05 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image | yes | yes | 2 | 10 | 2026-10-23 |
| `glm-5.2` | GLM-5.2 | 976000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `mistral-large-3:675b` | mistral-large-3:675b | 262144 | 262144 | text, image | yes | no | 0.5 | 1.5 | 2025-12-02 |
| `hy4` | hy4 | 1048576 | 65536 | text, image | yes | yes | 0.834 | 2.501 | 2026-11-04 |
| `mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image | yes | yes | 0.14 | 0.28 | 2026-09-22 |
| `glm-5.4` | GLM-5.4 | 1048576 | 131072 | text, image | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `beam` | Beam 1.0 501B A23B | 1048576 | 131072 | text | yes | yes | - | - | 2026-10-05 |
| `kimi-k2.6` | kimi-k2.6 | 262144 | 262144 | text, image | yes | yes | 0.95 | 4 | 2026-04-20 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-09-10 |
| `minimax-m3` | minimax-m3 | 512000 | 131072 | text, image, video | yes | yes | 0.6 | 2.4 | 2026-06-01 |
| `mistral-large-4` | Mistral Large 4 | 1048576 | 262144 | text, image | yes | yes | 0.68 | 2.09 | 2026-10-05 |
| `nemotron-3-ultra` | nemotron-3-ultra | 262144 | 128000 | text | yes | yes | 0.1 | 3 | 2026-06-04 |
| `deepseek-v4-pro:0813` | DeepSeek V4 Pro 0813 | 1048576 | 65536 | text | yes | yes | 0.66 | 1.98 | 2026-08-13 |
| `nemotron-3-super` | nemotron-3-super | 262144 | 65536 | text | yes | yes | 0.015 | 0.6 | 2026-03-11 |

## Requirements

- A key from the provider's console, exported as `OLLAMA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://ollama.com/v1`; `OLLAMA_CLOUD_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
