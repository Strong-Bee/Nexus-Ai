// Zustand store tracking model downloads (live progress from Tauri events).
import { create } from "zustand";

export type DownloadStatus = "downloading" | "done" | "error";

export interface DownloadItem {
  id: string;
  filename: string;
  downloaded: number;
  total: number;
  percent: number;
  part: number;
  parts: number;
  status: DownloadStatus;
  path?: string | null;
  sizeBytes?: number | null;
  error?: string | null;
}

interface DownloadState {
  items: Record<string, DownloadItem>;
  order: string[];
  applyProgress: (p: {
    id: string;
    filename: string;
    downloaded: number;
    total: number;
    percent: number;
    part: number;
    parts: number;
  }) => void;
  applyDone: (p: {
    id: string;
    filename: string;
    path: string;
    sizeBytes: number;
  }) => void;
  applyError: (p: { id: string; error: string }) => void;
  register: (id: string, filename: string) => void;
  remove: (id: string) => void;
  clearFinished: () => void;
}

export const useDownloadStore = create<DownloadState>((set) => ({
  items: {},
  order: [],

  register: (id, filename) =>
    set((s) => ({
      items: {
        ...s.items,
        [id]: {
          id,
          filename,
          downloaded: 0,
          total: 0,
          percent: 0,
          part: 1,
          parts: 1,
          status: "downloading",
        },
      },
      order: s.order.includes(id) ? s.order : [id, ...s.order],
    })),

  applyProgress: (p) =>
    set((s) => {
      const prev = s.items[p.id];
      const item: DownloadItem = {
        ...(prev ?? { status: "downloading" }),
        id: p.id,
        filename: p.filename,
        downloaded: p.downloaded,
        total: p.total,
        percent: p.percent,
        part: p.part,
        parts: p.parts,
        status: "downloading",
      };
      return {
        items: { ...s.items, [p.id]: item },
        order: s.order.includes(p.id) ? s.order : [p.id, ...s.order],
      };
    }),

  applyDone: (p) =>
    set((s) => {
      const prev = s.items[p.id];
      const item: DownloadItem = {
        ...(prev ?? {
          id: p.id,
          downloaded: 0,
          total: 0,
          percent: 100,
          part: 1,
          parts: 1,
        }),
        id: p.id,
        filename: p.filename,
        downloaded: p.sizeBytes,
        total: p.sizeBytes,
        percent: 100,
        status: "done",
        path: p.path,
        sizeBytes: p.sizeBytes,
      };
      return { items: { ...s.items, [p.id]: item } };
    }),

  applyError: (p) =>
    set((s) => {
      const prev = s.items[p.id];
      if (!prev) {
        return {
          items: {
            ...s.items,
            [p.id]: {
              id: p.id,
              filename: "download",
              downloaded: 0,
              total: 0,
              percent: 0,
              part: 1,
              parts: 1,
              status: "error",
              error: p.error,
            },
          },
          order: [p.id, ...s.order],
        };
      }
      return {
        items: {
          ...s.items,
          [p.id]: { ...prev, status: "error", error: p.error },
        },
      };
    }),

  remove: (id) =>
    set((s) => {
      const items = { ...s.items };
      delete items[id];
      return { items, order: s.order.filter((x) => x !== id) };
    }),

  clearFinished: () =>
    set((s) => {
      const items: Record<string, DownloadItem> = {};
      const order: string[] = [];
      for (const id of s.order) {
        const it = s.items[id];
        if (it && it.status === "downloading") {
          items[id] = it;
          order.push(id);
        }
      }
      return { items, order };
    }),
}));