// Main chat area: message list + composer, with real inference streaming.
import { useEffect, useRef, useState } from "react";

import { invoke } from "@tauri-apps/api/core";
import type { Message } from "../types";
import { useAppStore } from "../stores/appStore";
import { MessageBubble } from "./MessageBubble";
import { Composer } from "./Composer";
import {
  inferenceStatus,
  inferenceServerStart,
  runAgent,
  loadModel,
  updateMessage,
  deleteMessage,
} from "../lib/api";
import { streamChat, type StreamHandle } from "../lib/stream";
import { listen } from "@tauri-apps/api/event";
import { useAgentStore } from "../stores/agentStore";
import { useProviderStore } from "../stores/providerStore";
import { useModelStore } from "../stores/modelStore";

function makeMessage(
  partial: Partial<Message> & Pick<Message, "conversation_id" | "role" | "content">
): Message {
  return {
    id: partial.id ?? crypto.randomUUID(),
    conversation_id: partial.conversation_id,
    role: partial.role,
    content: partial.content,
    tool_calls: partial.tool_calls ?? null,
    tool_call_id: partial.tool_call_id ?? null,
    usage: partial.usage ?? null,
    error: partial.error ?? null,
    model: partial.model ?? null,
    provider: partial.provider ?? null,
    created_at: partial.created_at ?? new Date().toISOString(),
  };
}

/** True when the managed llama-server is running (status object with `running`). */
function serverRunning(status: unknown): boolean {
  if (!status || typeof status !== "object") return false;
  if ("running" in status) return Boolean((status as { running: boolean }).running);
  if ("status" in status) {
    const s = (status as { status: unknown }).status;
    return s === "running" || s === "Running";
  }
  return false;
}

