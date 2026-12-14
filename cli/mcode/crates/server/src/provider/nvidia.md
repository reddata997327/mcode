# NVIDIA NIM

- **id** `nvidia`
- **kind** `openai` — `POST https://integrate.api.nvidia.com/v1/chat/completions`, `Authorization: Bearer <key>`
- **base** `https://integrate.api.nvidia.com/v1`
- **base override** `NVIDIA_BASE_URL`
- **models endpoint** `GET /models`
- **key** `NVIDIA_API_KEY` (environment), or `<state dir>/auth.json`
- **catalog** 29 chat-capable models; a connected provider's live `/models` list is authoritative
- **source** models.dev (https://models.dev/api.json) and the provider's live `/models`, checked 2026-12-07

## Models

| id | name | context | max out | input | tools | reasoning | $/M in | $/M out | released |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `moonshotai/kimi-k3.1-pro` | Kimi K3.1 Pro | 1048576 | 65536 | text, image, video | yes | yes | 0 | 0 | 2026-10-23 |
| `z-ai/glm-5.3-flash` | GLM-5.3-Flash | 1000000 | 131072 | text, image | yes | yes | 0 | 0 | 2026-08-26 |
| `google/google-paligemma` | paligemma | 128000 | 8192 | text, image | no | no | 0 | 0 | 2024-05-14 |
| `minimaxai/minimax-m3.1-flash` | MiniMax-M3.1-Flash | 262144 | 262144 | text, image, video | yes | yes | 0 | 0 | 2026-10-19 |
| `stepfun-ai/step-5-preview` | Step 5 Preview | 1048576 | 1048576 | text, image | yes | yes | 0 | 0 | 2026-09-16 |
| `nvidia/active-speaker-detection` | Active Speaker Detection | 131072 | 4096 | video | no | no | 0 | 0 | 2026-04-16 |
| `nvidia/nemotron-3.5-super-vl-120b-a12b` | Nemotron 3.5 Super VL 120B A12B | 1048576 | 8192 | text, image, video | yes | yes | 0 | 0 | 2026-10-15 |
| `nvidia/bevformer` | bevformer | 128000 | 8192 | video | no | no | 0 | 0 | 2025-03-18 |
| `nvidia/nemotron-3.5-content-safety` | Nemotron 3.5 Content Safety | 128000 | 8192 | text, image | no | yes | 0 | 0 | 2026-06-02 |
| `nvidia/riva-translate-4b-instruct-v2` | Riva Translate 4B Instruct v2 | 8192 | 4096 | text | no | no | 0 | 0 | 2026-07-27 |
| `nvidia/nemotron-3.5-bolt-e4b` | Nemotron 3.5 Bolt E4B | 65536 | 65536 | text | yes | yes | 0 | 0 | 2026-10-23 |
| `nvidia/sparsedrive` | sparsedrive | 128000 | 8192 | video | no | no | 0 | 0 | 2025-03-18 |
| `nvidia/ising-calibration-1.5-31b` | Ising Calibration 1.5 31B | 262144 | 32768 | text, image | no | no | 0 | 0 | 2026-07-20 |
| `nvidia/streampetr` | streampetr | 128000 | 8192 | video | no | no | 0 | 0 | 2025-11-13 |
| `nvidia/nemotron-3-ultra-550b-a55b` | Nemotron 3 Ultra 550B A55B | 1000000 | 65536 | text | yes | yes | 0 | 0 | 2026-06-04 |
| `nvidia/nemotron-3.5-lightning-30b-a3b` | Nemotron 3.5 Lightning 30B A3B | 262144 | 262144 | text | yes | yes | 0 | 0 | 2026-08-11 |
| `nvidia/nemotron-3-nano-omni-30b-a3b-reasoning` | Nemotron 3 Nano Omni | 256000 | 65536 | text, image, video, audio | yes | yes | 0 | 0 | 2026-04-28 |
| `mistralai/mistral-large-4-1t-a52b` | Mistral Large 4 | 262144 | 262144 | text, image | yes | yes | 0 | 0 | 2026-10-05 |
| `poolside/laguna-xs-2.1` | Laguna XS 2.1 | 262144 | 16384 | text | yes | yes | 0 | 0 | 2026-07-02 |
| `thinkingmachines/inkling-2-small` | Inkling 2 Small | 1048576 | 131072 | text, image | yes | yes | 0 | 0 | 2026-11-05 |
| `meta/llama-3.3-70b-instruct` | meta/llama-3.3-70b-instruct | 131072 | 8192 | text | yes | no | - | - | - |
| `nvidia/llama-3.1-nemotron-70b-instruct` | nvidia/llama-3.1-nemotron-70b-instruct | 131072 | 8192 | text | yes | no | - | - | - |
| `deepseek-ai/deepseek-r1` | deepseek-ai/deepseek-r1 | 131072 | 8192 | text | yes | no | - | - | - |
| `bigcode/starcoder2-15b` | bigcode/starcoder2-15b | 131072 | 8192 | text | yes | no | - | - | - |
| `fastino/gliner2-pii` | fastino/gliner2-pii | 131072 | 8192 | text | yes | no | - | - | - |
| `google/gemma-3-12b-it` | google/gemma-3-12b-it | 131072 | 8192 | text | yes | no | - | - | - |
| `google/gemma-3-4b-it` | google/gemma-3-4b-it | 131072 | 8192 | text | yes | no | - | - | - |
| `nvidia/cosmos-reason2-8b` | nvidia/cosmos-reason2-8b | 131072 | 8192 | text | yes | no | - | - | - |
| `perplexity-ai/pplx-decider-v1.3` | perplexity-ai/pplx-decider-v1.3 | 131072 | 8192 | text | yes | no | - | - | - |

## Requirements

- A key from the provider's console, exported as `NVIDIA_API_KEY` or stored with `connect/key`
  (written to `<state dir>/auth.json`, mode 0600).
- Requests go to `https://integrate.api.nvidia.com/v1`; `NVIDIA_BASE_URL` moves the endpoint.
- Models are listed live from the provider; the table above is the shipped catalog and the fallback.
- Only chat-capable models are listed — embedding, speech, image and detection models are excluded so
  nothing in the picker fails at the first request.
