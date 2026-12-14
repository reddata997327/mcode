# Xiaomi MiMo

- **id** `xiaomi`
- **kind** `openai` — `POST https://api.xiaomimimo.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.xiaomimimo.com/v1`
- **base override** `XIAOMI_BASE_URL`
- **models endpoint** `GET /models`
- **key** `XIAOMI_API_KEY`, `MIMO_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 3 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `mimo-v2.6-pro` | MiMo-V2.6-Pro | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.435 | 0.87 | 2026-09-22 |
| `mimo-v2.6-pro-ultraspeed` | MiMo-V2.6-Pro-UltraSpeed | 1048576 | 131072 | text, image, audio, video | yes | yes | 4.35 | 8.7 | 2026-09-22 |
| `mimo-v2.6-flash` | MiMo-V2.6-Flash | 1048576 | 131072 | text, image, audio, video | yes | yes | 0.14 | 0.28 | 2026-09-22 |

## Requirements

- A key from the provider's console, exported as `XIAOMI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.xiaomimimo.com/v1`; `XIAOMI_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
