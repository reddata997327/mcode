# Vultr Inference

- **id** `vultr`
- **kind** `openai` — `POST https://api.vultrinference.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.vultrinference.com/v1`
- **base override** `VULTR_BASE_URL`
- **models endpoint** `GET /models`
- **key** `VULTR_INFERENCE_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 9 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `qwen3.8-27b` | Qwen3.8 27B | 262144 | 131072 | text, image, video | yes | yes | 0.15 | 1 | 2026-08-14 |
| `mimo-v2.6-flash-rl` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.1 | 0.25 | 2026-09-22 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.1 | 0.35 | 2026-08-26 |
| `nemotron-3.5-content-safety` | Nemotron 3.5 Content Safety | 131072 | 8192 | text, image | no | yes | 0.05 | 0.15 | 2026-06-02 |
| `glm-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 0.75 | 3 | 2026-08-14 |
| `mimo-v2.6-pro-rl` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.4 | 0.8 | 2026-09-22 |
| `qwen3.8-flash-next` | Qwen3.8 Flash Next | 262144 | 131072 | text, image, video | yes | yes | 0.1 | 0.2 | 2026-08-27 |
| `deepseek-v4.1-flash` | DeepSeek V4.1 Flash | 1048576 | 384000 | text, image | yes | yes | 0.15 | 0.6 | 2026-09-10 |
| `nemotron-3-nano-omni-30b-a3b-reasoning` | Nemotron 3 Nano Omni 30B A3B Reasoning | 262144 | 65536 | text, image, video, audio | yes | yes | 0.1 | 0.25 | 2026-04-28 |

## Requirements

- A key from the provider's console, exported as `VULTR_INFERENCE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.vultrinference.com/v1`; `VULTR_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
