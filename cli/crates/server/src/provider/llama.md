# Meta Llama API

- **id** `llama`
- **kind** `openai` — `POST https://api.llama.com/compat/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.llama.com/compat/v1`
- **base override** `LLAMA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `LLAMA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 8 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `muse-spark-1.2-contributor` | Muse Spark 1.2 Contributor | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 0.1 | 0.2 | 2026-08-05 |
| `muse-ember-1.0` | Muse Ember | 1048576 | 524288 | text, image, video, pdf, audio | yes | yes | 0.1 | 0.5 | 2026-11-09 |
| `muse-wonder-1.0` | Muse Wonder | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 4 | 20 | 2026-10-12 |
| `muse-spark-1.3` | Muse Spark 1.3 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-09-02 |
| `muse-spark-1.2` | Muse Spark 1.2 | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 1.25 | 4.25 | 2026-08-05 |
| `muse-spark-1.3-contributor` | Muse Spark 1.3 Contributor | 1048576 | 131072 | text, image, video, pdf, audio | yes | yes | 0.1 | 0.2 | 2026-09-02 |
| `muse-spark-1.1` | Muse Spark 1.1 | 1048576 | 131072 | text, image, pdf, video, audio | yes | yes | 1.25 | 4.25 | 2026-04-08 |
| `Llama-4-Maverick-17B-128E-Instruct-FP8` | Llama-4-Maverick-17B-128E-Instruct-FP8 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `LLAMA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.llama.com/compat/v1`; `LLAMA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
