use crate::chunker::{chunk_text, ChunkConfig};
use crate::db::{self, DocumentRecord};
use crate::embedder::Embedder;
use crate::parser::{self, DocumentType};
use crate::vectorstore::{VectorRecord, VectorStore};
use anyhow::Result;
use rusqlite::Connection;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

pub async fn ingest_file(
    path: &Path,
    store: Arc<Mutex<VectorStore>>,
    embedder: &Embedder,
    db_conn: Arc<Mutex<Connection>>,
) -> Result<String> {
    let document_id = uuid::Uuid::new_v4().to_string();

    // 1. Parse
    let doc = parser::parse_file(path)?;

    if doc.content.trim().is_empty() {
        return Err(anyhow::anyhow!("Document is empty or could not be parsed"));
    }

    // 2. Chunk
    let config = match &doc.doc_type {
        DocumentType::Code(_) => ChunkConfig::for_code(),
        _ => ChunkConfig::default(),
    };
    let chunks = chunk_text(&doc.content, &document_id, &doc.filename, &config);

    if chunks.is_empty() {
        return Err(anyhow::anyhow!("No chunks generated from document"));
    }

    // 3. Embed (batch)
    let texts: Vec<String> = chunks.iter().map(|c| c.text.clone()).collect();
    let embeddings = embedder.embed_batch(&texts).await?;

    // 4. Store vectors
    let records: Vec<VectorRecord> = chunks
        .into_iter()
        .zip(embeddings.into_iter())
        .map(|(chunk, embedding)| VectorRecord {
            id: chunk.id,
            text: chunk.text,
            document_id: chunk.document_id,
            filename: chunk.filename,
            chunk_index: chunk.chunk_index,
            embedding,
        })
        .collect();

    let chunk_count = records.len();
    store.lock().await.add(records)?;

    // 5. Record in SQLite
    let file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0) as i64;
    let doc_record = DocumentRecord {
        id: document_id.clone(),
        filename: doc.filename.clone(),
        filepath: path.to_string_lossy().to_string(),
        doc_type: doc.doc_type.as_str().to_string(),
        chunk_count: chunk_count as i64,
        indexed_at: chrono::Utc::now().timestamp_millis(),
        file_size,
    };
    let conn = db_conn.lock().await;
    db::add_document(&conn, &doc_record)?;
    drop(conn);

    Ok(format!(
        "Indexed '{}': {} chunks ({})",
        doc.filename,
        chunk_count,
        format_bytes(file_size as u64)
    ))
}

pub async fn ingest_directory(
    dir: &Path,
    store: Arc<Mutex<VectorStore>>,
    embedder: &Embedder,
    db_conn: Arc<Mutex<Connection>>,
) -> Result<Vec<String>> {
    let parsed = parser::parse_directory(dir)?;
    let mut results = Vec::new();

    for (path, _) in &parsed {
        match ingest_file(path, store.clone(), embedder, db_conn.clone()).await {
            Ok(msg) => results.push(msg),
            Err(e) => results.push(format!("Error: {} - {}", path.display(), e)),
        }
    }

    Ok(results)
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
