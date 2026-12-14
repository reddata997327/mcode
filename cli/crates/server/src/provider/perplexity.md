# Perplexity

- **id** `perplexity`
- **kind** `openai` — `POST https://api.perplexity.ai/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.perplexity.ai`
- **base override** `PERPLEXITY_BASE_URL`
- **models endpoint** none — catalog only
- **key** `PERPLEXITY_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 5 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `sonar-deep-research` | Perplexity Sonar Deep Research | 128000 | 32768 | text | no | yes | 2 | 8 | 2025-02-01 |
| `sonar-reasoning-pro` | Sonar Reasoning Pro | 128000 | 4096 | text, image | no | yes | 2 | 8 | 2024-01-01 |
| `sonar-pro` | Sonar Pro | 200000 | 8192 | text, image | no | no | 3 | 15 | 2025-01-21 |
| `sonar` | Sonar | 128000 | 4096 | text | no | no | 1 | 1 | 2025-01-21 |
| `sonar-reasoning` | sonar-reasoning | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `PERPLEXITY_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.perplexity.ai`; `PERPLEXITY_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
