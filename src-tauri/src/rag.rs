use crate::embedder::Embedder;
use crate::vectorstore::{SearchResult, VectorStore};
use anyhow::Result;
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagResponse {
    pub answer: String,
    pub sources: Vec<SearchResult>,
}

#[derive(Serialize)]
struct OllamaGenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
    options: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct OllamaGenerateResponse {
    response: String,
    done: bool,
}

#[derive(Clone, Serialize)]
pub struct StreamChunk {
    pub token: String,
    pub done: bool,
}

pub struct RagPipeline {
    pub embedder: Embedder,
    pub store: Arc<Mutex<VectorStore>>,
    client: Client,
    pub model: String,
    pub base_url: String,
    pub top_k: usize,
    pub temperature: f32,
}

impl RagPipeline {
    pub fn new(
        embedder: Embedder,
        store: Arc<Mutex<VectorStore>>,
        model: &str,
        base_url: &str,
        top_k: usize,
        temperature: f32,
    ) -> Self {
        Self {
            embedder,
            store,
            client: Client::new(),
            model: model.to_string(),
            base_url: base_url.to_string(),
            top_k,
            temperature,
        }
    }

    /// Build the RAG prompt from retrieved context.
    fn build_prompt(question: &str, results: &[SearchResult], history: &str) -> String {
        let context = results
            .iter()
            .enumerate()
            .map(|(i, r)| format!("[Source {}] ({})\n{}", i + 1, r.filename, r.text))
            .collect::<Vec<_>>()
            .join("\n\n---\n\n");

        let history_section = if history.is_empty() {
            String::new()
        } else {
            format!("## Conversation History:\n{}\n\n", history)
        };

        format!(
            r#"You are a helpful assistant that answers questions based on the provided context.

## Rules:
1. Use ONLY the information from the context below to answer.
2. If the answer is not in the context, say "I don't have enough information to answer that based on the indexed documents."
3. Cite your sources using [Source N] notation.
4. Be concise but thorough.
5. If code is relevant, include code snippets with proper formatting.

{history_section}## Context:
{context}

## Question:
{question}

## Answer:"#
        )
    }

    /// Streaming query: emits tokens via Tauri events.
    pub async fn query_stream(
        &self,
        question: &str,
        history: &str,
        app_handle: &AppHandle,
    ) -> Result<Vec<SearchResult>> {
        // 1. Embed the question
        let query_embedding = self.embedder.embed(question).await?;

        // 2. Retrieve top-k chunks
        let store = self.store.lock().await;
        let results = store.search(&query_embedding, self.top_k);
        drop(store);

        if results.is_empty() {
            app_handle
                .emit(
                    "stream-chunk",
                    StreamChunk {
                        token: "No relevant documents found. Please ingest some documents first."
                            .to_string(),
                        done: true,
                    },
                )
                .ok();
            return Ok(results);
        }

        // 3. Build prompt
        let prompt = Self::build_prompt(question, &results, history);

        // 4. Stream from Ollama
        let resp = self
            .client
            .post(format!("{}/api/generate", self.base_url))
            .json(&serde_json::json!({
                "model": self.model,
                "prompt": prompt,
                "stream": true,
                "options": {
                    "temperature": self.temperature,
                    "top_p": 0.9,
                    "num_predict": 2048,
                }
            }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("Ollama generate failed ({}): {}", status, body));
        }

        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            if let Ok(text) = std::str::from_utf8(&bytes) {
                for line in text.lines() {
                    if line.trim().is_empty() {
                        continue;
                    }
                    if let Ok(parsed) = serde_json::from_str::<OllamaGenerateResponse>(line) {
                        app_handle
                            .emit(
                                "stream-chunk",
                                StreamChunk {
                                    token: parsed.response,
                                    done: parsed.done,
                                },
                            )
                            .ok();
                    }
                }
            }
        }

        Ok(results)
    }

    /// Non-streaming query.
    pub async fn query(&self, question: &str, history: &str) -> Result<RagResponse> {
        let query_embedding = self.embedder.embed(question).await?;

        let store = self.store.lock().await;
        let results = store.search(&query_embedding, self.top_k);
        drop(store);

        if results.is_empty() {
            return Ok(RagResponse {
                answer: "No relevant documents found. Please ingest some documents first."
                    .to_string(),
                sources: vec![],
            });
        }

        let prompt = Self::build_prompt(question, &results, history);

        let request = OllamaGenerateRequest {
            model: self.model.clone(),
            prompt,
            stream: false,
            options: Some(serde_json::json!({
                "temperature": self.temperature,
                "top_p": 0.9,
                "num_predict": 2048,
            })),
        };

        let resp = self
            .client
            .post(format!("{}/api/generate", self.base_url))
            .json(&request)
            .send()
            .await?;

        let gen_resp: OllamaGenerateResponse = resp.json().await?;

        Ok(RagResponse {
            answer: gen_resp.response,
            sources: results,
        })
    }
}
