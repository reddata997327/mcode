# Moonshot AI (CN)

- **id** `moonshot-cn`
- **kind** `openai` — `POST https://api.moonshot.cn/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.moonshot.cn/v1`
- **base override** `MOONSHOT_CN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `MOONSHOT_CN_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 7 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `kimi-k2.7-code` | Kimi K2.7 Code | 262144 | 262144 | text, image, video | yes | yes | 0.9711 | 4.0337 | 2026-06-12 |
| `kimi-k3.1-pro-highspeed` | Kimi K3.1 Pro Highspeed | 1048576 | 1048576 | text, image, video | yes | yes | 3.8874 | 20.3342 | 2026-10-23 |
| `kimi-k3` | Kimi K3 | 1048576 | 1048576 | text, image, video | yes | yes | 2.9879 | 14.9395 | 2026-07-16 |
| `kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 1048576 | text, image, video | yes | yes | 1.9437 | 10.1671 | 2026-10-23 |
| `kimi-k2.7-code-highspeed` | Kimi K2.7 Code HighSpeed | 262144 | 262144 | text, image, video | yes | yes | 1.9421 | 8.0673 | 2026-06-12 |
| `kimi-k2.6` | Kimi K2.6 | 262144 | 262144 | text, image, video | yes | yes | 0.9711 | 4.0337 | 2026-04-20 |
| `kimi-k2-0905-preview` | kimi-k2-0905-preview | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `MOONSHOT_CN_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.moonshot.cn/v1`; `MOONSHOT_CN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
