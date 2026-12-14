use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "docs",
        summary: "Read and write office documents: docx, xlsx, pptx, pdf.",
        dir: "mcode/skills/docs/docs",
        ops: &[
            Op { name: "text", summary: "All the text of a document, whichever format it is.", usage: "text <file>", run: text },
            Op { name: "docx", summary: "Paragraphs, tables and headers of a .docx.", usage: "docx <file>", run: |args| ooxml(args, "word/document.xml") },
            Op { name: "xlsx", summary: "Sheet names and cell values of a .xlsx.", usage: "xlsx <file>", run: xlsx },
            Op { name: "pptx", summary: "Slide titles and body text of a .pptx.", usage: "pptx <file>", run: pptx },
            Op { name: "pdf", summary: "Page text of a PDF (pdftotext).", usage: "pdf <file> [--pages 1-5]", run: pdf },
        ],
    }
}

fn text(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    match file.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "docx" => ooxml(args, "word/document.xml"),
        "xlsx" => xlsx(args),
        "pptx" => pptx(args),
        "pdf" => pdf(args),
        other => Err(format!("{other}: not a document format this skill reads")),
    }
}

/// One part of an OOXML zip, tags stripped: `unzip -p FILE PART`.
fn ooxml(args: &Args, part: &str) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    let xml = sh_ok("unzip", &["-p", file, part])?;
    Ok(clean(&xml, part))
}

fn clean(xml: &str, part: &str) -> String {
    let mut out = String::new();
    if part.starts_with("word/") || part.starts_with("ppt/slides/") || part.starts_with("xl/sharedStrings") {
        for chunk in xml.split("<w:p").skip(1) {
            let text: String = chunk
                .split("<w:t")
                .skip(1)
                .filter_map(|piece| piece.split('>').nth(1))
                .filter_map(|piece| piece.split("</w:t>").next())
                .collect::<Vec<_>>()
                .join("");
            if !text.trim().is_empty() {
                out.push_str(&text);
                out.push('\n');
            }
        }
        if out.is_empty() {
            out = html_text(&xml.replace("</a:p>", "\n").replace("</w:p>", "\n"));
        }
    }
    out.trim().to_string()
}

fn xlsx(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    let shared = sh("unzip", &["-p", file, "xl/sharedStrings.xml"])?.out;
    let strings: Vec<String> = shared
        .split("<si>")
        .skip(1)
        .map(|chunk| html_text(&chunk.replace('<', " <")))
        .map(|text| text.trim().to_string())
        .collect();
    let listing = sh_ok("unzip", &["-l", file])?;
    let sheets: Vec<String> = listing
        .lines()
        .filter_map(|line| line.split_whitespace().last())
        .filter(|name| name.starts_with("xl/worksheets/") && name.ends_with(".xml"))
        .map(str::to_string)
        .collect();
    if sheets.is_empty() {
        return Err("no worksheets".into());
    }
    let mut out = String::new();
    for sheet in sheets {
        let xml = sh_ok("unzip", &["-p", file, &sheet])?;
        out.push_str(&format!("\n## {sheet}\n"));
        for row in xml.split("<row").skip(1) {
            let mut cells = Vec::new();
            for cell in row.split("<c ").skip(1) {
                let value = cell.split("<v>").nth(1).and_then(|rest| rest.split("</v>").next()).unwrap_or("");
                let is_shared = cell.split('>').next().unwrap_or("").contains("t=\"s\"");
                let value = if is_shared {
                    value.parse::<usize>().ok().and_then(|index| strings.get(index)).cloned().unwrap_or_default()
                } else {
                    value.to_string()
                };
                if !value.is_empty() {
                    cells.push(value);
                }
            }
            if !cells.is_empty() {
                out.push_str(&cells.join(" | "));
                out.push('\n');
            }
        }
    }
    Ok(out.trim().to_string())
}

fn pptx(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    let listing = sh_ok("unzip", &["-l", file])?;
    let mut slides: Vec<String> = listing
        .lines()
        .filter_map(|line| line.split_whitespace().last())
        .filter(|name| name.starts_with("ppt/slides/slide") && name.ends_with(".xml"))
        .map(str::to_string)
        .collect();
    slides.sort_by_key(|name| name.trim_start_matches("ppt/slides/slide").trim_end_matches(".xml").parse::<u32>().unwrap_or(0));
    let mut out = String::new();
    for slide in slides {
        let xml = sh_ok("unzip", &["-p", file, &slide])?;
        let mut text: Vec<String> = xml
            .split("<a:t>")
            .skip(1)
            .filter_map(|piece| piece.split("</a:t>").next())
            .map(|piece| piece.trim().to_string())
            .filter(|piece| !piece.is_empty())
            .collect();
        text.dedup();
        out.push_str(&format!("\n## {slide}\n{}\n", text.join("\n")));
    }
    Ok(out.trim().to_string())
}

fn pdf(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    if !have("pdftotext") {
        return Err("pdftotext is missing (poppler-utils)".into());
    }
    let mut argv = vec!["-layout".to_string()];
    if let Some(pages) = args.val("pages") {
        argv.push("-f".into());
        argv.push(pages.split('-').next().unwrap_or("1").into());
        argv.push("-l".into());
        argv.push(pages.split('-').nth(1).unwrap_or("9999").into());
    }
    argv.push(file.into());
    argv.push("-".into());
    let borrowed: Vec<&str> = argv.iter().map(String::as_str).collect();
    sh_ok("pdftotext", &borrowed)
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# docs — office documents\n\nOne op per format, plus `text` which sniffs the file and picks the right one.\n\n```bash\nskill run docs text report.docx           # everything the document says\nskill run docs docx report.docx           # paragraphs, tables, headers\nskill run docs xlsx book.xlsx             # sheet names + cell values\nskill run docs pptx deck.pptx             # slide titles + body text\nskill run docs pdf invoice.pdf            # page text\nskill run docs pdf invoice.pdf --pages 1-5\n```\n\n## How it works\n\n`.docx`, `.xlsx` and `.pptx` are zip archives of XML: the op unzips the relevant part\n(`word/document.xml`, `xl/sharedStrings.xml` + `xl/worksheets/*`, `ppt/slides/*`) and flattens the\ntext runs, keeping paragraph and row boundaries. PDFs go through `pdftotext` (`-layout` for tables).\n\n## When to use it\n\n* An attachment, invoice, contract or report that must be read rather than opened by hand.\n* A spreadsheet where the numbers matter: `xlsx` keeps labels and values together per row.\n* A deck you were asked to summarize: `pptx` returns the text in slide order.\n* A PDF that has no copyable text (a scan) — that needs OCR: `bash tesseract file.png -` after\n  rendering the page (`pdftoppm -png -r 200 -f 1 -l 1 file.pdf page`).\n\n## Gotchas\n\n* Old binary formats (`.doc`, `.xls`, `.ppt`) are not OOXML; convert first with\n  `soffice --headless --convert-to docx file.doc`.\n* Charts and embedded images carry no text; only the surrounding labels do.\n* Encrypted documents fail to unzip — that is the answer, not a bug.";
