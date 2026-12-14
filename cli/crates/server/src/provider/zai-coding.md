# Z.AI Coding Plan

- **id** `zai-coding`
- **kind** `openai` — `POST https://api.z.ai/api/coding/paas/v4/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.z.ai/api/coding/paas/v4`
- **base override** `ZAI_CODING_BASE_URL`
- **models endpoint** none — catalog only
- **key** `ZAI_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 2 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `glm-4.6` | glm-4.6 | 131072 | 8192 | text | yes | no | - | - | - |
| `glm-4.5` | glm-4.5 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `ZAI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.z.ai/api/coding/paas/v4`; `ZAI_CODING_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
