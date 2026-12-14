# GitHub Models

- **id** `github-models`
- **kind** `openai` — `POST https://models.github.ai/inference/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://models.github.ai/inference`
- **base override** `GITHUB_MODELS_BASE_URL`
- **models endpoint** none — catalog only
- **key** `GITHUB_TOKEN` (environment), or `<state dir>/auth.json`
- **catalog** 2 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `openai/gpt-4.1` | openai/gpt-4.1 | 1047576 | 8192 | text | yes | no | - | - | - |
| `meta/llama-3.3-70b-instruct` | meta/llama-3.3-70b-instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `GITHUB_TOKEN` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://models.github.ai/inference`; `GITHUB_MODELS_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
