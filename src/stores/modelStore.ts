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

  setScanned: (items: import("../lib/api").GgufEntry[]) => void;
  setImported: (items: ImportedModel[]) => void;
  setLoading: (v: boolean) => void;
  setScanning: (v: boolean) => void;
  setError: (e: string | null) => void;
  setLoadState: (id: string, s: LoadState) => void;
  setActiveModelPath: (path: string | null) => void;
  setServerStatus: (status: unknown) => void;
}

export const useModelStore = create<ModelStore>((set) => ({
  scanned: [],
  imported: [],
  loading: false,
  scanning: false,
  error: null,
  loadStates: {},
  activeModelPath: null,
  serverStatus: null,

  setScanned: (items) => set({ scanned: items }),
  setImported: (items) => set({ imported: items }),
  setLoading: (v) => set({ loading: v }),
  setScanning: (v) => set({ scanning: v }),
  setError: (e) => set({ error: e }),
  setLoadState: (id, s) =>
    set((state) => ({ loadStates: { ...state.loadStates, [id]: s } })),
  setActiveModelPath: (path) => set({ activeModelPath: path }),
  setServerStatus: (status) => set({ serverStatus: status }),
}));