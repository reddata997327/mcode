# Glama

- **id** `glama`
- **kind** `openai` — `POST https://glama.ai/api/gateway/openai/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://glama.ai/api/gateway/openai/v1`
- **base override** `GLAMA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `GLAMA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** none shipped — this provider has no public model list to import; the live `/models`
  list fills the picker when it is connected
- **source** no entry in models.dev on 2026-12-07; the provider's live `/models` list is the source

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |

## Requirements

- A key from the provider's console, exported as `GLAMA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://glama.ai/api/gateway/openai/v1`; `GLAMA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
