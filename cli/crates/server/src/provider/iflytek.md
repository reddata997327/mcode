# iFlytek Spark

- **id** `iflytek`
- **kind** `openai` — `POST https://spark-api-open.xf-yun.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://spark-api-open.xf-yun.com/v1`
- **base override** `IFLYTEK_BASE_URL`
- **models endpoint** none — catalog only
- **key** `SPARK_API_PASSWORD` (environment), or `<state dir>/auth.json`
- **catalog** 2 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `generalv3.5` | generalv3.5 | 131072 | 8192 | text | yes | no | - | - | - |
| `4.0Ultra` | 4.0Ultra | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `SPARK_API_PASSWORD` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://spark-api-open.xf-yun.com/v1`; `IFLYTEK_BASE_URL` moves the endpoint.
- There is no model-list endpoint: the table above is the catalog; the model id is sent as chosen.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