export function ChatView() {
  const { currentConversationId, setCurrentConversation, setIsGenerating: setGlobalGenerating } =
    useAppStore();
  const [messages, setMessages] = useState<Message[]>([]);
  const [streamingContent, setStreamingContent] = useState("");
  const [isGenerating, setIsGenerating] = useState(false);
  const bottomRef = useRef<HTMLDivElement>(null);
  const handleRef = useRef<StreamHandle | null>(null);
  const streamedRef = useRef("");

  // Load messages when conversation changes.
  useEffect(() => {
    if (!currentConversationId) {
      setMessages([]);
      return;
    }
    invoke<Message[]>("list_messages", { conversationId: currentConversationId })
      .then(setMessages)
      .catch((e) => console.error("failed to load messages", e));
  }, [currentConversationId]);

  // Auto scroll to bottom.
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages, streamingContent]);

  // Reset streaming state on conversation switch.
  useEffect(() => {
    setIsGenerating(false);
    setStreamingContent("");
  }, [currentConversationId]);

  const persistMessage = (m: Message) => {
    invoke("create_message", {
      payload: {
        id: m.id,
        conversationId: m.conversation_id,
        role: m.role,
        content: m.content,
        model: m.model ?? undefined,
        provider: m.provider ?? undefined,
        error: m.error ?? undefined,
      },
    }).catch((e) => console.error("failed to persist message", e));
  };

  const ensureConversation = async () => {
    if (currentConversationId) return currentConversationId;
    try {
      const created = await invoke<{ id: string; title: string }>("create_conversation", {
        title: "New conversation",
        agentMode: "chat",
      });
      setCurrentConversation(created.id);
      return created.id;
    } catch (e) {
      console.error("failed to create conversation", e);
      return null;
    }
  };

  /** Fallback streaming used when no inference server is running. */
  const startMockStream = (conversationId: string, content: string) => {
    const full = `Hello from **NEXUS AI Desktop** (SQLite persistence working).

You said:

> ${content}

No local inference server is running yet. Go to **Models** to import a GGUF model and start the server, then this reply will come from real streaming inference.`;
    let i = 0;
    setIsGenerating(true);
    setGlobalGenerating(true);
    setStreamingContent("");
    const timer = setInterval(() => {
      i += 1;
      if (i >= full.length) {
        clearInterval(timer);
        const assistant = makeMessage({
          conversation_id: conversationId,
          role: "assistant",
          content: full,
          model: "mock",
          provider: "mock",
        });
        setMessages((prev) => [...prev, assistant]);
        setStreamingContent("");
        setIsGenerating(false);
        setGlobalGenerating(false);
        persistMessage(assistant);
        return;
      }
      setStreamingContent(full.slice(0, i));
    }, 10);
  };

  /** Real streaming against the local inference server. */
  const startRealStream = async (
    conversationId: string,
    content: string,
    history: { role: string; content: string }[],
    systemPrompt?: string,
    providerId?: string,
    model?: string
  ) => {
    setIsGenerating(true);
    setGlobalGenerating(true);
    setStreamingContent("");
    streamedRef.current = "";
    const handle = await streamChat(
      {
        conversationId,
        message: content,
        history,
        systemPrompt,
        providerId,
        model,
      },
      {
        onToken: (text) => {
          streamedRef.current = text;
          setStreamingContent(text);
        },
        onError: (err) => {
          console.error("[nexus-ai] stream error:", err);
          setStreamingContent((prev) =>
            prev || `⚠️ Inference error: ${err}`
          );
        },
        onDone: (info) => {
          const finalText = info.error
            ? `⚠️ Inference error: ${info.error}`
            : streamedRef.current;
          // The backend persists the assistant message; mirror it locally so the
          // reply stays visible after the streaming buffer is cleared.
          if (finalText) {
            const assistant = makeMessage({
              id: info.messageId,
              conversation_id: conversationId,
              role: "assistant",
              content: finalText,
              model: "local",
              provider: "local",
              error: info.error ?? null,
            });
            setMessages((prev) => [...prev, assistant]);
          }
          setStreamingContent("");
          streamedRef.current = "";
          setIsGenerating(false);
          setGlobalGenerating(false);
          handleRef.current = null;
        },
      }
    );
    handleRef.current = handle;
    await handle.done;
  };

  /** Run the agent execution engine (tool-calling loop) for autonomous/mcp modes. */
  const startAgentRun = async (
    conversationId: string,
    content: string,
    agentId: string,
    providerId?: string,
    model?: string
  ) => {
    setIsGenerating(true);
    setGlobalGenerating(true);
    setStreamingContent("🤖 Agent working…");

    const cleanup: Array<() => void> = [];
    const unStep = await listen<{ conversationId: string; tool: string; arguments: unknown }>(
      "agent://step",
      (e) => {
        if (e.payload.conversationId !== conversationId) return;
        setStreamingContent(
          (prev) => `${prev}\n\n🔧 ${e.payload.tool}(${JSON.stringify(e.payload.arguments)})`
        );
      }
    );
    cleanup.push(unStep);
    const unDone = await listen<{ conversationId: string; content: string }>(
      "agent://done",
      (e) => {
        if (e.payload.conversationId !== conversationId) return;
        const assistant = makeMessage({
          conversation_id: conversationId,
          role: "assistant",
          content: e.payload.content,
          model: "agent",
          provider: "agent",
        });
        setMessages((prev) => [...prev, assistant]);
        setStreamingContent("");
        setIsGenerating(false);
        setGlobalGenerating(false);
        cleanup.forEach((f) => f());
      }
    );
    cleanup.push(unDone);
    const unErr = await listen<{ conversationId: string; error: string }>(
      "agent://error",
      (e) => {
        if (e.payload.conversationId !== conversationId) return;
        setStreamingContent(`⚠️ ${e.payload.error}`);
        setIsGenerating(false);
        setGlobalGenerating(false);
        cleanup.forEach((f) => f());
      }
    );
    cleanup.push(unErr);

    try {
      await runAgent({ conversationId, message: content, agentId, providerId, model });
    } catch (e) {
      setStreamingContent(`⚠️ ${String(e)}`);
      setIsGenerating(false);
      setGlobalGenerating(false);
      cleanup.forEach((f) => f());
    }
  };

  const sendMessage = async (content: string) => {
    const conversationId = await ensureConversation();
    if (!conversationId) return;

    const userMessage = makeMessage({
      conversation_id: conversationId,
      role: "user",
      content,
    });
    setMessages((prev) => [...prev, userMessage]);
    persistMessage(userMessage);

    // Decide real vs. mock based on provider/server availability.
    let live = false;
    try {
      const status = await inferenceStatus();
      live = serverRunning(status.server);
    } catch {
      live = false;
    }

    const provider =
      useProviderStore.getState().selectedProvider() ??
      useProviderStore.getState().defaultProvider();
    const selectedModel = useModelStore.getState().chatModel();

    // Cloud providers always stream directly; local providers need a running server.
    const isLocalProvider = !provider || provider.kind === "local";
    if (!isLocalProvider) live = true;

    if (isLocalProvider && selectedModel) {
      // Make sure the server is running *this* model (switches if needed;
      // a no-op when it is already loaded).
      try {
        await loadModel({ modelId: selectedModel.id });
        live = true;
      } catch (e) {
        const msg = `Could not load model "${selectedModel.displayName || selectedModel.name}": ${String(e)}`;
        setMessages((prev) => [
          ...prev,
          makeMessage({
            conversation_id: conversationId,
            role: "assistant",
            content: "",
            error: msg,
          }),
        ]);
        return;
      }
    } else if (
      isLocalProvider &&
      !live &&
      useModelStore.getState().imported.length > 0
    ) {
      // "Auto": start the remembered/default model instead of falling back to mock.
      try {
        await inferenceServerStart();
        live = true;
      } catch (e) {
        console.warn("[nexus-ai] auto-start server failed:", e);
      }
    }

    const selectedAgent = useAgentStore.getState().selectedAgent();
    // Autonomous / MCP agents use the execution engine (tool-calling loop).
    if (selectedAgent && (selectedAgent.mode === "autonomous" || selectedAgent.mode === "mcp")) {
      await startAgentRun(
        conversationId,
        content,
        selectedAgent.id,
        provider?.id,
        selectedModel?.name
      );
      return;
    }

    if (live) {
      const history = messages
        .filter((m) => m.role === "user" || m.role === "assistant")
        .map((m) => ({ role: m.role, content: m.content }));
      await startRealStream(
        conversationId,
        content,
        history,
        selectedAgent?.system_prompt ?? undefined,
        provider?.id,
        selectedModel?.name
      );
    } else {
      startMockStream(conversationId, content);
    }
  };

  const stopGeneration = () => {
    handleRef.current?.cancel();
    handleRef.current = null;
    setIsGenerating(false);
    setGlobalGenerating(false);
    setStreamingContent("");
  };

  /** Persist an edited message and refresh it locally. */
  const editMessage = async (id: string, content: string) => {
    await updateMessage(id, content);
    setMessages((prev) => prev.map((m) => (m.id === id ? { ...m, content } : m)));
  };

  /** Delete a message (with confirmation) from the DB and the view. */
  const removeMessage = async (m: Message) => {
    if (!window.confirm("Delete this message? This cannot be undone.")) return;
    try {
      await deleteMessage(m.id);
      setMessages((prev) => prev.filter((x) => x.id !== m.id));
    } catch (e) {
      console.error("failed to delete message", e);
    }
  };

  if (!messages.length && !streamingContent) {
    return (
      <main className="flex h-full flex-1 flex-col overflow-hidden">
        <div className="flex-1 overflow-y-auto">
          <EmptyHero />
        </div>
        <Composer
          onSend={sendMessage}
          onStop={stopGeneration}
          isGenerating={isGenerating}
        />
      </main>
    );
  }

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <div className="flex-1 overflow-y-auto px-4 pt-6">
        <div className="mx-auto max-w-3xl pb-2">
          {messages.map((m) => (
            <MessageBubble
              key={m.id}
              message={m}
              onEdit={editMessage}
              onDelete={removeMessage}
            />
          ))}
          {streamingContent && (
            <MessageBubble
              message={makeMessage({
                id: "__streaming__",
                conversation_id: currentConversationId ?? "",
                role: "assistant",
                content: streamingContent,
              })}
              isStreaming
            />
          )}
          <div ref={bottomRef} />
        </div>
      </div>

      <Composer
        onSend={sendMessage}
        onStop={stopGeneration}
        isGenerating={isGenerating}
      />
    </main>
  );
}

