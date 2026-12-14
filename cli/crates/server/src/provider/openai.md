# OpenAI

- **id** `openai`
- **kind** `openai` — `POST https://api.openai.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.openai.com/v1`
- **base override** `OPENAI_BASE_URL`
- **models endpoint** `GET /models`
- **key** `OPENAI_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 40 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt-5.2` | GPT-5.2 | 400000 | 128000 | text, image | yes | yes | 1.75 | 14 | 2025-12-11 |
| `gpt-6-astra-healthcare` | GPT-6 Astra Healthcare | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-11-24 |
| `gpt-6.1-terra` | GPT-6.1 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 1 | 5 | 2026-10-26 |
| `gpt-5.4-nano` | GPT-5.4 nano | 400000 | 128000 | text, image | yes | yes | 0.2 | 1.25 | 2026-03-17 |
| `gpt-4.1` | GPT-4.1 | 1047576 | 32768 | text, image, pdf | yes | no | 2 | 8 | 2025-04-14 |
| `gpt-5.3-codex` | GPT-5.3 Codex | 400000 | 128000 | text, image, pdf | yes | yes | 1.75 | 14 | 2026-02-05 |
| `gpt-6.2-sol-healthcare` | GPT-6.2 Sol Healthcare | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-24 |
| `gpt-6-astra` | GPT-6 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 10 | 50 | 2026-09-04 |
| `gpt-daybreak-blue-latest` | Daybreak Blue | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-08-07 |
| `gpt-6.2-sol` | GPT-6.2 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-17 |
| `gpt-5.6-sol` | GPT-5.6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-07-09 |
| `gpt-4o-2024-08-06` | GPT-4o (2024-08-06) | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-08-06 |
| `gpt-5.1` | GPT-5.1 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-11-13 |
| `gpt-6.2-astra-healthcare` | GPT-6.2 Astra Healthcare | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-24 |
| `gpt-5-pro` | GPT-5 Pro | 400000 | 272000 | text, image | yes | yes | 15 | 120 | 2025-10-06 |
| `o3-pro` | o3-pro | 200000 | 100000 | text, image | yes | yes | 20 | 80 | 2025-06-10 |
| `gpt-4o-mini` | GPT-4o mini | 128000 | 16384 | text, image, pdf | yes | no | 0.15 | 0.6 | 2024-07-18 |
| `gpt-5.4-pro` | GPT-5.4 Pro | 1050000 | 128000 | text, image | yes | yes | 30 | 180 | 2026-03-05 |
| `gpt-5.6-luna` | GPT-5.6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.2 | 1.2 | 2026-07-09 |
| `gpt-5` | GPT-5 | 400000 | 128000 | text, image | yes | yes | 1.25 | 10 | 2025-08-07 |
| `gpt-5.5` | GPT-5.5 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-04-23 |
| `gpt-6.1-sol-healthcare` | GPT-6.1 Sol Healthcare | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-11-24 |
| `gpt-5.4-mini` | GPT-5.4 mini | 400000 | 128000 | text, image | yes | yes | 0.75 | 4.5 | 2026-03-17 |
| `gpt-5.4` | GPT-5.4 | 1050000 | 128000 | text, image, pdf | yes | yes | 2.5 | 15 | 2026-03-05 |
| `gpt-4.1-mini` | GPT-4.1 mini | 1047576 | 32768 | text, image, pdf | yes | no | 0.4 | 1.6 | 2025-04-14 |
| `gpt-5-mini` | GPT-5 Mini | 400000 | 128000 | text, image | yes | yes | 0.25 | 2 | 2025-08-07 |
| `o3` | o3 | 200000 | 100000 | text, image, pdf | yes | yes | 2 | 8 | 2025-04-16 |
| `gpt-5.2-pro` | GPT-5.2 Pro | 400000 | 128000 | text, image | yes | yes | 21 | 168 | 2025-12-11 |
| `gpt-4o-2024-11-20` | GPT-4o (2024-11-20) | 128000 | 16384 | text, image | yes | no | 2.5 | 10 | 2024-11-20 |
| `gpt-6.2-astra` | GPT-6.2 Astra | 1050000 | 128000 | text, image, pdf | yes | yes | 8 | 40 | 2026-11-17 |
| `gpt-6-luna` | GPT-6 Luna | 1050000 | 128000 | text, image, pdf | yes | yes | 0.1 | 0.5 | 2026-09-22 |
| `gpt-5-nano` | GPT-5 Nano | 400000 | 128000 | text, image | yes | yes | 0.05 | 0.4 | 2025-08-07 |
| `gpt-4o` | GPT-4o | 128000 | 16384 | text, image, pdf | yes | no | 2.5 | 10 | 2024-05-13 |
| `gpt-5.6` | GPT-5.6 | 1050000 | 128000 | text, image, pdf | yes | yes | 5 | 30 | 2026-07-09 |
| `gpt-daybreak-red-latest` | Daybreak Red | 400000 | 128000 | text, image | yes | yes | 12.5 | 75 | 2026-08-07 |
| `gpt-6.1-sol` | GPT-6.1 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-29 |
| `gpt-5.5-pro` | GPT-5.5 Pro | 1050000 | 128000 | text, image, pdf | yes | yes | 30 | 180 | 2026-04-23 |
| `gpt-6-sol` | GPT-6 Sol | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 10 | 2026-09-22 |
| `gpt-5.6-terra` | GPT-5.6 Terra | 1050000 | 128000 | text, image, pdf | yes | yes | 2 | 12 | 2026-07-09 |
| `o3-mini` | o3-mini | 200000 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `OPENAI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.openai.com/v1`; `OPENAI_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
