# FriendliAI

- **id** `friendli`
- **kind** `openai` — `POST https://api.friendli.ai/serverless/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.friendli.ai/serverless/v1`
- **base override** `FRIENDLI_BASE_URL`
- **models endpoint** `GET /models`
- **key** `FRIENDLI_TOKEN` (environment), or `<state dir>/auth.json`
- **catalog** 6 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `google/gemma-4-31B-it` | Gemma 4 31B IT | 262144 | 32768 | text, image | yes | yes | 0.14 | 0.4 | 2026-04-02 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1048576 | 131072 | text, image, video | yes | yes | 0.15 | 0.5 | 2026-08-26 |
| `zai-org/GLM-5.3` | GLM-5.3 | 1048576 | 131072 | text | yes | yes | 1.26 | 3.96 | 2026-08-14 |
| `zai-org/GLM-5.2` | GLM-5.2 | 1048576 | 131072 | text | yes | yes | 1.4 | 4.4 | 2026-06-13 |
| `zai-org/GLM-5.4` | GLM-5.4 | 1048576 | 131072 | text, image, video | yes | yes | 1.4 | 4.4 | 2026-11-23 |
| `meta-llama-3.3-70b-instruct` | meta-llama-3.3-70b-instruct | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `FRIENDLI_TOKEN` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.friendli.ai/serverless/v1`; `FRIENDLI_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
