# Anthropic

- **id** `anthropic`
- **kind** `anthropic` — `POST https://api.anthropic.com/v1/messages`, `x-api-key: <key>`, `anthropic-version: 2023-06-01`
- **base** `https://api.anthropic.com/v1`
- **base override** `ANTHROPIC_BASE_URL`
- **models endpoint** `GET /models?limit=1000`
- **key** `ANTHROPIC_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 19 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `claude-opus-4-8` | Claude Opus 4.8 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-05-28 |
| `claude-opus-5-5` | Claude Opus 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 4 | 20 | 2026-09-22 |
| `claude-opus-4-7` | Claude Opus 4.7 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-04-14 |
| `claude-fable-5-1` | Claude Fable 5.1 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-01 |
| `claude-opus-5` | Claude Opus 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-07-24 |
| `claude-sonnet-5` | Claude Sonnet 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-06-29 |
| `claude-opus-4-6` | Claude Opus 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 5 | 25 | 2026-02-04 |
| `claude-haiku-4-5-20251001` | Claude Haiku 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `claude-sonnet-4-6` | Claude Sonnet 4.6 | 1000000 | 128000 | text, image, pdf | yes | yes | 3 | 15 | 2026-02-17 |
| `claude-haiku-4-5` | Claude Haiku 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 1 | 5 | 2025-10-15 |
| `claude-haiku-5-5` | Claude Haiku 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-10-07 |
| `claude-sonnet-5-5` | Claude Sonnet 5.5 | 1000000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-28 |
| `claude-opus-4-5` | Claude Opus 4.5 (latest) | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `claude-fable-5-2` | Claude Fable 5.2 | 1000000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-09 |
| `claude-opus-4-5-20251101` | Claude Opus 4.5 | 200000 | 64000 | text, image, pdf | yes | yes | 5 | 25 | 2025-11-24 |
| `claude-fable-5` | Claude Fable 5 | 1000000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-06-07 |
| `claude-sonnet-4-5` | claude-sonnet-4-5 | 200000 | 8192 | text | yes | no | - | - | - |
| `claude-opus-4-1` | claude-opus-4-1 | 200000 | 8192 | text | yes | no | - | - | - |
| `claude-3-5-haiku-latest` | claude-3-5-haiku-latest | 200000 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `ANTHROPIC_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.anthropic.com/v1`; `ANTHROPIC_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
