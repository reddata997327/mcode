# Berget AI

- **id** `berget`
- **kind** `openai` — `POST https://api.berget.ai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.berget.ai/v1`
- **base override** `BERGET_BASE_URL`
- **models endpoint** `GET /models`
- **key** `BERGET_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 4 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `moonshotai/Kimi-K3.1-Pro` | Kimi K3.1 Pro | 327680 | 32768 | text, image | yes | yes | 3.2967 | 10.989 | 2026-10-23 |
| `google/gemma-4-31B-it` | Gemma 4 31B Instruct | 128000 | 8192 | audio, image, text, video | yes | yes | 0.280375 | 0.56075 | 2026-04-02 |
| `zai-org/GLM-5.3-Flash` | GLM-5.3-Flash | 1048576 | 16384 | text, image, video | yes | yes | 0.29 | 0.58 | 2026-08-26 |
| `mistralai/Mistral-Small-3.2-24B-Instruct-2506` | Mistral Small 3.2 24B Instruct 2506 | 32000 | 8192 | text | yes | yes | 0.33645 | 0.33645 | 2025-06-20 |

## Requirements

- A key from the provider's console, exported as `BERGET_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.berget.ai/v1`; `BERGET_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
