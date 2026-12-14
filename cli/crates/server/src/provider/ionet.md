# io.net Intelligence

- **id** `ionet`
- **kind** `openai` — `POST https://api.intelligence.io.solutions/api/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://api.intelligence.io.solutions/api/v1`
- **base override** `IONET_BASE_URL`
- **models endpoint** `GET /models`
- **key** `IOINTELLIGENCE_API_KEY`, `IONET_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 11 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `meta-llama/Llama-4-Maverick-17B-128E-Instruct-FP8` | Llama 4 Maverick 17B 128E Instruct | 430000 | 4096 | text, image | yes | no | 0.26875 | 0.82625 | 2025-04-05 |
| `meta-llama/Llama-3.3-70B-Instruct` | Llama 3.3 70B Instruct | 128000 | 128000 | text | yes | no | 0.5466 | 1.0226 | 2024-12-06 |
| `moonshotai/Kimi-K2-Instruct-0905` | Kimi K2 Instruct | 32768 | 4096 | text | yes | no | 0.57 | 2.3 | 2025-09-05 |
| `moonshotai/Kimi-K2-Thinking` | Kimi K2 Thinking | 32768 | 4096 | text | yes | yes | 0.6 | 2.5 | 2025-11-06 |
| `deepseek-ai/DeepSeek-R1-0528` | DeepSeek R1 | 128000 | 4096 | text | yes | yes | 0.523667 | 2.20533 | 2025-05-28 |
| `zai-org/GLM-4.6` | GLM 4.6 | 200000 | 4096 | text | yes | yes | 0.52 | 2.0375 | 2025-09-30 |
| `openai/gpt-oss-20b` | GPT-OSS 20B | 64000 | 4096 | text | yes | yes | 0.055 | 0.194 | 2025-08-05 |
| `openai/gpt-oss-120b` | GPT-OSS 120B | 131072 | 4096 | text | yes | yes | 0.188 | 0.7 | 2025-08-05 |
| `mistralai/Mistral-Nemo-Instruct-2407` | Mistral Nemo Instruct 2407 | 128000 | 4096 | text | yes | no | 0.0514 | 0.082 | 2024-07-18 |
| `Intel/Qwen3-Coder-480B-A35B-Instruct-int4-mixed-ar` | Qwen 3 Coder 480B | 106000 | 4096 | text | yes | no | 0.46125 | 2.29375 | 2025-07-22 |
| `Qwen/Qwen3-Next-80B-A3B-Instruct` | Qwen 3 Next 80B Instruct | 262144 | 4096 | text | yes | no | 0.11875 | 1.2625 | 2025-09 |

## Requirements

- A key from the provider's console, exported as `IOINTELLIGENCE_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://api.intelligence.io.solutions/api/v1`; `IONET_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
