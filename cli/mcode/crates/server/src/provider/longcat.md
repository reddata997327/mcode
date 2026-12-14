# Meituan LongCat

- **id** `longcat`
- **kind** `openai` — `POST https://api.longcat.chat/openai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.longcat.chat/openai/v1`
- **base override** `LONGCAT_BASE_URL`
- **models endpoint** `GET /models`
- **key** `LONGCAT_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 3 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `LongCat-2.0` | LongCat-2.0 | 1048576 | 131072 | text | yes | yes | 0.3 | 1.2 | 2026-06-30 |
| `LongCat-2.5` | LongCat-2.5 | 1048576 | 262144 | text, image, video | yes | yes | 0.3 | 1.2 | 2026-11-02 |
| `LongCat-Flash-Chat` | LongCat-Flash-Chat | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `LONGCAT_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.longcat.chat/openai/v1`; `LONGCAT_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
