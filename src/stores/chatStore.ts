import { create } from "zustand";

export interface Source {
  id: string;
  text: string;
  filename: string;
  chunk_index: number;
  score: number;
}

export interface Message {
  id: string;
  role: "user" | "assistant";
  content: string;
  sources?: Source[];
  timestamp: number;
}

export interface Conversation {
  id: string;
  title: string;
  messages: Message[];
  created_at: number;
  updated_at: number;
}

interface ChatState {
  conversations: Conversation[];
  activeConversationId: string | null;
  isStreaming: boolean;

  setConversations: (convs: Conversation[]) => void;
  addConversation: (conv: Conversation) => void;
  setActive: (id: string | null) => void;
  removeConversation: (id: string) => void;
  addMessage: (conversationId: string, msg: Message) => void;
  appendToLastMessage: (conversationId: string, token: string) => void;
  setSourcesOnLastMessage: (conversationId: string, sources: Source[]) => void;
  setStreaming: (val: boolean) => void;
  getActiveConversation: () => Conversation | undefined;
}

export const useChatStore = create<ChatState>((set, get) => ({
  conversations: [],
  activeConversationId: null,
  isStreaming: false,

  setConversations: (convs) => set({ conversations: convs }),

  addConversation: (conv) =>
    set((s) => ({
      conversations: [conv, ...s.conversations],
      activeConversationId: conv.id,
    })),

  setActive: (id) => set({ activeConversationId: id }),

  removeConversation: (id) =>
    set((s) => {
      const filtered = s.conversations.filter((c) => c.id !== id);
      return {
        conversations: filtered,
        activeConversationId:
          s.activeConversationId === id
            ? filtered[0]?.id ?? null
            : s.activeConversationId,
      };
    }),

  addMessage: (conversationId, msg) =>
    set((s) => ({
      conversations: s.conversations.map((c) =>
        c.id === conversationId
          ? {
              ...c,
              messages: [...c.messages, msg],
              title:
                c.messages.length === 0 && msg.role === "user"
                  ? msg.content.slice(0, 50)
                  : c.title,
            }
          : c
      ),
    })),

  appendToLastMessage: (conversationId, token) =>
    set((s) => ({
      conversations: s.conversations.map((c) => {
        if (c.id !== conversationId) return c;
        const msgs = [...c.messages];
        const last = msgs[msgs.length - 1];
        if (last?.role === "assistant") {
          msgs[msgs.length - 1] = { ...last, content: last.content + token };
        }
        return { ...c, messages: msgs };
      }),
    })),

  setSourcesOnLastMessage: (conversationId, sources) =>
    set((s) => ({
      conversations: s.conversations.map((c) => {
        if (c.id !== conversationId) return c;
        const msgs = [...c.messages];
        const last = msgs[msgs.length - 1];
        if (last?.role === "assistant") {
          msgs[msgs.length - 1] = { ...last, sources };
        }
        return { ...c, messages: msgs };
      }),
    })),

  setStreaming: (val) => set({ isStreaming: val }),

  getActiveConversation: () => {
    const s = get();
    return s.conversations.find((c) => c.id === s.activeConversationId);
  },
}));
