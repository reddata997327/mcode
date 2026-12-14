# StepFun

- **id** `stepfun`
- **kind** `openai` — `POST https://api.stepfun.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.stepfun.com/v1`
- **base override** `STEPFUN_BASE_URL`
- **models endpoint** `GET /models`
- **key** `STEPFUN_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 7 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `step-3.7-flash` | Step 3.7 Flash | 256000 | 256000 | text, image, video | yes | yes | 0.20175 | 1.21052 | 2026-05-29 |
| `step-5-preview` | Step 5 Preview | 1000000 | 65536 | text, image, video | yes | yes | 1.04613 | 2.98895 | 2026-09-16 |
| `step-3.5-flash` | Step 3.5 Flash | 256000 | 256000 | text | yes | yes | 0.10461 | 0.31384 | 2026-01-29 |
| `step-1o-turbo-vision` | Step-1o Turbo Vision | 32768 | 32768 | text, image, video | yes | no | 0.37429 | 1.1977 | 2025-01-21 |
| `step-3.5-flash-2603` | Step 3.5 Flash 2603 | 256000 | 256000 | text | yes | yes | 0.10461 | 0.31384 | 2026-04-02 |
| `step-5` | Step 5 | 1000000 | 65536 | text, image, video | yes | yes | 1.05043 | 3.00124 | 2026-12-01 |
| `step-2-16k` | step-2-16k | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `STEPFUN_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.stepfun.com/v1`; `STEPFUN_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
