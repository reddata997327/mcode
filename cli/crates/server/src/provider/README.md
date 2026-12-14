# The provider folder

One module per provider: `<id>.rs` is the catalog the server compiles (`SPEC` + `MODELS`), and
`<id>.md` is that provider's full details — endpoint, authentication, requirements and every model.
`../provider.rs` is the wiring: it assembles `SPECS`, resolves keys, fetches the live `/models` list,
enriches it from these catalogs and keeps the cache.

97 providers, 4092 catalogued chat models.

| provider | id | models | details |
| --- | --- | --- | --- |
| OpenAI | `openai` | 40 | [`openai.md`](openai.md) |
| Anthropic | `anthropic` | 19 | [`anthropic.md`](anthropic.md) |
| Google Gemini | `google` | 26 | [`google.md`](google.md) |
| NVIDIA NIM | `nvidia` | 29 | [`nvidia.md`](nvidia.md) |
| Cloudflare Workers AI | `cloudflare` | 18 | [`cloudflare.md`](cloudflare.md) |
| OpenRouter | `openrouter` | 350 | [`openrouter.md`](openrouter.md) |
| Groq | `groq` | 6 | [`groq.md`](groq.md) |
| Together AI | `together` | 28 | [`together.md`](together.md) |
| Fireworks AI | `fireworks` | 45 | [`fireworks.md`](fireworks.md) |
| DeepSeek | `deepseek` | 6 | [`deepseek.md`](deepseek.md) |
| Mistral AI | `mistral` | 22 | [`mistral.md`](mistral.md) |
| xAI | `xai` | 9 | [`xai.md`](xai.md) |
| Perplexity | `perplexity` | 5 | [`perplexity.md`](perplexity.md) |
| Cohere | `cohere` | 20 | [`cohere.md`](cohere.md) |
| Cerebras | `cerebras` | 4 | [`cerebras.md`](cerebras.md) |
| SambaNova | `sambanova` | 5 | [`sambanova.md`](sambanova.md) |
| Hyperbolic | `hyperbolic` | 1 | [`hyperbolic.md`](hyperbolic.md) |
| DeepInfra | `deepinfra` | 80 | [`deepinfra.md`](deepinfra.md) |
| Novita AI | `novita` | 72 | [`novita.md`](novita.md) |
| Moonshot AI (Kimi) | `moonshot` | 7 | [`moonshot.md`](moonshot.md) |
| Z.AI (GLM) | `zai` | 21 | [`zai.md`](zai.md) |
| MiniMax | `minimax` | 9 | [`minimax.md`](minimax.md) |
| Alibaba Qwen (DashScope) | `alibaba` | 48 | [`alibaba.md`](alibaba.md) |
| Baseten | `baseten` | 20 | [`baseten.md`](baseten.md) |
| GitHub Models | `github-models` | 2 | [`github-models.md`](github-models.md) |
| Hugging Face | `huggingface` | 103 | [`huggingface.md`](huggingface.md) |
| Nebius AI Studio | `nebius` | 25 | [`nebius.md`](nebius.md) |
| Scaleway | `scaleway` | 14 | [`scaleway.md`](scaleway.md) |
| OVHcloud AI Endpoints | `ovhcloud` | 18 | [`ovhcloud.md`](ovhcloud.md) |
| Lambda | `lambda` | 1 | [`lambda.md`](lambda.md) |
| Chutes | `chutes` | 29 | [`chutes.md`](chutes.md) |
| Venice AI | `venice` | 128 | [`venice.md`](venice.md) |
| Upstage | `upstage` | 3 | [`upstage.md`](upstage.md) |
| AI21 Labs | `ai21` | 2 | [`ai21.md`](ai21.md) |
| SiliconFlow | `siliconflow` | 57 | [`siliconflow.md`](siliconflow.md) |
| Vercel AI Gateway | `vercel` | 293 | [`vercel.md`](vercel.md) |
| Featherless AI | `featherless` | 1 | [`featherless.md`](featherless.md) |
| TokenRouter | `tokenrouter` | 1 | [`tokenrouter.md`](tokenrouter.md) |
| Meta Muse (Model API) | `muse` | 7 | [`muse.md`](muse.md) |
| Pydantic Logfire AI Gateway | `logfire` | 1 | [`logfire.md`](logfire.md) |
| Requesty | `requesty` | 210 | [`requesty.md`](requesty.md) |
| Helicone AI Gateway | `helicone` | 86 | [`helicone.md`](helicone.md) |
| Glama | `glama` | 0 | [`glama.md`](glama.md) |
| Inception Labs | `inception` | 6 | [`inception.md`](inception.md) |
| AI/ML API | `aimlapi` | 153 | [`aimlapi.md`](aimlapi.md) |
| kluster.ai | `kluster` | 1 | [`kluster.md`](kluster.md) |
| Inference.net | `inference-net` | 0 | [`inference-net.md`](inference-net.md) |
| Parasail | `parasail` | 0 | [`parasail.md`](parasail.md) |
| FriendliAI | `friendli` | 6 | [`friendli.md`](friendli.md) |
| Nscale | `nscale` | 0 | [`nscale.md`](nscale.md) |
| GMI Cloud | `gmi` | 17 | [`gmi.md`](gmi.md) |
| FastRouter | `fastrouter` | 44 | [`fastrouter.md`](fastrouter.md) |
| LLM Gateway | `llmgateway` | 217 | [`llmgateway.md`](llmgateway.md) |
| ZenMux | `zenmux` | 96 | [`zenmux.md`](zenmux.md) |
| AIHubMix | `aihubmix` | 139 | [`aihubmix.md`](aihubmix.md) |
| 302.AI | `302ai` | 124 | [`302ai.md`](302ai.md) |
| ModelScope | `modelscope` | 7 | [`modelscope.md`](modelscope.md) |
| StepFun | `stepfun` | 7 | [`stepfun.md`](stepfun.md) |
| Zhipu BigModel (CN) | `zhipu` | 2 | [`zhipu.md`](zhipu.md) |
| Volcengine Ark | `volcengine` | 20 | [`volcengine.md`](volcengine.md) |
| Tencent Hunyuan | `hunyuan` | 1 | [`hunyuan.md`](hunyuan.md) |
| Baidu Qianfan | `qianfan` | 1 | [`qianfan.md`](qianfan.md) |
| iFlytek Spark | `iflytek` | 2 | [`iflytek.md`](iflytek.md) |
| 01.AI (Yi) | `yi` | 1 | [`yi.md`](yi.md) |
| MiniMax (CN) | `minimax-cn` | 9 | [`minimax-cn.md`](minimax-cn.md) |
| Moonshot AI (CN) | `moonshot-cn` | 7 | [`moonshot-cn.md`](moonshot-cn.md) |
| Alibaba Qwen (CN) | `dashscope-cn` | 65 | [`dashscope-cn.md`](dashscope-cn.md) |
| SiliconFlow (CN) | `siliconflow-cn` | 37 | [`siliconflow-cn.md`](siliconflow-cn.md) |
| Z.AI Coding Plan | `zai-coding` | 2 | [`zai-coding.md`](zai-coding.md) |
| NanoGPT | `nano-gpt` | 614 | [`nano-gpt.md`](nano-gpt.md) |
| Electron Hub | `electronhub` | 0 | [`electronhub.md`](electronhub.md) |
| Reka | `reka` | 1 | [`reka.md`](reka.md) |
| Ollama Cloud | `ollama-cloud` | 30 | [`ollama-cloud.md`](ollama-cloud.md) |
| OpenCode Zen | `opencode-zen` | 149 | [`opencode-zen.md`](opencode-zen.md) |
| Mistral Codestral | `codestral` | 1 | [`codestral.md`](codestral.md) |
| Vultr Inference | `vultr` | 9 | [`vultr.md`](vultr.md) |
| Akash Chat | `akash` | 0 | [`akash.md`](akash.md) |
| W&B Inference | `wandb` | 24 | [`wandb.md`](wandb.md) |
| Telnyx | `telnyx` | 0 | [`telnyx.md`](telnyx.md) |
| Cortecs | `cortecs` | 111 | [`cortecs.md`](cortecs.md) |
| STACKIT AI Model Serving | `stackit` | 6 | [`stackit.md`](stackit.md) |
| IONOS AI Model Hub | `ionos` | 0 | [`ionos.md`](ionos.md) |
| DigitalOcean Gradient | `digitalocean` | 75 | [`digitalocean.md`](digitalocean.md) |
| Poe | `poe` | 107 | [`poe.md`](poe.md) |
| CometAPI | `cometapi` | 0 | [`cometapi.md`](cometapi.md) |
| Nous Research | `nous` | 1 | [`nous.md`](nous.md) |
| Avian | `avian` | 0 | [`avian.md`](avian.md) |
| Logfare | `logfare` | 5 | [`logfare.md`](logfare.md) |
| Meta Llama API | `llama` | 8 | [`llama.md`](llama.md) |
| Berget AI | `berget` | 4 | [`berget.md`](berget.md) |
| Targon | `targon` | 0 | [`targon.md`](targon.md) |
| Qiniu AI | `qiniu` | 44 | [`qiniu.md`](qiniu.md) |
| Xiaomi MiMo | `xiaomi` | 3 | [`xiaomi.md`](xiaomi.md) |
| Meituan LongCat | `longcat` | 3 | [`longcat.md`](longcat.md) |
| Clarifai | `clarifai` | 0 | [`clarifai.md`](clarifai.md) |
| Abacus.AI RouteLLM | `abacus` | 48 | [`abacus.md`](abacus.md) |
| io.net Intelligence | `ionet` | 11 | [`ionet.md`](ionet.md) |
