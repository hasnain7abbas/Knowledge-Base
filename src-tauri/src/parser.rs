use anyhow::Result;
use std::path::Path;

#[derive(Debug, Clone)]
pub enum DocumentType {
    Pdf,
    Markdown,
    Code(String),
    PlainText,
}

impl DocumentType {
    pub fn as_str(&self) -> &str {
        match self {
            DocumentType::Pdf => "pdf",
            DocumentType::Markdown => "markdown",
            DocumentType::Code(lang) => lang.as_str(),
            DocumentType::PlainText => "plaintext",
        }
    }
}

pub struct ParsedDocument {
    pub filename: String,
    pub content: String,
    pub doc_type: DocumentType,
}

pub fn detect_type(path: &Path) -> DocumentType {
    match path.extension().and_then(|e| e.to_str()) {
        Some("pdf") => DocumentType::Pdf,
        Some("md" | "mdx") => DocumentType::Markdown,
        Some("rs") => DocumentType::Code("rust".into()),
        Some("py") => DocumentType::Code("python".into()),
        Some("ts" | "tsx") => DocumentType::Code("typescript".into()),
        Some("js" | "jsx") => DocumentType::Code("javascript".into()),
        Some("go") => DocumentType::Code("go".into()),
        Some("java") => DocumentType::Code("java".into()),
        Some("c" | "h") => DocumentType::Code("c".into()),
        Some("cpp" | "hpp" | "cc") => DocumentType::Code("cpp".into()),
        Some("cs") => DocumentType::Code("csharp".into()),
        Some("rb") => DocumentType::Code("ruby".into()),
        Some("toml" | "yaml" | "yml" | "json" | "xml") => DocumentType::Code("config".into()),
        Some("sh" | "bash" | "zsh") => DocumentType::Code("shell".into()),
        Some("sql") => DocumentType::Code("sql".into()),
        Some("txt" | "log" | "csv") => DocumentType::PlainText,
        _ => DocumentType::PlainText,
    }
}

pub fn parse_pdf(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path)?;
    let text = pdf_extract::extract_text_from_mem(&bytes)
        .map_err(|e| anyhow::anyhow!("PDF extraction failed: {}", e))?;
    Ok(text)
}

pub fn parse_markdown(path: &Path) -> Result<String> {
    let content = std::fs::read_to_string(path)?;
    // Convert markdown to commonmark (strip complex syntax) then use raw text
    // for embeddings. Keeping raw markdown is actually fine for RAG — the LLM
    // understands markdown syntax and it preserves structure.
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, &content, &comrak::Options::default());
    let mut output = Vec::new();
    comrak::format_commonmark(root, &comrak::Options::default(), &mut output)?;
    Ok(String::from_utf8(output)?)
}

pub fn parse_text(path: &Path) -> Result<String> {
    Ok(std::fs::read_to_string(path)?)
}

pub fn parse_file(path: &Path) -> Result<ParsedDocument> {
    let doc_type = detect_type(path);
    let content = match &doc_type {
        DocumentType::Pdf => parse_pdf(path)?,
        DocumentType::Markdown => parse_markdown(path)?,
        DocumentType::Code(_) | DocumentType::PlainText => parse_text(path)?,
    };

    let filename = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    Ok(ParsedDocument {
        filename,
        content,
        doc_type,
    })
}

pub fn parse_directory(dir: &Path) -> Result<Vec<(std::path::PathBuf, ParsedDocument)>> {
    let mut docs = Vec::new();
    for entry in walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();

        // Skip hidden files, node_modules, target, .git
        let should_skip = path.components().any(|c| {
            let s = c.as_os_str().to_string_lossy();
            s.starts_with('.') || s == "node_modules" || s == "target" || s == "__pycache__"
        });
        if should_skip {
            continue;
        }

        match parse_file(path) {
            Ok(doc) if !doc.content.trim().is_empty() => {
                docs.push((path.to_path_buf(), doc));
            }
            _ => continue,
        }
    }
    Ok(docs)
}
