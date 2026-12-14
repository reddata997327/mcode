# MiniMax (CN)

- **id** `minimax-cn`
- **kind** `openai` — `POST https://api.minimaxi.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.minimaxi.com/v1`
- **base override** `MINIMAX_CN_BASE_URL`
- **models endpoint** none — catalog only
- **key** `MINIMAX_CN_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 9 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `MiniMax-M2` | MiniMax-M2 | 204800 | 131072 | text | yes | yes | 0.3137 | 1.2549 | 2025-10-27 |
| `MiniMax-M2.7-highspeed` | MiniMax-M2.7-highspeed | 204800 | 131072 | text | yes | yes | 0.6275 | 2.5098 | 2026-03-18 |
| `MiniMax-M2.5` | MiniMax-M2.5 | 204800 | 131072 | text | yes | yes | 0.3137 | 1.2549 | 2026-02-12 |
| `MiniMax-M2.7` | MiniMax-M2.7 | 204800 | 131072 | text | yes | yes | 0.3137 | 1.2549 | 2026-03-18 |
| `MiniMax-M2.5-highspeed` | MiniMax-M2.5-highspeed | 204800 | 131072 | text | yes | yes | 0.6275 | 2.5098 | 2026-02-13 |
| `MiniMax-M3` | MiniMax-M3 | 1000000 | 524288 | text, image, video | yes | yes | 0.3137 | 1.2549 | 2026-06-01 |
| `MiniMax-M4` | MiniMax-M4 | 1000000 | 262144 | text, image | yes | yes | 0.7491 | 2.9963 | 2026-12-03 |
| `MiniMax-M2.1` | MiniMax-M2.1 | 204800 | 131072 | text | yes | yes | 0.3137 | 1.2549 | 2025-12-23 |
| `MiniMax-M3.1-Flash` | MiniMax-M3.1-Flash | 1000000 | 524288 | text, image, video | yes | yes | 0.1494 | 0.5976 | 2026-10-19 |

## Requirements

- A key from the provider's console, exported as `MINIMAX_CN_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.minimaxi.com/v1`; `MINIMAX_CN_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
