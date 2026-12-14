// Zustand store for providers (list + chat selection).
import { create } from "zustand";
import type { ProviderRow } from "../lib/api";

interface ProviderState {
  providers: ProviderRow[];
  loading: boolean;
  /** Provider selected for chat. null = auto (default/local). */
  selectedProviderId: string | null;

  setProviders: (items: ProviderRow[]) => void;
  setLoading: (v: boolean) => void;
  select: (id: string | null) => void;
  selectedProvider: () => ProviderRow | null;
  defaultProvider: () => ProviderRow | null;
}

export const useProviderStore = create<ProviderState>((set, get) => ({
  providers: [],
  loading: false,
  selectedProviderId: null,

  setProviders: (items) => set({ providers: items }),
  setLoading: (v) => set({ loading: v }),
  select: (id) => set({ selectedProviderId: id }),
  selectedProvider: () => {
    const { providers, selectedProviderId } = get();
    if (!selectedProviderId) return null;
    return providers.find((p) => p.id === selectedProviderId) ?? null;
  },
  defaultProvider: () => get().providers.find((p) => p.is_default === 1 && p.enabled === 1) ?? null,
}));