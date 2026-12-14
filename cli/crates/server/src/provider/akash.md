# Akash Chat

- **id** `akash`
- **kind** `openai` — `POST https://chatapi.akash.network/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://chatapi.akash.network/api/v1`
- **base override** `AKASH_BASE_URL`
- **models endpoint** `GET /models`
- **key** `AKASH_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** none shipped — this provider has no public model list to import; the live `/models`
  list fills the picker when it is connected
- **source** no entry in models.dev on 2026-12-07; the provider's live `/models` list is the source

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |

## Requirements

- A key from the provider's console, exported as `AKASH_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://chatapi.akash.network/api/v1`; `AKASH_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
