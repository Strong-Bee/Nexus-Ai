// Zustand store for custom AI agents (list + chat selection).
import { create } from "zustand";
import type { Agent } from "../lib/api";

interface AgentState {
  agents: Agent[];
  loading: boolean;
  error: string | null;
  /** Agent currently selected as the "role" for new chat messages. */
  selectedAgentId: string | null;

  setAgents: (items: Agent[]) => void;
  setLoading: (v: boolean) => void;
  setError: (e: string | null) => void;
  select: (id: string | null) => void;
  selectedAgent: () => Agent | null;
}

export const useAgentStore = create<AgentState>((set, get) => ({
  agents: [],
  loading: false,
  error: null,
  selectedAgentId: null,

  setAgents: (items) => set({ agents: items }),
  setLoading: (v) => set({ loading: v }),
  setError: (e) => set({ error: e }),
  select: (id) => set({ selectedAgentId: id }),
  selectedAgent: () => {
    const { agents, selectedAgentId } = get();
    if (!selectedAgentId) return null;
    return agents.find((a) => a.id === selectedAgentId) ?? null;
  },
}));