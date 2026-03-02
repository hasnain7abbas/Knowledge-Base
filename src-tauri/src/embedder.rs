use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct EmbedRequest {
    model: String,
    input: Vec<String>,
}

#[derive(Deserialize)]
struct EmbedResponse {
    embeddings: Vec<Vec<f32>>,
}

pub struct Embedder {
    client: Client,
    model: String,
    base_url: String,
}

impl Embedder {
    pub fn new(model: &str, base_url: &str) -> Self {
        Self {
            client: Client::new(),
            model: model.to_string(),
            base_url: base_url.to_string(),
        }
    }

    /// Embed a batch of texts. Returns a Vec of embedding vectors.
    pub async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Ollama has a limit on batch size, process in chunks of 50
        let mut all_embeddings = Vec::new();
        for batch in texts.chunks(50) {
            let request = EmbedRequest {
                model: self.model.clone(),
                input: batch.to_vec(),
            };

            let resp = self
                .client
                .post(format!("{}/api/embed", self.base_url))
                .json(&request)
                .send()
                .await?;

            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                return Err(anyhow::anyhow!(
                    "Embedding request failed ({}): {}",
                    status,
                    body
                ));
            }

            let embed_resp: EmbedResponse = resp.json().await?;
            all_embeddings.extend(embed_resp.embeddings);
        }

        Ok(all_embeddings)
    }

    /// Embed a single text
    pub async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let results = self.embed_batch(&[text.to_string()]).await?;
        results
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("No embedding returned"))
    }
}
