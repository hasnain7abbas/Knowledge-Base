mod chunker;
mod db;
mod embedder;
mod ingest;
mod parser;
mod rag;
mod settings;
mod vectorstore;

use db::{Conversation, Message};
use embedder::Embedder;
use rag::RagPipeline;
use rusqlite::Connection;
use settings::AppSettings;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use tokio::sync::Mutex;
use vectorstore::VectorStore;

pub struct AppState {
    pub store: Arc<Mutex<VectorStore>>,
    pub rag: Arc<Mutex<RagPipeline>>,
    pub db_conn: Arc<Mutex<Connection>>,
    pub settings: Arc<Mutex<AppSettings>>,
    pub settings_path: String,
}

// ─── Ollama ───

#[derive(serde::Serialize, serde::Deserialize)]
struct OllamaTag {
    name: String,
    size: u64,
}

#[derive(serde::Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaTag>,
}

#[tauri::command]
async fn check_ollama(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let settings = state.settings.lock().await;
    let base_url = settings.ollama_url.clone();
    drop(settings);

    let client = reqwest::Client::new();
    let resp = client
        .get(format!("{}/api/tags", base_url))
        .send()
        .await
        .map_err(|e| format!("Ollama not running: {}", e))?;

    let tags: OllamaTagsResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Ollama response: {}", e))?;

    Ok(tags.models.into_iter().map(|m| m.name).collect())
}

// ─── Ingestion ───

#[tauri::command]
async fn ingest_files(
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let settings = state.settings.lock().await;
    let embedder = Embedder::new(&settings.embedding_model, &settings.ollama_url);
    drop(settings);

    let mut results = Vec::new();
    for path_str in &paths {
        let path = std::path::Path::new(path_str);
        if path.is_dir() {
            match ingest::ingest_directory(
                path,
                state.store.clone(),
                &embedder,
                state.db_conn.clone(),
            )
            .await
            {
                Ok(msgs) => results.extend(msgs),
                Err(e) => results.push(format!("Error processing folder {}: {}", path_str, e)),
            }
        } else {
            match ingest::ingest_file(
                path,
                state.store.clone(),
                &embedder,
                state.db_conn.clone(),
            )
            .await
            {
                Ok(msg) => results.push(msg),
                Err(e) => results.push(format!("Error processing {}: {}", path_str, e)),
            }
        }
    }

    Ok(results)
}

#[tauri::command]
async fn get_index_stats(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let store = state.store.lock().await;
    Ok(serde_json::json!({
        "documents": store.document_count(),
        "chunks": store.chunk_count(),
    }))
}

#[tauri::command]
async fn list_indexed_documents(
    state: State<'_, AppState>,
) -> Result<Vec<db::DocumentRecord>, String> {
    let conn = state.db_conn.lock().await;
    db::list_documents(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_document(document_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    // Remove from vector store
    let mut store = state.store.lock().await;
    store
        .delete_by_document(&document_id)
        .map_err(|e| e.to_string())?;
    drop(store);

    // Remove from SQLite
    let conn = state.db_conn.lock().await;
    db::delete_document(&conn, &document_id).map_err(|e| e.to_string())?;

    Ok(true)
}

// ─── RAG / Chat ───

#[tauri::command]
async fn ask_question(
    question: String,
    conversation_id: String,
    state: State<'_, AppState>,
    app_handle: AppHandle,
) -> Result<serde_json::Value, String> {
    // Get recent history for conversation context
    let history = {
        let conn = state.db_conn.lock().await;
        let messages = db::get_messages(&conn, &conversation_id).unwrap_or_default();
        // Take last 6 messages for context
        messages
            .iter()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|m| format!("{}: {}", m.role, m.content))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let rag = state.rag.lock().await;
    let sources = rag
        .query_stream(&question, &history, &app_handle)
        .await
        .map_err(|e| e.to_string())?;

    Ok(serde_json::json!({
        "sources": sources,
    }))
}

// ─── Conversations ───

#[tauri::command]
async fn get_conversations(state: State<'_, AppState>) -> Result<Vec<Conversation>, String> {
    let conn = state.db_conn.lock().await;
    db::list_conversations(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_conversation(title: String, state: State<'_, AppState>) -> Result<String, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    let conv = Conversation {
        id: id.clone(),
        title,
        created_at: now,
        updated_at: now,
    };
    let conn = state.db_conn.lock().await;
    db::create_conversation(&conn, &conv).map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
async fn delete_conv(id: String, state: State<'_, AppState>) -> Result<bool, String> {
    let conn = state.db_conn.lock().await;
    db::delete_conversation(&conn, &id).map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
async fn get_messages(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<Message>, String> {
    let conn = state.db_conn.lock().await;
    db::get_messages(&conn, &conversation_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_message(
    conversation_id: String,
    role: String,
    content: String,
    sources: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let msg = Message {
        id: id.clone(),
        conversation_id,
        role,
        content,
        sources,
        timestamp: chrono::Utc::now().timestamp_millis(),
    };
    let conn = state.db_conn.lock().await;
    db::add_message(&conn, &msg).map_err(|e| e.to_string())?;
    Ok(id)
}

// ─── Settings ───

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let settings = state.settings.lock().await;
    Ok(settings.clone())
}

#[tauri::command]
async fn save_settings(
    new_settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    new_settings
        .save(&state.settings_path)
        .map_err(|e| e.to_string())?;

    // Rebuild RAG pipeline with new settings
    let embedder = Embedder::new(&new_settings.embedding_model, &new_settings.ollama_url);
    let new_rag = RagPipeline::new(
        embedder,
        state.store.clone(),
        &new_settings.llm_model,
        &new_settings.ollama_url,
        new_settings.top_k,
        new_settings.temperature,
    );

    let mut rag = state.rag.lock().await;
    *rag = new_rag;
    drop(rag);

    let mut settings = state.settings.lock().await;
    *settings = new_settings;

    Ok(true)
}

// ─── App Entry ───

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to get app data dir");
            std::fs::create_dir_all(&app_data_dir).ok();

            // Load settings
            let settings_path = app_data_dir.join("settings.json");
            let settings_path_str = settings_path.to_string_lossy().to_string();
            let settings =
                AppSettings::load(&settings_path_str).unwrap_or_default();

            // Init SQLite
            let db_path = app_data_dir.join("knowledge-base.db");
            let conn = db::init_db(&db_path.to_string_lossy())
                .expect("Failed to init database");

            // Init vector store
            let store_path = app_data_dir.join("vectors.json");
            let store = VectorStore::new(&store_path.to_string_lossy())
                .expect("Failed to init vector store");
            let store = Arc::new(Mutex::new(store));

            // Init RAG pipeline
            let embedder = Embedder::new(&settings.embedding_model, &settings.ollama_url);
            let rag = RagPipeline::new(
                embedder,
                store.clone(),
                &settings.llm_model,
                &settings.ollama_url,
                settings.top_k,
                settings.temperature,
            );

            app.manage(AppState {
                store,
                rag: Arc::new(Mutex::new(rag)),
                db_conn: Arc::new(Mutex::new(conn)),
                settings: Arc::new(Mutex::new(settings)),
                settings_path: settings_path_str,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_ollama,
            ingest_files,
            get_index_stats,
            list_indexed_documents,
            delete_document,
            ask_question,
            get_conversations,
            create_conversation,
            delete_conv,
            get_messages,
            save_message,
            get_settings,
            save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
