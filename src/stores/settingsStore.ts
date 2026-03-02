import { create } from "zustand";

export interface AppSettings {
  ollama_url: string;
  llm_model: string;
  embedding_model: string;
  chunk_size: number;
  chunk_overlap: number;
  top_k: number;
  temperature: number;
  theme: string;
}

interface SettingsState {
  settings: AppSettings;
  setSettings: (s: AppSettings) => void;
}

export const useSettingsStore = create<SettingsState>((set) => ({
  settings: {
    ollama_url: "http://localhost:11434",
    llm_model: "llama3.1:8b",
    embedding_model: "nomic-embed-text",
    chunk_size: 2000,
    chunk_overlap: 200,
    top_k: 5,
    temperature: 0.3,
    theme: "dark",
  },
  setSettings: (settings) => set({ settings }),
}));
