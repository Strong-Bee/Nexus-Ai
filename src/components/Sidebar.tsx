// Application sidebar: navigation, conversation history, and search.
import { useEffect, useMemo, useState } from "react";
import {
  Activity,
  Bot,
  Building2,
  FileText,
  FolderKanban,
  Globe,
  MessageSquare,
  MessageSquarePlus,
  Network,
  Pencil,
  Search,
  Settings,
  Sparkles,
  X,
} from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { useConversationStore } from "../stores/conversationStore";
import { invoke } from "@tauri-apps/api/core";
import { updateConversation } from "../lib/api";
import type { Conversation } from "../types";
import { cn, formatTime, truncate } from "../lib/utils";

const NAV_ITEMS = [
  { id: "chat", label: "Chat", icon: MessageSquare },
  { id: "office", label: "Virtual Office", icon: Building2 },
  { id: "projects", label: "Projects", icon: FolderKanban },
  { id: "files", label: "Files", icon: FileText },
  { id: "mcp", label: "MCP Servers", icon: Network },
  { id: "models", label: "Models", icon: Bot },
  { id: "providers", label: "Providers", icon: Globe },
  { id: "agents", label: "Agents", icon: Sparkles },
  { id: "monitor", label: "Monitor", icon: Activity },
] as const;

