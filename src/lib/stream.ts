// Real-time streaming bindings for chat via Tauri events.
//
// The Rust backend emits `inference://token` events as tokens arrive and
// `inference://done` when generation finishes/cancels. This module wraps those
// subscriptions so React components can await a full streamed response.

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { chatSend, chatStop } from "./api";

export interface StreamCallbacks {
  /** Called on every token delta — receives the full accumulated text. */
  onToken?: (text: string, tokens: number) => void;
  /** Called when generation finishes (success or error/cancel). */
  onDone?: (info: {
    finished: boolean;
    cancelled: boolean;
    error?: string | null;
    usage?: string | null;
  }) => void;
  /** Called once when generation errors (before onDone). */
  onError?: (message: string) => void;
}

export interface StreamHandle {
  cancel: () => Promise<void>;
  done: Promise<void>;
}

/**
 * Send a message and stream the assistant reply.
 *
 * The returned handle exposes `done` (resolves when streaming finishes) and
 * `cancel()` (user pressed Stop).
 */
export async function streamChat(
  opts: {
    conversationId: string;
    message: string;
    history?: { role: string; content: string }[];
    model?: string;
    temperature?: number;
    topP?: number;
    systemPrompt?: string;
    providerId?: string;
  },
  cbs: StreamCallbacks = {}
): Promise<StreamHandle> {
  let unlistenToken: UnlistenFn | null = null;
  let unlistenDone: UnlistenFn | null = null;
  let settled = false;

  const done = new Promise<void>((resolve) => {
    (async () => {
      const [unToken, unDone] = await Promise.all([
        listen<{ conversationId: string; text: string; tokens: number }>(
          "inference://token",
          (event) => {
            if (event.payload.conversationId !== opts.conversationId) return;
            cbs.onToken?.(event.payload.text, event.payload.tokens);
          }
        ),
        listen<{
          conversationId: string;
          finished: boolean;
          cancelled: boolean;
          error?: string | null;
          usage?: string | null;
        }>("inference://done", (event) => {
          if (event.payload.conversationId !== opts.conversationId) return;
          if (event.payload.error) cbs.onError?.(event.payload.error);
          cbs.onDone?.(event.payload);
        }),
      ]);
      unlistenToken = unToken;
      unlistenDone = unDone;

      // Trigger the backend generation.
      try {
        await chatSend({
          conversationId: opts.conversationId,
          message: opts.message,
          history: opts.history,
          model: opts.model,
          temperature: opts.temperature,
          topP: opts.topP,
          systemPrompt: opts.systemPrompt,
          providerId: opts.providerId,
        });
      } catch (e) {
        if (!settled) {
          settled = true;
          cbs.onError?.(String(e));
        }
        cleanup();
        resolve();
        return;
      }

      // Wait for the "done" event. Keep listeners alive for the whole stream.
      await waitForDone(opts.conversationId);
      cleanup();
      resolve();
    })();
  });

  function cleanup() {
    unlistenToken?.();
    unlistenDone?.();
  }

  const cancel = async () => {
    try {
      await chatStop();
    } catch {
      // ignore
    }
  };

  return { cancel, done };
}

/** Resolve when the backend emits `inference://done` for this conversation. */
function waitForDone(conversationId: string): Promise<void> {
  return new Promise((resolve) => {
    const unlisten = listen<{ conversationId: string }>("inference://done", (event) => {
      if (event.payload.conversationId !== conversationId) return;
      unlisten.then((fn) => fn());
      resolve();
    });
  });
}