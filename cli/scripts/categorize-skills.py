#!/usr/bin/env python3
"""Group the skill tree into category folders: `skills/<category>/<skill>/skill.rs`.

The registry names live inside each `skill.rs` (`name: "telnyx"`) and the `dir:` field points at the
folder, so moving a folder does not rename a skill: this script moves the folder and rewrites the
one `dir:` string that has to follow it. `crates/skill/build.rs` walks three levels, so a nested
phase (`security/pentest/recon`) keeps compiling.

    scripts/categorize-skills.py            # dry run: table + examples + leftovers
    scripts/categorize-skills.py --apply    # move folders, rewrite dirs, write CATEGORIES.md
    scripts/categorize-skills.py --apply --only-new   # only top-level skills (post-import)

Categorisation is deterministic, first rule wins:

    1. the skill's own name (tokens, so `azure-sql` is azure before it is sql)
    2. the original collection category in the `// Source:` path (`mcpservers.org/<segment>/`)
    3. words in the summary
    4. the source collection (`Microsoft skills`, `anthropic skills`, …)
    5. `misc`

Hand-written skills are pinned to a category in `PINNED`; nested phases travel with their parent.
"""

import argparse
import json
import os
import re
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SKILLS = os.path.join(ROOT, "mcode", "skills")
MANIFEST = os.path.join(SKILLS, ".categories.json")

# Hand-written skills (they carry scripts/references worth keeping together) and a few names whose
# home is a judgement call rather than a keyword.
PINNED = {
    "pentest": "security",
    "hack-range": "security",
    "ghidrust": "security",
    "rea": "security",
    "docs": "docs",
    "web": "web",
    "spa-lab": "web",
    "dev": "dev",
    "remix-rust": "dev",
    "clonecraft": "dev",
    "craft-anything": "dev",
    "ffrust": "media",
    "mcode-db": "data",
    "xampp": "infra",
    "cocos-lab": "gamedev",
    # merged families that read like one domain but are not named after it
    "call": "sales",
    "cr m": "sales",
    "ocr": "docs",
    "wiki": "productivity",
    "librarian": "productivity",
    "knowledge": "productivity",
    "zotero": "productivity",
    "dbs": "data",
    "specter": "security",
    "haruspex": "security",
    "puzzletide": "security",
    "waza": "cloud-microsoft",
    "tako": "misc",
    "krimto": "finance",
    "granoflow": "misc",
    "gjalla": "misc",
    "eterna": "misc",
    "booboo": "misc",
    "caveman": "ai",
    "gaz": "misc",
    "fluid": "dev",
    "onesource": "sales",
    "listinggood": "marketing",
    "mybacklinks": "marketing",
    "orbiads": "marketing",
    "pushary": "marketing",
    "adspirer": "marketing",
    "payram": "finance",
    "longbridge": "finance",
    "okx": "finance",
    "cryptorefills": "finance",
    "thumbgate": "media",
    "winapp": "cloud-microsoft",
    "msresearch": "cloud-microsoft",
    "workiq": "cloud-microsoft",
    "ashlr": "cloud-microsoft",
    "awf": "dev",
    "aspire": "dev",
    "kirby": "web",
    "cms": "web",
    "shop": "web",
    "listing": "marketing",
    "arize": "ai",
    "lightrun": "devops",
    "hyperframes": "media",
    "remotion": "media",
    "canvas": "design",
    "gsap": "web",
    "ui": "design",
    # named families whose umbrella name carries no domain word
    "doc": "docs",
    "docs-merged": "docs",
    "documentation": "docs",
    "security": "security",
    "compliance": "security",
    "cello": "media",
    "synology-nas": "infra",
    "airbnb": "web",
    "zillow": "web",
    "stays": "web",
    "indeed": "productivity",
    "submcp": "ai",
    "agentmemory": "ai",
    "agentcairn-setup": "ai",
    "memento": "ai",
    "memento-dev": "ai",
    "memo": "ai",
    "mnemos-okf": "ai",
    "engram": "ai",
    "pensieve": "ai",
    "kpi": "finance",
    "implied-metric": "finance",
    "macro-dashboard": "finance",
    "seasonality": "finance",
    "sector-rotation": "finance",
    "swing-setup": "finance",
    "options-flow": "finance",
    "smart-money": "finance",
    "insider-tracker": "finance",
    "get-financials": "finance",
    "get-director-details": "finance",
    "get-shareholder-details": "finance",
    "tradememory-bridge": "finance",
    "label-purchase": "finance",
    "rate-shopping": "finance",
    "savings": "finance",
    "find-product-directories": "marketing",
}

