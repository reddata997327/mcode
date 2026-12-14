use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "web",
        summary: "Build and inspect the web: fetch a page, read it, list links and tables, scaffold an app.",
        dir: "mcode/skills/web/web",
        ops: &[
            Op { name: "fetch", summary: "Status, headers and body of a URL.", usage: "fetch <url> [--max 4000]", run: fetch },
            Op { name: "text", summary: "Readable text of a page.", usage: "text <url>", run: text },
            Op { name: "links", summary: "Every href on a page, absolute.", usage: "links <url>", run: links },
            Op { name: "tables", summary: "The tables of a page as rows.", usage: "tables <url>", run: tables },
            Op { name: "scaffold", summary: "Write a starter app (html, vite-react, express).", usage: "scaffold <html|vite-react|express> <dir>", run: scaffold },
        ],
    }
}

fn get(url: &str) -> Result<Response, String> {
    http("GET", url, None, &[("user-agent", "Mozilla/5.0 (mcode)"), ("accept", "text/html,*/*")])
}

fn fetch(args: &Args) -> Result<String, String> {
    let url = args.require(0, "a URL")?;
    let response = get(url)?;
    let max: usize = args.val("max").and_then(|n| n.parse().ok()).unwrap_or(4000);
    let body = &response.body;
    let cut = body.char_indices().nth(max).map(|(index, _)| index).unwrap_or(body.len());
    Ok(format!("HTTP {}\n{}\n\n{}{}", response.status, response.headers.trim(), &body[..cut], if cut < body.len() { "…" } else { "" }))
}

fn text(args: &Args) -> Result<String, String> {
    let url = args.require(0, "a URL")?;
    let response = get(url)?;
    let text = html_text(&response.body);
    let cut = text.char_indices().nth(6000).map(|(index, _)| index).unwrap_or(text.len());
    Ok(text[..cut].to_string())
}

fn links(args: &Args) -> Result<String, String> {
    let url = args.require(0, "a URL")?;
    let response = get(url)?;
    let base = url.split("//").nth(1).and_then(|rest| rest.split('/').next()).unwrap_or("");
    let scheme = url.split("//").next().unwrap_or("https");
    let mut out = Vec::new();
    for piece in response.body.split("href=\"").skip(1) {
        let Some(href) = piece.split('"').next() else { continue };
        let href = href.trim();
        if href.is_empty() || href.starts_with('#') || href.starts_with("javascript:") || href.starts_with("mailto:") {
            continue;
        }
        let absolute = if href.starts_with("http") {
            href.to_string()
        } else if href.starts_with("//") {
            format!("{scheme}:{href}")
        } else if href.starts_with('/') {
            format!("{scheme}://{base}{href}")
        } else {
            format!("{scheme}://{base}/{href}")
        };
        if !out.contains(&absolute) {
            out.push(absolute);
        }
    }
    Ok(out.join("\n"))
}

fn tables(args: &Args) -> Result<String, String> {
    let url = args.require(0, "a URL")?;
    let response = get(url)?;
    let mut out = String::new();
    for (index, table) in response.body.split("<table").skip(1).enumerate() {
        out.push_str(&format!("\n## table {}\n", index + 1));
        for row in table.split("<tr").skip(1) {
            let cells: Vec<String> = row
                .split("<t")
                .skip(1)
                .filter_map(|cell| cell.split('>').nth(1))
                .filter_map(|cell| cell.split("</t").next())
                .map(|cell| html_text(cell).trim().to_string())
                .filter(|cell| !cell.is_empty())
                .collect();
            if !cells.is_empty() {
                out.push_str(&format!("{}\n", cells.join(" | ")));
            }
        }
    }
    if out.is_empty() {
        return Ok("no tables".into());
    }
    Ok(out.trim().to_string())
}

