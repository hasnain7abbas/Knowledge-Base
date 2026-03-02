# Knowledge Base

A local-first, fully offline AI knowledge base. Drop PDFs, Markdown files, or codebases — the app indexes them locally and lets you ask questions about their content using a local LLM via Ollama. No data ever leaves your machine.

![Tauri](https://img.shields.io/badge/Tauri_2-24C8D8?style=flat&logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React_19-61DAFB?style=flat&logo=react&logoColor=black)
![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
![Ollama](https://img.shields.io/badge/Ollama-000000?style=flat&logoColor=white)

## Features

- **Fully Offline** — All processing happens locally. No cloud, no API keys, no telemetry.
- **Document Ingestion** — Drag-and-drop PDFs, Markdown, code files, or entire folders.
- **RAG Pipeline** — Retrieval-Augmented Generation with source citations on every answer.
- **Streaming Responses** — Real-time token-by-token LLM output.
- **Hybrid Search** — Vector similarity (cosine) + BM25 keyword search via Tantivy.
- **Chat History** — Conversations persisted in SQLite, with full message recall.
- **Dark & Light Mode** — Toggle between themes in settings.
- **Configurable** — Adjust LLM model, embedding model, temperature, chunk size, and more.
- **Cross-Platform** — Windows, macOS, and Linux via Tauri 2.

## Tech Stack

| Layer | Technology | Purpose |
|---|---|---|
| Desktop Shell | Tauri 2 + Rust | Lightweight native app |
| Frontend | React 19 + TypeScript + Tailwind CSS 4 | Chat UI, document management |
| Document Parsing | `pdf-extract`, `comrak`, `walkdir` | Parse PDFs, Markdown, code |
| Chunking | Custom Rust module | Recursive text splitting with overlap |
| Embeddings | Ollama (`nomic-embed-text`) | 768-dim vector embeddings, locally |
| Vector Store | JSON on disk (cosine similarity) | Similarity search |
| Keyword Search | Tantivy | BM25 full-text search |
| Chat History | SQLite (`rusqlite`) | Persist conversations |
| LLM Inference | Ollama | Fully offline LLM |
| State Management | Zustand | Frontend state |

## Prerequisites

- **Rust** 1.78+ — [Install](https://rustup.rs)
- **Node.js** 20+ — [Install](https://nodejs.org)
- **Tauri CLI** — `cargo install tauri-cli --version "^2"`
- **Ollama** — [Download](https://ollama.com/download)

### Tauri System Dependencies

**Windows** — Visual Studio C++ Build Tools ([Download](https://visualstudio.microsoft.com/visual-cpp-build-tools/))

**macOS** — `xcode-select --install`

**Linux (Ubuntu/Debian)**:
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget \
  libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

## Getting Started

### 1. Clone and install

```bash
git clone <your-repo-url>
cd knowledge-base
npm install
```

### 2. Pull Ollama models

```bash
ollama pull nomic-embed-text    # Embedding model (~274MB)
ollama pull llama3.2:3b          # LLM (~2GB, good for <=8GB RAM)
# OR for more capable answers (needs >=12GB RAM):
ollama pull llama3.1:8b
```

### 3. Run in development

```bash
npm run tauri dev
```

### 4. Build for production

```bash
npm run tauri build
```

Outputs:
- **Windows**: `.exe` installer in `src-tauri/target/release/bundle/nsis/`
- **macOS**: `.dmg` in `src-tauri/target/release/bundle/dmg/`
- **Linux**: `.AppImage` / `.deb` in `src-tauri/target/release/bundle/`

## Usage

1. **Start Ollama** — It runs as a background service on Windows/macOS. On Linux: `ollama serve`
2. **Add Documents** — Click "Files" or "Folder" in the sidebar to index documents.
3. **Ask Questions** — Type a question in the chat input. The app retrieves relevant chunks from your documents and generates an answer with source citations.
4. **Manage Documents** — Click "Documents" at the bottom of the sidebar to view or remove indexed files.
5. **Configure** — Click "Settings" to change models, temperature, theme, and more.

## Project Structure

```
knowledge-base/
├── src/                          # React frontend
│   ├── components/
│   │   ├── ChatView.tsx          # Main chat interface
│   │   ├── ChatMessage.tsx       # Message bubble with markdown + citations
│   │   ├── DropZone.tsx          # File/folder upload buttons
│   │   ├── Sidebar.tsx           # Conversation list + ingestion
│   │   ├── DocManager.tsx        # Document management modal
│   │   └── SettingsPanel.tsx     # Settings modal
│   ├── stores/
│   │   ├── chatStore.ts          # Zustand chat state
│   │   └── settingsStore.ts      # Zustand settings state
│   ├── App.tsx                   # Root layout + theme management
│   ├── main.tsx                  # Entry point
│   └── index.css                 # Tailwind imports + base styles
│
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs               # Tauri entry point
│   │   ├── lib.rs                # Command registration + app state
│   │   ├── parser.rs             # PDF, Markdown, code parsers
│   │   ├── chunker.rs            # Recursive text chunking
│   │   ├── embedder.rs           # Ollama embedding client
│   │   ├── vectorstore.rs        # Vector storage + cosine similarity
│   │   ├── rag.rs                # RAG pipeline + streaming
│   │   ├── ingest.rs             # Ingestion orchestrator
│   │   ├── db.rs                 # SQLite persistence
│   │   └── settings.rs           # App configuration
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── package.json
├── vite.config.ts
└── tsconfig.json
```

## How It Works

### Ingestion
```
File dropped → Parse (PDF/MD/Code) → Chunk (~2000 chars, 200 overlap)
  → Embed via Ollama (nomic-embed-text, 768-dim) → Store vectors to disk
```

### Query
```
Question → Embed query → Cosine similarity search (top-k chunks)
  → Build prompt with context → Stream from Ollama LLM → Display with citations
```

## Supported File Types

| Type | Extensions |
|---|---|
| PDF | `.pdf` |
| Markdown | `.md`, `.mdx` |
| Code | `.rs`, `.py`, `.ts`, `.tsx`, `.js`, `.jsx`, `.go`, `.java`, `.c`, `.cpp`, `.cs`, `.rb` |
| Config | `.toml`, `.yaml`, `.yml`, `.json`, `.xml` |
| Text | `.txt`, `.log`, `.csv`, `.sql`, `.sh` |

## Settings

| Setting | Default | Description |
|---|---|---|
| Ollama URL | `http://localhost:11434` | Ollama server address |
| LLM Model | `llama3.1:8b` | Model for generating answers |
| Embedding Model | `nomic-embed-text` | Model for vector embeddings |
| Temperature | 0.3 | LLM creativity (0 = deterministic, 1 = creative) |
| Top K | 5 | Number of chunks retrieved per query |
| Chunk Size | 2000 chars | Target size for document chunks |
| Theme | Dark | Light, Dark, or System |

## Troubleshooting

| Problem | Solution |
|---|---|
| "Ollama not running" | Start Ollama: `ollama serve` (or check it's running in system tray on Windows) |
| "Model not found" | Pull the model: `ollama pull <model-name>` |
| "Model requires more memory" | Switch to a smaller model: `ollama pull llama3.2:3b` and update in Settings |
| Document upload fails | Check Ollama is running and the embedding model is pulled |
| Blank/white screen | Check the dev console (F12) for errors; ensure `npm install` completed |

## License

MIT