# category -> (words matched against the skill name, words matched against the summary)
# Name tokens are exact; phrases (with a dash) are substrings of the slug.
RULES = [
    ("security", """
        pentest hack hacking hackrange exploit exploits exploitation vulnerability vulnerabilities vuln
        security
        xss sqli sql-injection injection rce lfi rfi ssrf csrf xxe burp nmap metasploit msf hydra
        hashcat john hash ghidra ghidrust reverse reverse-engineering rea malware forensic forensics
        osint recon reconnaissance scan scanner firewall payload shellcode privesc kerberoast
        bloodhound impacket responder evilginx phishing ctf crack cracking fuzz fuzzing sast dast sbom
        cve threat siem yara sigma volatility stealth rootkit keylogger backdoor trojan worm antidebug
        obfuscation packer disasm disassembly decompile binary wireshark packet snort suricata zeek
        nessus openvas trivy grype semgrep codeql dependency-check gdpr
        compliance governance
        soc2 specter haruspex puzzletide encryption cryptography cipher signing sqlinjection
     """, """
        penetration exploit vulnerability vulnerability-scan malware reverse-engineering forensic
        offensive red-team blue-team threat-model hardening privilege-escalation ctf xss sqli
        security-audit
        command-injection fuzzing exploit-development security-audit
     """),
    ("blockchain", """
        solidity ethereum solana web3 smart-contract smartcontract defi nft bitcoin onchain evm
        blockchain
     """, """
        smart-contract blockchain solidity ethereum web3 onchain defi
     """),
    ("cloud-microsoft", """
        azure azuresql a365 m365 entra dataverse powerplatform powerbi powerpages powerapps
        powerautomate sharepoint teams dynamics microsoft msresearch copilot workiq winapp ashlr
        fabric servicenow azuredevops
     """, """
        azure microsoft-365 entra-id dataverse power-pages power-platform sharepoint dynamics-365
        teams microsoft-graph
     """),
    ("cloud", """
        aws gcp googlecloud s3 lambda ec2 eks ecs cloudflare vercel netlify supabase firebase heroku
        digitalocean linode cloud terraform pulumi cloudformation
     """, """
        aws gcp google-cloud s3 cloudflare vercel netlify supabase firebase terraform
     """),
    ("devops", """
        devops docker container containers kubernetes k8s helm argocd jenkins circleci githubactions
        incident incidents monitor monitors slackops
        gitlab-ci ci cd observability telemetry trace tracing apm grafana prometheus datadog sentry
        logging loki elastic kibana opensearch nginx apache caddy traefik envoy istio linkerd
        ansible chef puppet vagrant packer buildkit kaniko podman
     """, """
        ci-cd continuous-integration continuous-deployment observability instrumentation telemetry
        kubernetes docker-container deployment-pipeline
        incident incidents monitoring alerts uptime sla
     """),
    ("data", """
        sql postgres postgresql mysql mariadb sqlite mongo mongodb redis qdrant vector vectors
        vectorize
        pinecone weaviate chroma milvus clickhouse snowflake bigquery redshift dbt etl kafka
        rabbitmq nats spark pandas polars duckdb database databases datastore schema migration
        migrations csv parquet iceberg lakehouse olap oltp orm prisma alembic dbs indexing
     """, """
        database sql query postgres mysql sqlite mongodb qdrant vector-database embeddings schema
        migration data-pipeline etl
     """),
    ("ai", """
        llm llms openai anthropic claude gpt gemini prompt prompts agent agents agentic rag mcp
        langchain llama llamaindex huggingface transformers diffusion comfyui ollama vllm inference
        embedding embeddings finetune fine-tune eval evals benchmark benchmarks ml ai minimax codex
        chatgpt deepseek mistral nvidia cuda vision ocr council memory context
     """, """
        llm language-model prompt-engineering retrieval-augmented rag agentic multi-agent embeddings
        fine-tuning model-inference
     """),
    ("telecom", """
        telnyx twilio vonage plivo sinch messagebird sms mms sip webrtc pstn 10dlc otp telephony
        phone voice voiceover whatsapp telegram messaging
     """, """
        sms telephony voice-call whatsapp twilio telnyx voip
     """),
    ("media", """
        audio video image images imagegen photo photos ffmpeg ffrust tts speech voiceover music midi
        podcast transcription transcribe transcript subtitle subtitles higgsfield sora runway
        elevenlabs whisper render rendering animation 3d blender remotion hyperframes thumbgate
        youtube video-generation image-generation thumbnail
     """, """
        audio video image-generation text-to-speech speech-to-text transcription rendering
        animation video-editing
     """),
    ("docs", """
        docx xlsx pptx pdf markdown office word excel powerpoint spreadsheet document documents doc documentation
        pandoc epub latex typst slides ocr
     """, """
        docx xlsx pptx pdf document spreadsheet word-document excel powerpoint office-document
     """),
    ("marketing", """
        marketing campaign campaigns ads ad advert advertising seo content copywriting copy
        copywriter brand branding social newsletter growth audience analytics keyword backlinks
        backlink blog blogs cta viral linkedin youtube gtm orbiads adspirer pushary thumbgate
        listinggood mybacklinks onesource creative
     """, """
        marketing campaign seo copywriting content-strategy social-media brand newsletter growth
        advertising landing-page conversion
     """),
    ("sales", """
        sales salesforce crm hubspot pipedrive lead leads deal deals pipeline proposals proposal
        lookup registry handelsregister kbo bce siren siret abr asic cima drcor ares ytj prospect prospects
        company companies consultant consultants agency agencies firm firms
        quote quotes revenue customer customers churn account accounts contact contacts call calls
        follow followup outreach prospect prospects demo membership subscriptions subscription
        checkout billing
     """, """
        sales crm salesforce pipeline lead customer churn renewal proposal quote account-management
        call-review meeting-prep
        company companies firm firms agency agencies prospect prospecting enrichment
     """),
    ("finance", """
        stripe payment payments invoice invoices billing accounting quickbooks xero tax taxes bank
        dividend earnings fed filing filings ipo equities brokerage
        banking paypal wise usdt wallet wallets pkr casino betting trading stocks stock expense
        expenses payroll finance payram longbridge okx cryptorefills crypto invoices receipt
        receipts budget pricing price refund checkout
     """, """
        payment invoice billing accounting tax finance wallet stripe expense payroll
        stock stocks trading trader portfolio earnings dividend dividends options insider fund hedge
        filing filings ipo investment investor equities brokerage liquidity volatility
     """),
    ("productivity", """
        notion slack gmail email emails calendar todo task tasks obsidian trello asana jira linear
        clickup monday drive dropbox airtable reminder reminders inbox meeting meetings zoom
        transcription notes note wiki zotero librarian knowledge lark chat daily weekly
     """, """
        calendar email inbox meeting notes task-management knowledge-base wiki reminder
     """),
    ("infra", """
        ssh linux systemd network networking dns tls ssl certificate certificates monitor monitoring
        cron backup backups vmware proxmox virtualbox wireguard vpn proxy proxies loadbalancer
        haproxy bgp routing route iptables nftables dhcp ip subnet tmux shell bash zsh terminal rpi
        raspberry smb nfs raid disk filesystem kernel driver drivers gpu nvidia xampp hypervisor
        server servers
     """, """
        ssh linux system-administration networking dns tls certificate firewall-server
        infrastructure server-management
     """),
    ("web", """
        react react18 react19 vue vuejs svelte angular next nextjs nuxt html css tailwind frontend
        accessibility a11y
        wordpress shopify woocommerce ecommerce shop browser chrome playwright puppeteer selenium
        scraping crawl crawler website landing dom a11y accessibility gsap web spa remix firecrawl
        kirby cms wigolo webflow
     """, """
        react vue angular nextjs html css frontend wordpress shopify ecommerce browser-automation
        web-scraping website
     """),
    ("mobile", """
        android ios swift swiftui kotlin flutter reactnative expo xcode mobile apk ipa
     """, """
        android ios swift kotlin flutter mobile-app
     """),
    ("gamedev", """
        unity unreal godot cocos game games gameplay roblox minecraft shader gamefi
     """, """
        game-development unity unreal-engine godot game-server
     """),
    ("design", """
        figma design designs ux ui wireframe wireframes prototype prototyping color typography icon
        icons illustration canva sketch photoshop canvas
     """, """
        figma design-system ux ui wireframe typography
     """),
    ("science", """
        arxiv paper papers math mathematics statistics stats bio biology chemistry physics
        genome genomics medical healthcare ncbi swmm climate geo astronomy science
        gene genes expression transcriptome protein
     """, """
        research-paper scientific math biology chemistry physics medical healthcare
        arxiv-paper weather forecast climate meteorological
        gene genes expression transcriptome protein biology
     """),
    ("dev", """
        rust cargo python typescript javascript java golang go csharp dotnet cpp c api apis sdk sdk
        octocode opengrok repomix
        test tests testing pytest refactor refactoring lint format formatting debug debugging build
        builds package packages library libraries cli git gitlab github githits code programming
        typespec lsp vscode plugin plugins extension extensions architecture commit commits release
        releases shipping version semver error errors bug bugs quality reviewing review reviews e2e
        unit runtime codegen framework frameworks backend winapp fluid aspire awf convex
     """, """
        sdk api library refactor debugging build-system package-manager code-review
        programming-language source-code cli-tool
     """),
]