fn scaffold(args: &Args) -> Result<String, String> {
    let kind = args.require(0, "a template (html, vite-react, express)")?;
    let dir = std::path::PathBuf::from(args.require(1, "a directory")?);
    let files: &[(&str, &str)] = match kind {
        "html" => &[
            ("index.html", "<!doctype html>\n<html lang=\"en\">\n  <head>\n    <meta charset=\"utf-8\">\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n    <title>app</title>\n    <link rel=\"stylesheet\" href=\"style.css\">\n  </head>\n  <body>\n    <main id=\"app\"></main>\n    <script src=\"app.js\"></script>\n  </body>\n</html>\n"),
            ("style.css", ":root { color-scheme: light dark; --gap: 1rem; }\n* { box-sizing: border-box; }\nbody { margin: 0; font: 16px/1.5 system-ui, sans-serif; padding: var(--gap); }\n"),
            ("app.js", "const app = document.querySelector('#app');\napp.textContent = 'ready';\n"),
        ],
        "vite-react" => &[
            ("index.html", "<!doctype html>\n<html lang=\"en\">\n  <head><meta charset=\"utf-8\"><title>app</title></head>\n  <body><div id=\"root\"></div><script type=\"module\" src=\"/src/main.jsx\"></script></body>\n</html>\n"),
            ("src/main.jsx", "import React from 'react';\nimport { createRoot } from 'react-dom/client';\nimport App from './App.jsx';\n\ncreateRoot(document.getElementById('root')).render(<App />);\n"),
            ("src/App.jsx", "export default function App() {\n  return <main>ready</main>;\n}\n"),
            ("package.json", "{\n  \"name\": \"app\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": { \"dev\": \"vite\", \"build\": \"vite build\" },\n  \"dependencies\": { \"react\": \"^19.0.0\", \"react-dom\": \"^19.0.0\" },\n  \"devDependencies\": { \"vite\": \"^6.0.0\" }\n}\n"),
        ],
        "express" => &[
            ("server.js", "import express from 'express';\n\nconst app = express();\napp.use(express.json());\napp.get('/health', (_req, res) => res.json({ ok: true }));\napp.listen(process.env.PORT || 3000);\n"),
            ("package.json", "{\n  \"name\": \"app\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": { \"start\": \"node server.js\" },\n  \"dependencies\": { \"express\": \"^5.0.0\" }\n}\n"),
        ],
        other => return Err(format!("unknown template {other:?}; use html, vite-react or express")),
    };
    for (name, body) in files {
        write(&dir.join(name), body)?;
    }
    Ok(format!("wrote {} files to {}", files.len(), dir.display()))
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# web — fetch, read, scaffold\n\n```bash\nskill run web fetch https://example.com            # status, headers, body\nskill run web text  https://example.com            # readable text, no markup\nskill run web links https://example.com            # every href, absolute\nskill run web tables https://example.com/prices    # tables as rows\nskill run web scaffold vite-react ~/app            # starter project on disk\n```\n\n## Reading a page\n\n`fetch` sends a normal browser `User-Agent` and follows redirects; it prints the status line, the\nheaders and the body (capped, `--max` to change). `text` strips scripts, styles and tags and keeps\nblock boundaries, which is what you want for summarizing or searching. `links` resolves hrefs\nagainst the base URL and drops `javascript:` and anchors.\n\n## Scaffolding\n\n* `html` — one `index.html` with inline CSS/JS, no build step.\n* `vite-react` — `package.json`, `vite.config.js`, `index.html`, `src/main.jsx`, `src/App.jsx` with a\n  working counter; `npm install && npm run dev` afterwards.\n* `express` — `package.json` + `server.js` with a `/` route, JSON body parsing and static serving.\n\n## Gotchas\n\n* A 403 usually means a bot check: try `fetch` with a different UA or go through the pentest `http`\n  op, which sets the headers explicitly.\n* Content rendered only by JavaScript is not in the HTML; use a browser (roxbrowser) or the app's API.\n* `tables` returns cells in row order — the first row is usually the header.";
