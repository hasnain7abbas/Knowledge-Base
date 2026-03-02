import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Plus,
  MessageSquare,
  Trash2,
  Settings,
  FileBox,
  ChevronDown,
  ChevronRight,
} from "lucide-react";
import { useChatStore } from "../stores/chatStore";
import { DropZone } from "./DropZone";

interface Props {
  onOpenSettings: () => void;
  onOpenDocs: () => void;
}

export function Sidebar({ onOpenSettings, onOpenDocs }: Props) {
  const {
    conversations,
    activeConversationId,
    setActive,
    addConversation,
    removeConversation,
    setConversations,
  } = useChatStore();

  const [showIngest, setShowIngest] = useState(true);
  const [indexStats, setIndexStats] = useState({ documents: 0, chunks: 0 });

  // Load conversations from DB on mount
  useEffect(() => {
    loadConversations();
    loadStats();
  }, []);

  const loadConversations = async () => {
    try {
      const convs = await invoke<
        { id: string; title: string; created_at: number; updated_at: number }[]
      >("get_conversations");
      setConversations(
        convs.map((c) => ({
          ...c,
          messages: [],
        }))
      );
    } catch (err) {
      console.error("Failed to load conversations:", err);
    }
  };

  const loadStats = async () => {
    try {
      const stats = await invoke<{ documents: number; chunks: number }>(
        "get_index_stats"
      );
      setIndexStats(stats);
    } catch (err) {
      console.error("Failed to load stats:", err);
    }
  };

  const handleNewChat = async () => {
    try {
      const id = await invoke<string>("create_conversation", {
        title: "New Chat",
      });
      const now = Date.now();
      addConversation({
        id,
        title: "New Chat",
        messages: [],
        created_at: now,
        updated_at: now,
      });
    } catch (err) {
      console.error("Failed to create conversation:", err);
    }
  };

  const handleDelete = async (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      await invoke("delete_conv", { id });
      removeConversation(id);
    } catch (err) {
      console.error("Failed to delete conversation:", err);
    }
  };

  const handleSelectConversation = async (id: string) => {
    setActive(id);
    // Load messages for this conversation
    try {
      const messages = await invoke<
        {
          id: string;
          role: string;
          content: string;
          sources: string | null;
          timestamp: number;
        }[]
      >("get_messages", { conversationId: id });

      const store = useChatStore.getState();
      const conv = store.conversations.find((c) => c.id === id);
      if (conv && conv.messages.length === 0 && messages.length > 0) {
        for (const msg of messages) {
          store.addMessage(id, {
            id: msg.id,
            role: msg.role as "user" | "assistant",
            content: msg.content,
            sources: msg.sources ? JSON.parse(msg.sources) : undefined,
            timestamp: msg.timestamp,
          });
        }
      }
    } catch (err) {
      console.error("Failed to load messages:", err);
    }
  };

  return (
    <div className="w-64 h-full flex flex-col bg-zinc-50 dark:bg-zinc-950 border-r border-zinc-200 dark:border-zinc-800">
      {/* Header */}
      <div className="p-3 border-b border-zinc-200 dark:border-zinc-800">
        <button
          onClick={handleNewChat}
          className="w-full flex items-center justify-center gap-2 px-3 py-2
                     rounded-lg border border-zinc-300 dark:border-zinc-700
                     hover:bg-zinc-200 dark:hover:bg-zinc-800
                     transition-colors text-sm"
        >
          <Plus className="w-4 h-4" />
          New Chat
        </button>
      </div>

      {/* Ingest section */}
      <div className="border-b border-zinc-200 dark:border-zinc-800">
        <button
          onClick={() => setShowIngest(!showIngest)}
          className="w-full flex items-center gap-2 px-3 py-2 text-xs font-medium
                     text-zinc-500 dark:text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
        >
          {showIngest ? (
            <ChevronDown className="w-3.5 h-3.5" />
          ) : (
            <ChevronRight className="w-3.5 h-3.5" />
          )}
          Add Documents
        </button>
        {showIngest && <DropZone />}
      </div>

      {/* Stats */}
      <div className="px-3 py-2 text-xs text-zinc-500 flex items-center gap-3 border-b border-zinc-200 dark:border-zinc-800">
        <span>{indexStats.documents} docs</span>
        <span>{indexStats.chunks} chunks</span>
      </div>

      {/* Conversations list */}
      <div className="flex-1 overflow-y-auto py-2">
        {conversations.map((conv) => (
          <div
            key={conv.id}
            onClick={() => handleSelectConversation(conv.id)}
            className={`group flex items-center gap-2 px-3 py-2 mx-1 rounded-lg cursor-pointer text-sm
                        transition-colors ${
                          conv.id === activeConversationId
                            ? "bg-zinc-200 dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100"
                            : "text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/50 hover:text-zinc-900 dark:hover:text-zinc-200"
                        }`}
          >
            <MessageSquare className="w-4 h-4 shrink-0" />
            <span className="flex-1 truncate">{conv.title}</span>
            <button
              onClick={(e) => handleDelete(conv.id, e)}
              className="opacity-0 group-hover:opacity-100 p-1 hover:text-red-500 dark:hover:text-red-400 transition-all"
            >
              <Trash2 className="w-3.5 h-3.5" />
            </button>
          </div>
        ))}
      </div>

      {/* Bottom actions */}
      <div className="p-2 border-t border-zinc-200 dark:border-zinc-800 flex gap-1">
        <button
          onClick={onOpenDocs}
          className="flex-1 flex items-center justify-center gap-1.5 px-2 py-2
                     rounded-lg hover:bg-zinc-200 dark:hover:bg-zinc-800 transition-colors
                     text-xs text-zinc-500 dark:text-zinc-400"
        >
          <FileBox className="w-3.5 h-3.5" />
          Documents
        </button>
        <button
          onClick={onOpenSettings}
          className="flex-1 flex items-center justify-center gap-1.5 px-2 py-2
                     rounded-lg hover:bg-zinc-200 dark:hover:bg-zinc-800 transition-colors
                     text-xs text-zinc-500 dark:text-zinc-400"
        >
          <Settings className="w-3.5 h-3.5" />
          Settings
        </button>
      </div>
    </div>
  );
}