GENERIC = {
    "access", "account", "action", "agent", "api", "app", "application", "asset", "assets", "auto",
    "batch", "best", "build", "business", "case", "change", "check", "client", "cloud", "code",
    "community", "company", "config", "content", "context", "core", "create", "creating", "custom",
    "daily", "data", "design", "dev", "doc", "docs", "email", "event", "events", "example", "file",
    "files", "flow", "format", "form", "found", "from", "front", "general", "get", "global", "guide",
    "help", "home", "how", "image", "info", "integrate", "item", "just", "key", "list", "local",
    "log", "login", "loop", "main", "make", "manage", "manager", "map", "market", "media", "memory",
    "menu", "meta", "method", "model", "module", "multi", "name", "new", "note", "open", "option",
    "page", "path", "plan", "plugin", "process", "product", "profile", "project", "prompt", "push",
    "quick", "read", "release", "report", "request", "resource", "result", "risk", "route", "row",
    "rule", "run", "schema", "search", "secure", "send", "server", "service", "session", "set",
    "setup", "shop", "simple", "skill", "smart", "social", "source", "start", "state", "status",
    "step", "store", "stream", "suggest", "support", "sync", "system", "table", "task", "team",
    "template", "test", "text", "tool", "track", "type", "ui", "url", "user", "util", "value",
    "view", "web", "weekly", "work", "workflow", "write", "yaml",
}