export function Sidebar() {
  const { activeSidebar, setActiveSidebar, setCurrentConversation, setView, currentConversationId } =
    useAppStore();
  const { conversations, upsertConversation, setConversations, removeConversation } =
    useConversationStore();
  const [query, setQuery] = useState("");
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [savingRename, setSavingRename] = useState(false);

  // Load conversations on mount and when switching to chat section.
  useEffect(() => {
    invoke<Conversation[]>("list_conversations", {})
      .then(setConversations)
      .catch(() => setConversations([]));
  }, [setConversations]);

  const filtered = useMemo(() => {
    if (!query.trim()) return conversations;
    const q = query.toLowerCase();
    return conversations.filter(
      (c) => c.title.toLowerCase().includes(q) || c.id.toLowerCase().includes(q)
    );
  }, [conversations, query]);

  const newChat = async () => {
    try {
      const created = await invoke<{ id: string; title: string }>("create_conversation", {
        title: "New conversation",
        agentMode: "chat",
      });
      const conv: Conversation = {
        id: created.id,
        title: created.title,
        project_id: null,
        agent_mode: "chat",
        provider_id: null,
        model_id: null,
        system_prompt: null,
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString(),
      };
      upsertConversation(conv);
      setCurrentConversation(conv.id);
      setView("chat");
      setActiveSidebar("chat");
    } catch (e) {
      console.error("failed to create conversation", e);
    }
  };

  const openConversation = (id: string) => {
    setCurrentConversation(id);
    setView("chat");
  };

  const deleteConversation = async (e: React.MouseEvent, id: string) => {
    e.stopPropagation();
    try {
      await invoke("delete_conversation", { id });
      removeConversation(id);
      if (currentConversationId === id) setCurrentConversation(null);
    } catch (err) {
      console.error("failed to delete conversation", err);
    }
  };

  const startRename = (e: React.MouseEvent, conv: Conversation) => {
    e.stopPropagation();
    setRenameValue(conv.title);
    setRenamingId(conv.id);
  };

  const commitRename = async (conv: Conversation) => {
    if (savingRename) return;
    const title = renameValue.trim();
    setRenamingId(null);
    if (!title || title === conv.title) return;
    setSavingRename(true);
    try {
      await updateConversation({ id: conv.id, title });
      upsertConversation({ ...conv, title, updated_at: new Date().toISOString() });
    } catch (err) {
      console.error("failed to rename conversation", err);
    } finally {
      setSavingRename(false);
    }
  };

  return (
    <aside className="flex h-full w-64 shrink-0 flex-col border-r border-border bg-sidebar">
      {/* Header / brand */}
      <div className="flex items-center gap-2.5 px-4 pb-3 pt-4">
        <img
          src="/nexus-ai-mark.svg"
          alt="NEXUS AI"
          className="h-9 w-9 shrink-0 select-none drop-shadow-[0_0_8px_rgba(60,140,255,0.35)]"
          draggable={false}
        />
        <div className="flex flex-col">
          <span className="text-sm font-semibold tracking-tight">
            NEXUS <span className="bg-gradient-to-r from-cyan-400 via-blue-500 to-fuchsia-500 bg-clip-text text-transparent">AI</span>
          </span>
          <span className="text-[10px] text-muted-foreground">Local-first assistant</span>
        </div>
      </div>

      {/* New chat */}
      <div className="px-3 pb-2">
        <button
          onClick={newChat}
          className="flex w-full items-center justify-center gap-2 rounded-lg border border-border bg-surface-2/60 py-2 text-sm text-foreground transition-colors hover:border-primary/40 hover:bg-primary/10 cursor-pointer"
        >
          <MessageSquarePlus size={16} />
          New conversation
        </button>
      </div>

      {/* Nav */}
      <nav className="flex flex-col gap-0.5 px-3 py-2">
        {NAV_ITEMS.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            onClick={() => {
              setActiveSidebar(id);
              setView(id === "chat" ? "chat" : (id as never));
            }}
            className={cn(
              "flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-sm transition-colors cursor-pointer",
              activeSidebar === id
                ? "bg-surface-2 text-foreground"
                : "text-muted-foreground hover:bg-sidebar-hover hover:text-foreground"
            )}
          >
            <Icon size={16} />
            {label}
          </button>
        ))}
      </nav>

      {/* Search + conversation list (only in chat section) */}
      {activeSidebar === "chat" && (
        <div className="mt-1 flex min-h-0 flex-1 flex-col">
          <div className="px-3 pb-2">
            <div className="flex items-center gap-2 rounded-md border border-border bg-surface px-2.5">
              <Search size={13} className="shrink-0 text-muted-foreground" />
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Search conversations..."
                className="h-8 w-full bg-transparent text-sm outline-none placeholder:text-muted"
              />
              {query && (
                <button
                  onClick={() => setQuery("")}
                  className="text-muted-foreground hover:text-foreground cursor-pointer"
                >
                  <X size={13} />
                </button>
              )}
            </div>
          </div>

          <div className="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
            {filtered.length === 0 ? (
              <p className="px-2.5 py-6 text-center text-xs text-muted-foreground">
                {query ? "No conversations found" : "No conversations yet. Start a new one!"}
              </p>
            ) : (
              filtered.map((conv) => (
                <div
                  key={conv.id}
                  onClick={() => openConversation(conv.id)}
                  className={cn(
                    "group mb-0.5 cursor-pointer rounded-md px-2.5 py-2 transition-colors",
                    currentConversationId === conv.id
                      ? "bg-primary/10"
                      : "hover:bg-surface-2"
                  )}
                >
                  <div className="flex items-start justify-between gap-1">
                    {renamingId === conv.id ? (
                      <input
                        value={renameValue}
                        autoFocus
                        onChange={(e) => setRenameValue(e.target.value)}
                        onClick={(e) => e.stopPropagation()}
                        onBlur={() => void commitRename(conv)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            e.preventDefault();
                            void commitRename(conv);
                          }
                          if (e.key === "Escape") {
                            e.preventDefault();
                            setRenamingId(null);
                          }
                        }}
                        disabled={savingRename}
                        className="h-6 w-full min-w-0 rounded border border-primary/40 bg-surface px-1.5 text-[13px] text-foreground outline-none"
                      />
                    ) : (
                      <span className="truncate text-[13px] text-foreground">
                        {truncate(conv.title, 40)}
                      </span>
                    )}
                    <div className="flex shrink-0 items-center">
                      <button
                        onClick={(e) => startRename(e, conv)}
                        className="hidden rounded p-0.5 text-muted-foreground hover:bg-surface-3 hover:text-foreground group-hover:block cursor-pointer"
                        title="Rename conversation"
                      >
                        <Pencil size={12} />
                      </button>
                      <button
                        onClick={(e) => deleteConversation(e, conv.id)}
                        className="hidden rounded p-0.5 text-muted-foreground hover:bg-surface-3 hover:text-destructive group-hover:block cursor-pointer"
                        title="Delete conversation"
                      >
                        <X size={12} />
                      </button>
                    </div>
                  </div>
                  <span className="text-[11px] text-muted-foreground">
                    {formatTime(conv.updated_at)}
                  </span>
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {/* Footer / settings */}
      <div className="border-t border-border p-2">
        <button
          onClick={() => {
            setView("settings");
            setActiveSidebar("settings");
          }}
          className={cn(
            "flex w-full items-center gap-2.5 rounded-md px-2.5 py-1.5 text-sm transition-colors cursor-pointer",
            activeSidebar === "settings"
              ? "bg-surface-2 text-foreground"
              : "text-muted-foreground hover:bg-sidebar-hover hover:text-foreground"
          )}
        >
          <Settings size={16} />
          Settings
        </button>
      </div>
    </aside>
  );
}