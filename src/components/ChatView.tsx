import { useState, useRef, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Send, Loader2, Database } from "lucide-react";
import { useChatStore } from "../stores/chatStore";
import { ChatMessage } from "./ChatMessage";
import type { Source } from "../stores/chatStore";

export function ChatView() {
  const [input, setInput] = useState("");
  const bottomRef = useRef<HTMLDivElement>(null);

  const {
    getActiveConversation,
    activeConversationId,
    addMessage,
    appendToLastMessage,
    setSourcesOnLastMessage,
    setStreaming,
    isStreaming,
    addConversation,
  } = useChatStore();

  const conversation = getActiveConversation();

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [conversation?.messages]);

  const handleSend = async () => {
    const question = input.trim();
    if (!question || isStreaming) return;

    let convId = activeConversationId;

    // Auto-create conversation if none active
    if (!convId) {
      try {
        const id = await invoke<string>("create_conversation", {
          title: question.slice(0, 50),
        });
        const now = Date.now();
        addConversation({
          id,
          title: question.slice(0, 50),
          messages: [],
          created_at: now,
          updated_at: now,
        });
        convId = id;
      } catch (err) {
        console.error("Failed to create conversation:", err);
        return;
      }
    }

    setInput("");

    // Add user message
    const userMsg = {
      id: crypto.randomUUID(),
      role: "user" as const,
      content: question,
      timestamp: Date.now(),
    };
    addMessage(convId, userMsg);

    // Save user message to DB
    invoke("save_message", {
      conversationId: convId,
      role: "user",
      content: question,
      sources: null,
    }).catch(console.error);

    // Add empty assistant message for streaming
    const assistantId = crypto.randomUUID();
    addMessage(convId, {
      id: assistantId,
      role: "assistant",
      content: "",
      timestamp: Date.now(),
    });

    setStreaming(true);

    let fullAnswer = "";
    const unlisten = await listen<{ token: string; done: boolean }>(
      "stream-chunk",
      (event) => {
        fullAnswer += event.payload.token;
        appendToLastMessage(convId!, event.payload.token);
        if (event.payload.done) {
          setStreaming(false);
          unlisten();
        }
      }
    );

    try {
      const result = await invoke<{ sources: Source[] }>("ask_question", {
        question,
        conversationId: convId,
      });

      if (result.sources?.length > 0) {
        setSourcesOnLastMessage(convId!, result.sources);
      }

      // Save assistant message to DB
      invoke("save_message", {
        conversationId: convId,
        role: "assistant",
        content: fullAnswer,
        sources: result.sources ? JSON.stringify(result.sources) : null,
      }).catch(console.error);
    } catch (err) {
      appendToLastMessage(convId!, `\n\nError: ${err}`);
      setStreaming(false);
      unlisten();
    }
  };

  return (
    <div className="flex flex-col h-full">
      {/* Messages area */}
      <div className="flex-1 overflow-y-auto px-4 py-4">
        {!conversation || conversation.messages.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-zinc-500">
            <Database className="w-12 h-12 mb-4 text-zinc-300 dark:text-zinc-600" />
            <h2 className="text-lg font-medium text-zinc-700 dark:text-zinc-300 mb-1">
              Knowledge Base
            </h2>
            <p className="text-sm text-center max-w-md text-zinc-500">
              Drop documents in the sidebar to index them, then ask questions
              about their content.
            </p>
          </div>
        ) : (
          conversation.messages.map((msg) => (
            <ChatMessage
              key={msg.id}
              role={msg.role}
              content={msg.content}
              sources={msg.sources}
            />
          ))
        )}
        <div ref={bottomRef} />
      </div>

      {/* Input */}
      <div className="border-t border-zinc-200 dark:border-zinc-800 p-4">
        <div className="flex gap-2 max-w-3xl mx-auto">
          <input
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !e.shiftKey) {
                e.preventDefault();
                handleSend();
              }
            }}
            placeholder="Ask about your documents..."
            className="flex-1 rounded-xl border border-zinc-300 dark:border-zinc-700
                       bg-white dark:bg-zinc-800 px-4 py-2.5 text-sm
                       focus:outline-none focus:ring-2 focus:ring-violet-500
                       placeholder:text-zinc-400"
            disabled={isStreaming}
          />
          <button
            onClick={handleSend}
            disabled={isStreaming || !input.trim()}
            className="rounded-xl bg-violet-600 text-white px-4 py-2.5
                       hover:bg-violet-700 disabled:opacity-50 transition-colors
                       focus:outline-none focus:ring-2 focus:ring-violet-500"
          >
            {isStreaming ? (
              <Loader2 className="w-4 h-4 animate-spin" />
            ) : (
              <Send className="w-4 h-4" />
            )}
          </button>
        </div>
      </div>
    </div>
  );
}