# mcpservers.org/<segment>/… → the category it means.
MCP_SEGMENTS = {
    "development": "dev", "developer-tools": "dev", "devops": "devops",
    "communication": "productivity", "productivity": "productivity", "finance": "finance",
    "marketing": "marketing", "data": "data", "database": "data", "analytics": "data",
    "search": "web", "security": "security", "media": "media", "design": "design",
    "ai": "ai", "artificial-intelligence": "ai", "infrastructure": "infra",
    "ecommerce": "web", "social": "marketing", "cloud": "cloud", "automation": "productivity",
    "documents": "docs", "email": "productivity", "healthcare": "science", "gaming": "gamedev",
    "blockchain": "blockchain", "sales": "sales", "monitoring": "devops", "testing": "dev",
    "browser": "web", "scraping": "web", "image": "media", "video": "media", "audio": "media",
    "music": "media", "pdf": "docs", "office": "docs", "knowledge": "productivity",
}

# `… /<collection>/<skill>` → category, used only when nothing above matched.
COLLECTIONS = {
    "Microsoft skills": "cloud-microsoft", "anthropic skills": "ai", "Openai skills": "ai",
    "Github skills": "dev", "Vercel skills": "web", "Cloudflare skills": "cloud",
    "Creative skills": "media", "Communication skills": "productivity", "Devops skills": "devops",
    "Web Scraping skills": "web", "Browser Automation skills": "web", "Security skills": "security",
    "Stripe Skills": "finance", "Figma skills": "design", "Agent Skills (main)": "dev",
    "skills-main": "dev", "superpowers-main": "dev", "UI to Vue": "web", "Featured skills": "misc",
}

CATEGORY_ORDER = [name for name, _, _ in RULES]


def words(spec):
    return {word.strip() for word in spec.split() if word.strip()}


def compiled():
    out = []
    for name, names, summaries in RULES:
        n = words(names)
        s = words(summaries)
        out.append((name, n, s))
    return out


def slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def name_tokens(name):
    return {token for token in re.split(r"[^a-z0-9]+", name.lower()) if token}


def read(path):
    with open(path, encoding="utf-8", errors="replace") as handle:
        return handle.read()


def source_of(text):
    match = re.search(r"^// Source:\s*(.+)$", text[:1500], re.M)
    return match.group(1).strip() if match else ""


def summary_of(text):
    match = re.search(r'summary:\s*"((?:[^"\\]|\\.)*)"', text[:1500])
    if not match:
        return ""
    return match.group(1).replace('\\"', '"').replace("\\n", " ")


