import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import rehypeHighlight from "rehype-highlight";
import { FileText, User, Bot } from "lucide-react";
import type { Source } from "../stores/chatStore";

interface Props {
  role: "user" | "assistant";
  content: string;
  sources?: Source[];
}

export function ChatMessage({ role, content, sources }: Props) {
  return (
    <div
      className={`flex gap-3 py-3 ${role === "user" ? "justify-end" : "justify-start"}`}
    >
      {role === "assistant" && (
        <div className="w-7 h-7 rounded-full bg-violet-600 flex items-center justify-center shrink-0 mt-1">
          <Bot className="w-4 h-4 text-white" />
        </div>
      )}

      <div
        className={`max-w-[80%] rounded-2xl px-4 py-3 ${
          role === "user"
            ? "bg-blue-600 text-white"
            : "bg-zinc-100 dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100"
        }`}
      >
        {content ? (
          <div className="prose prose-sm dark:prose-invert max-w-none prose-pre:bg-zinc-800 dark:prose-pre:bg-zinc-900 prose-pre:text-zinc-100 prose-code:text-violet-600 dark:prose-code:text-violet-400">
            <ReactMarkdown
              remarkPlugins={[remarkGfm]}
              rehypePlugins={[rehypeHighlight]}
            >
              {content}
            </ReactMarkdown>
          </div>
        ) : (
          <div className="flex gap-1">
            <span className="w-2 h-2 bg-zinc-400 rounded-full animate-bounce" />
            <span className="w-2 h-2 bg-zinc-400 rounded-full animate-bounce [animation-delay:150ms]" />
            <span className="w-2 h-2 bg-zinc-400 rounded-full animate-bounce [animation-delay:300ms]" />
          </div>
        )}

        {sources && sources.length > 0 && (
          <div className="mt-3 pt-3 border-t border-zinc-200 dark:border-zinc-700">
            <p className="text-xs font-medium text-zinc-500 mb-2">Sources:</p>
            <div className="space-y-1">
              {sources.map((s, i) => (
                <details key={i} className="text-xs">
                  <summary className="cursor-pointer flex items-center gap-1 text-zinc-500 hover:text-zinc-700 dark:hover:text-zinc-300 transition-colors">
                    <FileText className="w-3 h-3" />
                    <span>{s.filename}</span>
                    <span className="text-zinc-400 ml-1">
                      ({(s.score * 100).toFixed(0)}% match)
                    </span>
                  </summary>
                  <p className="mt-1 pl-4 text-zinc-500 dark:text-zinc-400 line-clamp-4 whitespace-pre-wrap">
                    {s.text}
                  </p>
                </details>
              ))}
            </div>
          </div>
        )}
      </div>

      {role === "user" && (
        <div className="w-7 h-7 rounded-full bg-blue-600 flex items-center justify-center shrink-0 mt-1">
          <User className="w-4 h-4 text-white" />
        </div>
      )}
    </div>
  );
}
