import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Trash2, FileText, X, RefreshCw } from "lucide-react";

interface DocRecord {
  id: string;
  filename: string;
  filepath: string;
  doc_type: string;
  chunk_count: number;
  indexed_at: number;
  file_size: number;
}

interface Props {
  onClose: () => void;
}

export function DocManager({ onClose }: Props) {
  const [docs, setDocs] = useState<DocRecord[]>([]);
  const [loading, setLoading] = useState(true);

  const loadDocs = async () => {
    setLoading(true);
    try {
      const result = await invoke<DocRecord[]>("list_indexed_documents");
      setDocs(result);
    } catch (err) {
      console.error("Failed to load documents:", err);
    }
    setLoading(false);
  };

  useEffect(() => {
    loadDocs();
  }, []);

  const handleDelete = async (id: string) => {
    try {
      await invoke("delete_document", { documentId: id });
      setDocs((d) => d.filter((doc) => doc.id !== id));
    } catch (err) {
      console.error("Failed to delete document:", err);
    }
  };

  const formatBytes = (bytes: number) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };

  const formatDate = (ts: number) => {
    return new Date(ts).toLocaleDateString(undefined, {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
      <div className="bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-700 rounded-xl w-full max-w-lg max-h-[80vh] flex flex-col shadow-2xl">
        <div className="flex items-center justify-between px-5 py-4 border-b border-zinc-200 dark:border-zinc-800">
          <h2 className="text-base font-semibold">Indexed Documents</h2>
          <div className="flex gap-2">
            <button
              onClick={loadDocs}
              className="p-1.5 rounded-lg hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
            >
              <RefreshCw className="w-4 h-4 text-zinc-500 dark:text-zinc-400" />
            </button>
            <button
              onClick={onClose}
              className="p-1.5 rounded-lg hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
            >
              <X className="w-4 h-4 text-zinc-500 dark:text-zinc-400" />
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto p-4">
          {loading ? (
            <p className="text-sm text-zinc-500 text-center py-8">Loading...</p>
          ) : docs.length === 0 ? (
            <p className="text-sm text-zinc-500 text-center py-8">
              No documents indexed yet.
            </p>
          ) : (
            <div className="space-y-2">
              {docs.map((doc) => (
                <div
                  key={doc.id}
                  className="flex items-center gap-3 p-3 rounded-lg bg-zinc-50 dark:bg-zinc-800/50 hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
                >
                  <FileText className="w-5 h-5 text-violet-500 dark:text-violet-400 shrink-0" />
                  <div className="flex-1 min-w-0">
                    <p className="text-sm font-medium truncate">{doc.filename}</p>
                    <p className="text-xs text-zinc-500">
                      {doc.chunk_count} chunks &middot; {formatBytes(doc.file_size)}{" "}
                      &middot; {doc.doc_type} &middot; {formatDate(doc.indexed_at)}
                    </p>
                  </div>
                  <button
                    onClick={() => handleDelete(doc.id)}
                    className="p-1.5 rounded-lg hover:bg-zinc-200 dark:hover:bg-zinc-700 hover:text-red-500 dark:hover:text-red-400 transition-colors text-zinc-500"
                  >
                    <Trash2 className="w-4 h-4" />
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="px-5 py-3 border-t border-zinc-200 dark:border-zinc-800 text-xs text-zinc-500">
          {docs.length} documents &middot;{" "}
          {docs.reduce((a, d) => a + d.chunk_count, 0)} total chunks
        </div>
      </div>
    </div>
  );
}
