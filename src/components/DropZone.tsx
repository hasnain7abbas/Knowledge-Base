import { useCallback, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Upload, Loader2, CheckCircle, AlertCircle, FolderOpen } from "lucide-react";

export function DropZone() {
  const [status, setStatus] = useState<string[]>([]);
  const [loading, setLoading] = useState(false);

  const handleIngest = useCallback(async (paths: string[]) => {
    setLoading(true);
    setStatus([]);
    try {
      const results = await invoke<string[]>("ingest_files", { paths });
      setStatus(results);
    } catch (err) {
      setStatus([`Error: ${err}`]);
    }
    setLoading(false);
  }, []);

  const handleSelectFiles = async () => {
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: "Documents",
          extensions: [
            "pdf", "md", "mdx", "txt", "log", "csv",
            "rs", "py", "ts", "tsx", "js", "jsx",
            "go", "java", "c", "h", "cpp", "hpp",
            "toml", "yaml", "yml", "json", "xml",
            "sh", "sql",
          ],
        },
      ],
    });
    if (selected) {
      const paths = Array.isArray(selected) ? selected : [selected];
      await handleIngest(paths);
    }
  };

  const handleSelectFolder = async () => {
    const selected = await open({
      directory: true,
      multiple: false,
    });
    if (selected) {
      await handleIngest([selected as string]);
    }
  };

  return (
    <div className="p-3">
      <div className="flex gap-2 mb-3">
        <button
          onClick={handleSelectFiles}
          disabled={loading}
          className="flex-1 flex items-center justify-center gap-1.5 px-3 py-2 text-xs
                     rounded-lg border border-zinc-300 dark:border-zinc-700
                     hover:bg-zinc-200 dark:hover:bg-zinc-800
                     transition-colors disabled:opacity-50"
        >
          <Upload className="w-3.5 h-3.5" />
          Files
        </button>
        <button
          onClick={handleSelectFolder}
          disabled={loading}
          className="flex-1 flex items-center justify-center gap-1.5 px-3 py-2 text-xs
                     rounded-lg border border-zinc-300 dark:border-zinc-700
                     hover:bg-zinc-200 dark:hover:bg-zinc-800
                     transition-colors disabled:opacity-50"
        >
          <FolderOpen className="w-3.5 h-3.5" />
          Folder
        </button>
      </div>

      {loading && (
        <div className="flex items-center gap-2 text-xs text-zinc-500 dark:text-zinc-400 py-2">
          <Loader2 className="w-3.5 h-3.5 animate-spin text-violet-500" />
          Indexing documents...
        </div>
      )}

      {status.length > 0 && (
        <div className="space-y-1 max-h-40 overflow-y-auto">
          {status.map((s, i) => (
            <div key={i} className="flex items-start gap-1.5 text-xs">
              {s.startsWith("Error") ? (
                <AlertCircle className="w-3 h-3 text-red-500 shrink-0 mt-0.5" />
              ) : (
                <CheckCircle className="w-3 h-3 text-green-500 shrink-0 mt-0.5" />
              )}
              <span className="text-zinc-600 dark:text-zinc-400 break-all">{s}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
