// Zustand store for model library + inference server UI state.
import { create } from "zustand";
import type { ImportedModel } from "../lib/api";

export type LoadState = "idle" | "loading" | "loaded" | "error";

interface ModelStore {
  scanned: import("../lib/api").GgufEntry[];
  imported: ImportedModel[];
  loading: boolean;
  scanning: boolean;
  error: string | null;
  /** per-model load state keyed by model id */
  loadStates: Record<string, LoadState>;
  activeModelPath: string | null;
  serverStatus: unknown;
  /** model selected in the chat composer (downloaded/imported model id) */
  chatModelId: string | null;

  setScanned: (items: import("../lib/api").GgufEntry[]) => void;
  setImported: (items: ImportedModel[]) => void;
  setLoading: (v: boolean) => void;
  setScanning: (v: boolean) => void;
  setError: (e: string | null) => void;
  setLoadState: (id: string, s: LoadState) => void;
  setActiveModelPath: (path: string | null) => void;
  setServerStatus: (status: unknown) => void;
  setChatModel: (id: string | null) => void;
  chatModel: () => ImportedModel | null;
}

export const useModelStore = create<ModelStore>((set, get) => ({
  scanned: [],
  imported: [],
  loading: false,
  scanning: false,
  error: null,
  loadStates: {},
  activeModelPath: null,
  serverStatus: null,
  // Remember the chat model across restarts.
  chatModelId: (() => {
    try {
      return localStorage.getItem("nexus.chatModelId");
    } catch {
      return null;
    }
  })(),

  setScanned: (items) => set({ scanned: items }),
  setImported: (items) => set({ imported: items }),
  setLoading: (v) => set({ loading: v }),
  setScanning: (v) => set({ scanning: v }),
  setError: (e) => set({ error: e }),
  setLoadState: (id, s) =>
    set((state) => ({ loadStates: { ...state.loadStates, [id]: s } })),
  setActiveModelPath: (path) => set({ activeModelPath: path }),
  setServerStatus: (status) => set({ serverStatus: status }),
  setChatModel: (id) => {
    try {
      if (id) localStorage.setItem("nexus.chatModelId", id);
      else localStorage.removeItem("nexus.chatModelId");
    } catch {
      // Storage unavailable — keep the in-memory value only.
    }
    set({ chatModelId: id });
  },
  chatModel: () => {
    const { imported, chatModelId } = get();
    if (!chatModelId) return null;
    return imported.find((m) => m.id === chatModelId) ?? null;
  },
}));