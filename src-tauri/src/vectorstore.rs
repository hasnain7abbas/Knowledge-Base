use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorRecord {
    pub id: String,
    pub text: String,
    pub document_id: String,
    pub filename: String,
    pub chunk_index: usize,
    pub embedding: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub text: String,
    pub filename: String,
    pub chunk_index: usize,
    pub score: f32,
}

/// On-disk vector store using a JSON file.
/// For MVP; swap to LanceDB or SQLite+vector extension for scale.
pub struct VectorStore {
    records: Vec<VectorRecord>,
    db_path: String,
}

impl VectorStore {
    pub fn new(db_path: &str) -> Result<Self> {
        let records = if Path::new(db_path).exists() {
            let data = std::fs::read_to_string(db_path)?;
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            Vec::new()
        };

        Ok(Self {
            records,
            db_path: db_path.to_string(),
        })
    }

    pub fn add(&mut self, records: Vec<VectorRecord>) -> Result<()> {
        self.records.extend(records);
        self.save()?;
        Ok(())
    }

    pub fn search(&self, query_embedding: &[f32], top_k: usize) -> Vec<SearchResult> {
        let mut scored: Vec<(f32, &VectorRecord)> = self
            .records
            .iter()
            .map(|r| (cosine_similarity(query_embedding, &r.embedding), r))
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        scored
            .into_iter()
            .take(top_k)
            .map(|(score, r)| SearchResult {
                id: r.id.clone(),
                text: r.text.clone(),
                filename: r.filename.clone(),
                chunk_index: r.chunk_index,
                score,
            })
            .collect()
    }

    pub fn delete_by_document(&mut self, document_id: &str) -> Result<usize> {
        let before = self.records.len();
        self.records.retain(|r| r.document_id != document_id);
        let removed = before - self.records.len();
        self.save()?;
        Ok(removed)
    }

    pub fn document_count(&self) -> usize {
        self.records
            .iter()
            .map(|r| &r.document_id)
            .collect::<HashSet<_>>()
            .len()
    }

    pub fn chunk_count(&self) -> usize {
        self.records.len()
    }

    /// Returns list of (document_id, filename, chunk_count).
    pub fn list_documents(&self) -> Vec<(String, String, usize)> {
        let mut docs: std::collections::HashMap<String, (String, usize)> =
            std::collections::HashMap::new();
        for r in &self.records {
            let entry = docs
                .entry(r.document_id.clone())
                .or_insert_with(|| (r.filename.clone(), 0));
            entry.1 += 1;
        }
        docs.into_iter()
            .map(|(id, (name, count))| (id, name, count))
            .collect()
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = Path::new(&self.db_path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string(&self.records)?;
        std::fs::write(&self.db_path, data)?;
        Ok(())
    }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }
    dot / (norm_a * norm_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let v = vec![1.0, 0.0, 0.0];
        assert!((cosine_similarity(&v, &v) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let a = vec![1.0, 0.0];
        let b = vec![0.0, 1.0];
        assert!(cosine_similarity(&a, &b).abs() < 1e-6);
    }
}
