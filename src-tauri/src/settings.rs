use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub ollama_url: String,
    pub llm_model: String,
    pub embedding_model: String,
    pub chunk_size: usize,
    pub chunk_overlap: usize,
    pub top_k: usize,
    pub temperature: f32,
    pub theme: String, // "light", "dark", "system"
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ollama_url: "http://localhost:11434".to_string(),
            llm_model: "llama3.1:8b".to_string(),
            embedding_model: "nomic-embed-text".to_string(),
            chunk_size: 2000,
            chunk_overlap: 200,
            top_k: 5,
            temperature: 0.3,
            theme: "dark".to_string(),
        }
    }
}

impl AppSettings {
    pub fn load(path: &str) -> Result<Self> {
        if Path::new(path).exists() {
            let data = std::fs::read_to_string(path)?;
            let settings: AppSettings = serde_json::from_str(&data)?;
            Ok(settings)
        } else {
            let settings = Self::default();
            settings.save(path)?;
            Ok(settings)
        }
    }

    pub fn save(&self, path: &str) -> Result<()> {
        if let Some(parent) = Path::new(path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }
}
