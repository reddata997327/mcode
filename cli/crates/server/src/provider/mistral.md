# Mistral AI

- **id** `mistral`
- **kind** `openai` — `POST https://api.mistral.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.mistral.ai/v1`
- **base override** `MISTRAL_BASE_URL`
- **models endpoint** `GET /models`
- **key** `MISTRAL_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 22 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `magistral-medium-latest` | Magistral Medium (latest) | 262144 | 262144 | text, image, pdf | yes | yes | 1.5 | 7.5 | 2025-03-17 |
| `codestral-2508` | Codestral 25.08 | 256000 | 8192 | text, pdf | yes | no | 0.3 | 0.9 | 2025-07-30 |
| `mistral-medium-2604` | Mistral Medium 3.5 | 262144 | 262144 | text, image, pdf | yes | yes | 1.5 | 7.5 | 2026-04-28 |
| `ministral-14b-latest` | Ministral 3 14B (latest) | 262144 | 262144 | text, image, pdf | yes | no | 0.2 | 0.2 | 2025-12-02 |
| `mistral-large-latest` | Mistral Large (latest) | 1048576 | 262144 | text, image, pdf | yes | yes | 0.7 | 2.1 | 2026-10-05 |
| `ministral-14b-2512` | Ministral 3 14B | 262144 | 262144 | text, image, pdf | yes | no | 0.2 | 0.2 | 2025-12-02 |
| `zai-glm-5-4` | GLM-5.4 | 1048576 | 128000 | text, image | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `deepseek-v4-1-flash-1017` | DeepSeek V4.1 Flash 1017 | 1048576 | 128000 | text, image | yes | yes | 0.3 | 1.2 | 2026-10-17 |
| `voxtral-small-latest` | Voxtral Small (latest) | 32768 | 32000 | text, audio, pdf | yes | no | 0.1 | 0.3 | 2025-07-15 |
| `ministral-3b-2512` | Ministral 3 3B | 131072 | 131072 | text, image, pdf | yes | no | 0.1 | 0.1 | 2025-12-02 |
| `ministral-3b-latest` | Ministral 3 3B (latest) | 131072 | 131072 | text, image, pdf | yes | no | 0.1 | 0.1 | 2025-12-02 |
| `voxtral-small-2507` | Voxtral Small | 32768 | 32000 | text, audio, pdf | yes | no | 0.1 | 0.3 | 2025-07-15 |
| `mistral-small-2603` | Mistral Small 4 | 262144 | 256000 | text, image, pdf | yes | yes | 0.15 | 0.6 | 2026-03-16 |
| `ministral-8b-2512` | Ministral 3 8B | 262144 | 262144 | text, image, pdf | yes | no | 0.15 | 0.15 | 2025-12-02 |
| `zai-glm-5-3-flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, pdf | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-glm-5-3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `ministral-8b-latest` | Ministral 3 8B (latest) | 262144 | 262144 | text, image, pdf | yes | no | 0.15 | 0.15 | 2025-12-02 |
| `mistral-medium-latest` | Mistral Medium (latest) | 262144 | 262144 | text, image, pdf | yes | yes | 1.5 | 7.5 | 2026-04-28 |
| `mistral-large-2512` | Mistral Large 3 | 262144 | 262144 | text, image, pdf | yes | no | 0.5 | 1.5 | 2025-12-02 |
| `mistral-large-4` | Mistral Large 4 | 1048576 | 262144 | text, image, pdf | yes | yes | 0.7 | 2.1 | 2026-10-05 |
| `mistral-small-latest` | Mistral Small (latest) | 262144 | 256000 | text, image, pdf | yes | yes | 0.15 | 0.6 | 2026-03-16 |
| `codestral-latest` | Codestral (latest) | 256000 | 4096 | text, pdf | yes | no | 0.3 | 0.9 | 2024-05-29 |

## Requirements

- A key from the provider's console, exported as `MISTRAL_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.mistral.ai/v1`; `MISTRAL_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