function EmptyHero() {
  return (
    <div className="flex min-h-full flex-col items-center justify-center px-6 py-10">
      <div className="w-full max-w-2xl">
        <div className="mb-8 flex flex-col items-center gap-3 text-center">
          <img
            src="/nexus-ai-logo.svg"
            alt="NEXUS AI Desktop"
            className="h-20 w-20 select-none drop-shadow-[0_0_16px_rgba(60,140,255,0.35)]"
            draggable={false}
          />
          <h1 className="text-2xl font-semibold tracking-tight">NEXUS AI Desktop</h1>
          <p className="text-sm text-muted-foreground">
            Local-first AI assistant. Pick a model below, then start chatting.
          </p>
        </div>

        <div className="mb-4 rounded-2xl border border-border bg-surface p-5 text-center">
          <p className="text-sm text-muted-foreground">
            Type your first message below — use the <span className="text-foreground">Model</span>{" "}
            menu in the composer to choose which AI model answers.
          </p>
        </div>

        <div className="mt-4 grid grid-cols-3 gap-3 text-center">
          {[
            { title: "Local Models", desc: "llama.cpp / GGUF" },
            { title: "MCP Protocol", desc: "STDIO + HTTP" },
            { title: "Agent Modes", desc: "6 execution modes" },
          ].map((f) => (
            <div key={f.title} className="rounded-xl border border-border bg-surface/50 px-3 py-3">
              <p className="text-xs font-medium text-foreground">{f.title}</p>
              <p className="mt-0.5 text-[11px] text-muted-foreground">{f.desc}</p>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}