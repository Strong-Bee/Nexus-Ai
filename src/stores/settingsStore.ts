// Zustand store for user settings: loads from SQLite, tracks edits, persists.
import { create } from "zustand";
import { getSettings, setSettings } from "../lib/api";

type SettingsMap = Record<string, string>;

interface SettingsState {
  values: SettingsMap;
  /** keys edited locally but not yet saved */
  dirty: Record<string, true>;
  loading: boolean;
  saving: boolean;
  error: string | null;
  loaded: boolean;

  load: (force?: boolean) => Promise<void>;
  get: (key: string, fallback?: string) => string;
  set: (key: string, value: string) => void;
  save: () => Promise<void>;
  reset: (key: string) => void;
}

export const useSettingsStore = create<SettingsState>((set, getState) => ({
  values: {},
  dirty: {},
  loading: false,
  saving: false,
  error: null,
  loaded: false,

  load: async (force = false) => {
    if (getState().loaded && !force) return;
    set({ loading: true, error: null });
    try {
      const values = await getSettings();
      set({ values, loading: false, loaded: true, dirty: {} });
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },

  get: (key, fallback = "") => {
    const v = getState().values[key];
    return v ?? fallback;
  },

  set: (key, value) => {
    set((s) => ({
      values: { ...s.values, [key]: value },
      dirty: { ...s.dirty, [key]: true },
    }));
    // Apply theme changes immediately for live preview.
    if (key === "app.theme") applyTheme(value);
  },

  save: async () => {
    const state = getState();
    const dirtyKeys = Object.keys(state.dirty);
    if (!dirtyKeys.length) return;
    set({ saving: true, error: null });
    try {
      const patch: SettingsMap = {};
      for (const k of dirtyKeys) patch[k] = state.values[k] ?? "";
      const updated = await setSettings(patch);
      set({ values: updated, saving: false, dirty: {} });
    } catch (e) {
      set({ saving: false, error: String(e) });
    }
  },

  reset: (key) => {
    set((s) => {
      const dirty = { ...s.dirty };
      delete dirty[key];
      return { dirty };
    });
  },
}));

/** Apply a theme value (`dark` | `light` | `system`) to the document. */
export function applyTheme(theme: string) {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  root.classList.remove("light");
  const effective =
    theme === "system"
      ? window.matchMedia("(prefers-color-scheme: light)").matches
        ? "light"
        : "dark"
      : theme;
  if (effective === "light") root.classList.add("light");
}