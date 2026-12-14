// Zustand store for conversations (client-side cache of the DB rows).

import { create } from "zustand";
import type { Conversation } from "../types";

interface ConversationState {
  conversations: Conversation[];
  loading: boolean;
  error: string | null;

  setConversations: (items: Conversation[]) => void;
  upsertConversation: (conv: Conversation) => void;
  removeConversation: (id: string) => void;
  setLoading: (v: boolean) => void;
  setError: (e: string | null) => void;
}

export const useConversationStore = create<ConversationState>((set) => ({
  conversations: [],
  loading: false,
  error: null,

  setConversations: (items) => set({ conversations: items }),
  upsertConversation: (conv) =>
    set((s) => {
      const exists = s.conversations.some((c) => c.id === conv.id);
      const list = exists
        ? s.conversations.map((c) => (c.id === conv.id ? conv : c))
        : [conv, ...s.conversations];
      return { conversations: list };
    }),
  removeConversation: (id) =>
    set((s) => ({ conversations: s.conversations.filter((c) => c.id !== id) })),
  setLoading: (v) => set({ loading: v }),
  setError: (e) => set({ error: e }),
}));