def category(name, text, rules):
    if name in PINNED:
        return PINNED[name]
    tokens = name_tokens(name)
    slugged = slug(name)
    # 1. the skill's own name, category order deciding overlaps
    for cat, ns, _ in rules:
        for pattern in ns:
            if "-" in pattern:
                if pattern in slugged:
                    return cat
            elif pattern in tokens:
                return cat
    source = source_of(text)
    # 2. the mcpservers.org segment
    match = re.search(r"/mcpservers\.org/([^/]+)/", source)
    if match:
        segment = match.group(1).lower()
        if segment in MCP_SEGMENTS:
            return MCP_SEGMENTS[segment]
    # 3. words in the summary (only if the name said nothing specific)
    summary = summary_of(text).lower()
    kept = {token for token in re.split(r"[^a-z0-9]+", summary) if token and token not in GENERIC}
    for cat, _, ss in rules:
        if kept & ss:
            return cat
    # 4. the collection the skill came from
    for collection, cat in COLLECTIONS.items():
        if f"/{collection}/" in source:
            return cat
    return "misc"


def skill_dirs():
    """Every `skills/<name>/skill.rs`, plus nested phases under an umbrella (`skills/pentest/recon`)."""
    for entry in sorted(os.listdir(SKILLS)):
        folder = os.path.join(SKILLS, entry)
        if not os.path.isdir(folder):
            continue
        if os.path.isfile(os.path.join(folder, "skill.rs")):
            yield entry, folder
            for child in sorted(os.listdir(folder)):
                nested = os.path.join(folder, child)
                if os.path.isfile(os.path.join(nested, "skill.rs")):
                    yield f"{entry}/{child}", nested
        elif entry not in ("scripts", "references", "assets"):
            # an already-categorised directory: skills/<category>/<skill>
            for child in sorted(os.listdir(folder)):
                candidate = os.path.join(folder, child)
                if os.path.isfile(os.path.join(candidate, "skill.rs")):
                    yield f"{entry}/{child}", candidate


def rewrite_dir(path, old, new):
    text = read(path)
    before = text
    text = text.replace(f'dir: "mcode/skills/{old}"', f'dir: "mcode/skills/{new}"')
    if text != before:
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(text)
    return text != before


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--apply", action="store_true", help="move folders (default is a dry run)")
    parser.add_argument("--only-new", action="store_true", help="skip skills already inside a category")
    args = parser.parse_args()

    rules = compiled()
    plan = []
    for name, folder in skill_dirs():
        if "/" in name:
            # nested phase: travels with its parent, never moved on its own
            continue
        text = read(os.path.join(folder, "skill.rs"))
        cat = category(name, text, rules)
        plan.append((name, folder, cat, text[:1]))

    # a skill already inside skills/<cat>/<name> is done
    if args.only_new:
        plan = [item for item in plan if os.path.dirname(item[1]) == SKILLS]

    counts = {}
    for _, _, cat, _ in plan:
        counts[cat] = counts.get(cat, 0) + 1
    print(f"skills {len(plan)}")
    for cat in CATEGORY_ORDER + ["misc"]:
        if cat in counts:
            print(f"{counts[cat]:5d}  {cat}")

    by_cat = {}
    for name, folder, cat, _ in plan:
        by_cat.setdefault(cat, []).append(name)
    print("\nexamples")
    for cat in CATEGORY_ORDER + ["misc"]:
        if cat in by_cat:
            sample = ", ".join(by_cat[cat][:8])
            print(f"  {cat:<16} {sample}")

    leftovers = by_cat.get("misc", [])
    if leftovers:
        print(f"\nmisc ({len(leftovers)}): {', '.join(leftovers[:60])}")

    if not args.apply:
        print("\ndry run — re-run with --apply")
        return 0

    # Two phases through a staging directory outside the tree: a skill named after its own
    # category (there is a skill `ai` and a category `ai`) would otherwise be moved into itself.
    staging = os.path.join(ROOT, "target", "skills-staging")
    shutil.rmtree(staging, ignore_errors=True)
    os.makedirs(staging)

    moved = 0
    staged = []
    for name, folder, cat, _ in plan:
        if os.path.dirname(folder) == os.path.join(SKILLS, cat):
            continue
        stage = os.path.join(staging, name)
        shutil.move(folder, stage)
        staged.append((name, cat))

    for name, cat in staged:
        target_folder = os.path.join(SKILLS, cat, name)
        os.makedirs(os.path.dirname(target_folder), exist_ok=True)
        if os.path.exists(target_folder):
            print(f"skip {name}: {target_folder} already exists", file=sys.stderr)
            shutil.move(os.path.join(staging, name), os.path.join(SKILLS, name))
            continue
        shutil.move(os.path.join(staging, name), target_folder)
        moved += 1
        # every skill.rs that moved (the umbrella and its nested phases) updates its dir
        for root, dirs, files in os.walk(target_folder):
            dirs[:] = [d for d in dirs if d not in ("scripts", "references", "assets", "target", "node_modules")]
            if "skill.rs" in files:
                rel = os.path.relpath(root, target_folder).replace(os.sep, "/")
                old = name if rel == "." else f"{name}/{rel}"
                rewrite_dir(os.path.join(root, "skill.rs"), old, f"{cat}/{old}")

    shutil.rmtree(staging, ignore_errors=True)

    manifest = {name: cat for name, _, cat, _ in plan}
    with open(MANIFEST, "w", encoding="utf-8") as handle:
        json.dump(dict(sorted(manifest.items())), handle, indent=1)
        handle.write("\n")

    write_index(counts)
    print(f"\nmoved {moved} folders; wrote {MANIFEST} and skills/CATEGORIES.md")
    return 0


