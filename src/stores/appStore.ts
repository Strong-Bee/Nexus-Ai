// Zustand store for application UI state.

import { create } from "zustand";

export type SidebarSection =
  | "chat"
  | "office"
  | "projects"
  | "files"
  | "mcp"
  | "models"
  | "providers"
  | "agents"
  | "monitor"
  | "settings";

type View =
  | "chat"
  | "office"
  | "settings"
  | "models"
  | "mcp"
  | "projects"
  | "files"
  | "providers"
  | "agents"
  | "monitor";

interface AppState {
  view: View;
  activeSidebar: SidebarSection;
  currentConversationId: string | null;
  isGenerating: boolean;
  sidebarCollapsed: boolean;

  setView: (view: View) => void;
  setActiveSidebar: (section: SidebarSection) => void;
  setCurrentConversation: (id: string | null) => void;
  setIsGenerating: (v: boolean) => void;
  toggleSidebar: () => void;
}

export const useAppStore = create<AppState>((set) => ({
  view: "chat",
  activeSidebar: "chat",
  currentConversationId: null,
  isGenerating: false,
  sidebarCollapsed: false,

  setView: (view) => set({ view, activeSidebar: view }),
  setActiveSidebar: (section) => set({ activeSidebar: section }),
  setCurrentConversation: (id) => set({ currentConversationId: id }),
  setIsGenerating: (v) => set({ isGenerating: v }),
  toggleSidebar: () => set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
}));