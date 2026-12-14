# Google Gemini

- **id** `google`
- **kind** `openai` — `POST https://generativelanguage.googleapis.com/v1beta/openai/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://generativelanguage.googleapis.com/v1beta/openai`
- **base override** `GOOGLE_BASE_URL`
- **models endpoint** `GET /models`
- **key** `GEMINI_API_KEY`, `GOOGLE_API_KEY`, `GOOGLE_GENERATIVE_AI_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 26 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `gemini-4-argon` | Gemini 4 Argon | 1048576 | 32768 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-10-13 |
| `gemini-3.1-flash-lite` | Gemini 3.1 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.25 | 1.5 | 2026-05-07 |
| `deep-research-max-preview-04-2026` | Deep Research Max Preview (Apr-21-2026) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-04-21 |
| `gemini-2.5-flash` | Gemini 2.5 Flash | 1048576 | 65536 | text, image, audio, video, pdf | yes | yes | 0.3 | 2.5 | 2025-06-17 |
| `gemini-3.7-flash` | Gemini 3.7 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-08-13 |
| `gemma-4-31b-it` | Gemma 4 31B IT | 262144 | 32768 | text, image | yes | yes | 0 | 0 | 2026-04-02 |
| `gemini-3.8-flash` | Gemini 3.8 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `gemini-3.1-pro-preview-customtools` | Gemini 3.1 Pro Preview Custom Tools | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `gemini-2.5-flash-lite` | Gemini 2.5 Flash-Lite | 1048576 | 65536 | text, image, audio, video, pdf | yes | yes | 0.1 | 0.4 | 2025-07-22 |
| `gemini-4-carbon` | Gemini 4 Carbon | 1048576 | 32768 | text, image, video, audio, pdf | yes | yes | 4 | 20 | 2026-11-10 |
| `gemini-3.1-pro-preview` | Gemini 3.1 Pro Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `gemini-3-flash-preview` | Gemini 3 Flash Preview | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.5 | 3 | 2025-12-17 |
| `deep-research-preview-04-2026` | Deep Research Preview (Apr-21-2026) | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-04-21 |
| `gemini-flash-latest` | Gemini Flash Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-09-02 |
| `gemini-3.1-flash-live-preview` | Gemini 3.1 Flash Live Preview | 131072 | 65536 | text, image, video, audio | yes | yes | 0.75 | 4.5 | 2026-03-26 |
| `gemini-3.5-flash-lite` | Gemini 3.5 Flash Lite | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `gemini-3.5-live-translate-preview` | Gemini 3.5 Live Translate Preview | 16384 | 16384 | audio | no | no | 3.5 | 21 | 2026-06-09 |
| `gemini-flash-lite-latest` | Gemini Flash-Lite Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.3 | 2.5 | 2026-07-21 |
| `gemini-3.6-flash` | Gemini 3.6 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 0.75 | 3.75 | 2026-07-21 |
| `gemini-4-hydrogen` | Gemini 4 Hydrogen | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 7.5 | 2026-11-12 |
| `gemini-3.5-flash` | Gemini 3.5 Flash | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 1.5 | 9 | 2026-05-19 |
| `gemini-pro-latest` | Gemini Pro Latest | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 2 | 12 | 2026-02-19 |
| `gemma-4-26b-a4b-it` | Gemma 4 26B A4B IT | 262144 | 32768 | text, image | yes | yes | 0 | 0 | 2026-04-02 |
| `lyria-3-pro-preview` | Lyria 3 Pro Preview | 131072 | 65536 | text, image | no | no | - | - | 2026-03-25 |
| `gemini-2.5-pro` | Gemini 2.5 Pro | 1048576 | 65536 | text, image, audio, video, pdf | yes | yes | 0.75 | 3.75 | 2025-06-17 |
| `gemini-4-neon` | Gemini 4 Neon | 1048576 | 65536 | text, image, video, audio, pdf | yes | yes | 3 | 15 | 2026-11-18 |

## Requirements

- A key from the provider's console, exported as `GEMINI_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://generativelanguage.googleapis.com/v1beta/openai`; `GOOGLE_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