def write_index(counts):
    descriptions = {
        "security": "Offensive and defensive security: pentest, exploit, recon, malware, forensics, compliance.",
        "blockchain": "Smart contracts, chains, wallets and on-chain tooling.",
        "cloud-microsoft": "Azure, Microsoft 365, Entra, Dataverse, Power Platform, Teams, Fabric.",
        "cloud": "AWS, GCP, Cloudflare, Vercel, Supabase, Terraform and the other hyperscalers.",
        "devops": "Containers, CI/CD, Kubernetes, observability, logging and deployment.",
        "data": "SQL and NoSQL stores, vector databases, ETL, pipelines, analytics.",
        "ai": "LLMs, prompts, agents, RAG, MCP, inference and model tooling.",
        "telecom": "Telnyx, Twilio, SMS, SIP, WebRTC, WhatsApp and messaging.",
        "media": "Audio, video, images, TTS/STT, rendering and generation.",
        "docs": "DOCX, XLSX, PPTX, PDF, Markdown and office documents.",
        "marketing": "Campaigns, SEO, copywriting, ads, social and growth.",
        "sales": "CRM, leads, deals, outreach, calls and customer management.",
        "finance": "Payments, invoices, billing, tax, wallets, trading and casino.",
        "productivity": "Email, calendar, notes, tasks, meetings and knowledge bases.",
        "infra": "Linux, SSH, networking, DNS, TLS, monitoring, backups and servers.",
        "web": "React/Vue/Next, browsers, scraping, WordPress, Shopify and frontends.",
        "mobile": "Android, iOS, Swift, Kotlin, Flutter and React Native.",
        "gamedev": "Unity, Unreal, Godot, Cocos and game tooling.",
        "design": "Figma, UX/UI, wireframes, typography and visual design.",
        "science": "Research, papers, math, biology, chemistry, medicine and geo.",
        "dev": "Languages, SDKs, APIs, tests, builds, Git and code quality.",
        "misc": "Skills that did not match a category; pin them in scripts/categorize-skills.py.",
    }
    lines = [
        "# Skill categories",
        "",
        "Every skill is one folder: `skills/<category>/<skill>/skill.rs` (operations in Rust, instructions in",
        "`GUIDE`). A skill is named by the `name:` field inside the file, not by the folder, so the category",
        "is a location, never part of the name. Nested phases stay inside their umbrella:",
        "`skills/security/pentest/recon/skill.rs` is the `pentest-recon` skill.",
        "",
        "| category | skills | what is in it |",
        "|---|---:|---|",
    ]
    total = 0
    for cat in CATEGORY_ORDER + ["misc"]:
        if cat not in counts:
            continue
        total += counts[cat]
        lines.append(f"| `{cat}` | {counts[cat]} | {descriptions.get(cat, '')} |")
    lines += [
        "",
        f"Total: {total} skills. `skills/.categories.json` maps every skill name to its category.",
        "",
        "Re-run `scripts/categorize-skills.py --apply` after importing new skills.",
        "",
    ]
    with open(os.path.join(SKILLS, "CATEGORIES.md"), "w", encoding="utf-8") as handle:
        handle.write("\n".join(lines))


if __name__ == "__main__":
    sys.exit(main())
