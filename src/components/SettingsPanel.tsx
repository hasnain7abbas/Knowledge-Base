import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { X, Save, Loader2 } from "lucide-react";
import { useSettingsStore, type AppSettings } from "../stores/settingsStore";

interface Props {
  onClose: () => void;
}

export function SettingsPanel({ onClose }: Props) {
  const { settings, setSettings } = useSettingsStore();
  const [local, setLocal] = useState<AppSettings>({ ...settings });
  const [saving, setSaving] = useState(false);
  const [models, setModels] = useState<string[]>([]);

  useEffect(() => {
    // Load current settings from backend
    invoke<AppSettings>("get_settings")
      .then((s) => {
        setLocal(s);
        setSettings(s);
      })
      .catch(console.error);

    // Load available models
    invoke<string[]>("check_ollama")
      .then(setModels)
      .catch(() => setModels([]));
  }, []);

  const handleSave = async () => {
    setSaving(true);
    try {
      await invoke("save_settings", { newSettings: local });
      setSettings(local);
      onClose();
    } catch (err) {
      console.error("Failed to save settings:", err);
    }
    setSaving(false);
  };

  const update = (key: keyof AppSettings, value: string | number) => {
    setLocal((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
      <div className="bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-700 rounded-xl w-full max-w-md shadow-2xl">
        <div className="flex items-center justify-between px-5 py-4 border-b border-zinc-200 dark:border-zinc-800">
          <h2 className="text-base font-semibold">Settings</h2>
          <button
            onClick={onClose}
            className="p-1.5 rounded-lg hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
          >
            <X className="w-4 h-4 text-zinc-500 dark:text-zinc-400" />
          </button>
        </div>

        <div className="p-5 space-y-4 max-h-[60vh] overflow-y-auto">
          {/* Ollama URL */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              Ollama URL
            </label>
            <input
              type="text"
              value={local.ollama_url}
              onChange={(e) => update("ollama_url", e.target.value)}
              className="w-full rounded-lg border border-zinc-300 dark:border-zinc-700
                         bg-zinc-50 dark:bg-zinc-800 px-3 py-2 text-sm
                         focus:outline-none focus:ring-2 focus:ring-violet-500"
            />
          </div>

          {/* LLM Model */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              LLM Model
            </label>
            <select
              value={local.llm_model}
              onChange={(e) => update("llm_model", e.target.value)}
              className="w-full rounded-lg border border-zinc-300 dark:border-zinc-700
                         bg-zinc-50 dark:bg-zinc-800 px-3 py-2 text-sm
                         focus:outline-none focus:ring-2 focus:ring-violet-500"
            >
              {models.map((m) => (
                <option key={m} value={m}>
                  {m}
                </option>
              ))}
              {!models.includes(local.llm_model) && (
                <option value={local.llm_model}>{local.llm_model}</option>
              )}
            </select>
          </div>

          {/* Embedding Model */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              Embedding Model
            </label>
            <select
              value={local.embedding_model}
              onChange={(e) => update("embedding_model", e.target.value)}
              className="w-full rounded-lg border border-zinc-300 dark:border-zinc-700
                         bg-zinc-50 dark:bg-zinc-800 px-3 py-2 text-sm
                         focus:outline-none focus:ring-2 focus:ring-violet-500"
            >
              {models.map((m) => (
                <option key={m} value={m}>
                  {m}
                </option>
              ))}
              {!models.includes(local.embedding_model) && (
                <option value={local.embedding_model}>
                  {local.embedding_model}
                </option>
              )}
            </select>
          </div>

          {/* Temperature */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              Temperature: {local.temperature.toFixed(1)}
            </label>
            <input
              type="range"
              min="0"
              max="1"
              step="0.1"
              value={local.temperature}
              onChange={(e) => update("temperature", parseFloat(e.target.value))}
              className="w-full accent-violet-600"
            />
          </div>

          {/* Top K */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              Top K Results: {local.top_k}
            </label>
            <input
              type="range"
              min="1"
              max="20"
              step="1"
              value={local.top_k}
              onChange={(e) => update("top_k", parseInt(e.target.value))}
              className="w-full accent-violet-600"
            />
          </div>

          {/* Chunk Size */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              Chunk Size: {local.chunk_size} chars
            </label>
            <input
              type="range"
              min="500"
              max="5000"
              step="100"
              value={local.chunk_size}
              onChange={(e) => update("chunk_size", parseInt(e.target.value))}
              className="w-full accent-violet-600"
            />
          </div>

          {/* Theme */}
          <div>
            <label className="block text-xs font-medium text-zinc-600 dark:text-zinc-400 mb-1">
              Theme
            </label>
            <div className="flex gap-2">
              {["light", "dark", "system"].map((t) => (
                <button
                  key={t}
                  onClick={() => update("theme", t)}
                  className={`flex-1 px-3 py-1.5 rounded-lg text-xs font-medium transition-colors
                    ${
                      local.theme === t
                        ? "bg-violet-600 text-white"
                        : "bg-zinc-100 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200 dark:hover:bg-zinc-700"
                    }`}
                >
                  {t.charAt(0).toUpperCase() + t.slice(1)}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="px-5 py-4 border-t border-zinc-200 dark:border-zinc-800">
          <button
            onClick={handleSave}
            disabled={saving}
            className="w-full flex items-center justify-center gap-2 px-4 py-2
                       rounded-lg bg-violet-600 text-white text-sm font-medium
                       hover:bg-violet-700 disabled:opacity-50 transition-colors"
          >
            {saving ? (
              <Loader2 className="w-4 h-4 animate-spin" />
            ) : (
              <Save className="w-4 h-4" />
            )}
            Save Settings
          </button>
        </div>
      </div>
    </div>
  );
}
