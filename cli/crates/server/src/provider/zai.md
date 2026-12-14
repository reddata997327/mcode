# Z.AI (GLM)

- **id** `zai`
- **kind** `openai` — `POST https://api.z.ai/api/paas/v4/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.z.ai/api/paas/v4`
- **base override** `ZAI_BASE_URL`
- **models endpoint** none — catalog only
- **key** `ZAI_API_KEY`, `ZHIPU_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 21 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `glm-5.1` | GLM-5.1 | 202752 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-04-07 |
| `glm-4.7-flashx` | GLM-4.7-FlashX | 202752 | 131072 | text | yes | yes | 0.07 | 0.4 | 2026-01-19 |
| `glm-4.5-flash` | GLM-4.5-Flash | 131072 | 98304 | text | yes | yes | 0 | 0 | 2025-07-28 |
| `glm-4.5v` | GLM-4.5V | 64000 | 16384 | text, image, video | yes | yes | 0.6 | 1.8 | 2025-08-11 |
| `glm-5.3-flashx` | GLM-5.3-FlashX | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0.37 | 1.25 | 2026-09-18 |
| `glm-5` | GLM-5 | 202752 | 131072 | text | yes | yes | 1 | 3.2 | 2026-02-12 |
| `glm-4.5-air` | GLM-4.5-Air | 131072 | 98304 | text | yes | yes | 0.2 | 1.1 | 2025-07-28 |
| `glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `glm-4.6` | GLM-4.6 | 202752 | 131072 | text | yes | yes | 0.6 | 2.2 | 2025-09-30 |
| `glm-4.7-flash` | GLM-4.7-Flash | 202752 | 131072 | text | yes | yes | 0 | 0 | 2026-01-19 |
| `glm-5.3` | GLM-5.3 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-08-14 |
| `glm-4.5` | GLM-4.5 | 131072 | 98304 | text | yes | yes | 0.6 | 2.2 | 2025-07-28 |
| `glm-4-32b-0414-128k` | GLM-4-32B-0414-128K | 128000 | 16384 | text | yes | no | 0.1 | 0.1 | 2025-04-14 |
| `glm-5-turbo` | GLM-5-Turbo | 202752 | 131072 | text | yes | yes | 1.2 | 4 | 2026-03-16 |
| `glm-4.6v` | GLM-4.6V | 131072 | 32768 | text, image, video | yes | yes | 0.3 | 0.9 | 2025-12-08 |
| `glm-5.2` | GLM-5.2 | 1000000 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `glm-4.6v-flash` | GLM-4.6V-Flash | 131072 | 32768 | text, image, video | yes | yes | 0 | 0 | 2025-12-08 |
| `glm-5.4` | GLM-5.4 | 1000000 | 131072 | text, image, video, pdf | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `glm-5.3-flashx-legal` | GLM-5.3-FlashX-Legal | 1000000 | 131072 | text, image, video, pdf | yes | yes | 0.37 | 1.25 | 2026-11-02 |
| `glm-4.7` | GLM-4.7 | 202752 | 131072 | text | yes | yes | 0.6 | 2.2 | 2025-12-22 |
| `glm-5v-turbo` | GLM-5V-Turbo | 202752 | 131072 | text, image, video, pdf | yes | yes | 1.2 | 4 | 2026-04-01 |

## Requirements

- A key from the provider's console, exported as `ZAI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.z.ai/api/paas/v4`; `ZAI_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
