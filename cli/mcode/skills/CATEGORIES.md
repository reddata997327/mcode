# Skill categories

Every skill is one folder: `skills/<category>/<skill>/skill.rs` (operations in Rust, instructions in
`GUIDE`). A skill is named by the `name:` field inside the file, not by the folder, so the category
is a location, never part of the name. Nested phases stay inside their umbrella:
`skills/security/pentest/recon/skill.rs` is the `pentest-recon` skill.

| category | skills | what is in it |
|---|---:|---|
| `security` | 33 | Offensive and defensive security: pentest, exploit, recon, malware, forensics, compliance. |
| `blockchain` | 1 | Smart contracts, chains, wallets and on-chain tooling. |
| `cloud-microsoft` | 202 | Azure, Microsoft 365, Entra, Dataverse, Power Platform, Teams, Fabric. |
| `cloud` | 53 | AWS, GCP, Cloudflare, Vercel, Supabase, Terraform and the other hyperscalers. |
| `devops` | 53 | Containers, CI/CD, Kubernetes, observability, logging and deployment. |
| `data` | 75 | SQL and NoSQL stores, vector databases, ETL, pipelines, analytics. |
| `ai` | 279 | LLMs, prompts, agents, RAG, MCP, inference and model tooling. |
| `telecom` | 11 | Telnyx, Twilio, SMS, SIP, WebRTC, WhatsApp and messaging. |
| `media` | 70 | Audio, video, images, TTS/STT, rendering and generation. |
| `docs` | 49 | DOCX, XLSX, PPTX, PDF, Markdown and office documents. |
| `marketing` | 86 | Campaigns, SEO, copywriting, ads, social and growth. |
| `sales` | 111 | CRM, leads, deals, outreach, calls and customer management. |
| `finance` | 76 | Payments, invoices, billing, tax, wallets, trading and casino. |
| `productivity` | 203 | Email, calendar, notes, tasks, meetings and knowledge bases. |
| `infra` | 29 | Linux, SSH, networking, DNS, TLS, monitoring, backups and servers. |
| `web` | 127 | React/Vue/Next, browsers, scraping, WordPress, Shopify and frontends. |
| `mobile` | 13 | Android, iOS, Swift, Kotlin, Flutter and React Native. |
| `gamedev` | 11 | Unity, Unreal, Godot, Cocos and game tooling. |
| `design` | 47 | Figma, UX/UI, wireframes, typography and visual design. |
| `science` | 18 | Research, papers, math, biology, chemistry, medicine and geo. |
| `dev` | 503 | Languages, SDKs, APIs, tests, builds, Git and code quality. |
| `misc` | 98 | Skills that did not match a category; pin them in scripts/categorize-skills.py. |

Total: 2148 skills. `skills/.categories.json` maps every skill name to its category.

Re-run `scripts/categorize-skills.py --apply` after importing new skills.
