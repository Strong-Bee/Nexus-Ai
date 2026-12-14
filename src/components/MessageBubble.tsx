// A single chat message bubble (user or assistant), with inline edit + delete.
import { useEffect, useRef, useState } from "react";
import { Bot, Check, Pencil, RefreshCw, Square, Trash2, User, X } from "lucide-react";
import type { Message } from "../types";
import { cn } from "../lib/utils";
import { Markdown } from "./Markdown";

interface MessageBubbleProps {
  message: Message;
  isStreaming?: boolean;
  onRegenerate?: (message: Message) => void;
  /** Persist an edited message. Should throw/reject on failure. */
  onEdit?: (id: string, content: string) => Promise<void>;
  onDelete?: (message: Message) => void;
}

export function MessageBubble({
  message,
  isStreaming,
  onRegenerate,
  onEdit,
  onDelete,
}: MessageBubbleProps) {
  const isUser = message.role === "user";
  const isTool = message.role === "tool";
  const isError = Boolean(message.error);

  const contentRef = useRef<HTMLDivElement>(null);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(message.content);
  const [saving, setSaving] = useState(false);
  const [editError, setEditError] = useState<string | null>(null);

  useEffect(() => {
    if (contentRef.current && isStreaming) {
      contentRef.current.scrollTop = contentRef.current.scrollHeight;
    }
  }, [message.content, isStreaming]);

  // Keep the draft in sync when the message changes from outside.
  useEffect(() => {
    if (!editing) setDraft(message.content);
  }, [message.content, editing]);

  const startEdit = () => {
    setDraft(message.content);
    setEditError(null);
    setEditing(true);
  };

  const cancelEdit = () => {
    setEditing(false);
    setEditError(null);
    setDraft(message.content);
  };

  const saveEdit = async () => {
    const next = draft.trim();
    if (!next || saving) return;
    if (next === message.content) {
      setEditing(false);
      return;
    }
    setSaving(true);
    setEditError(null);
    try {
      await onEdit?.(message.id, next);
      setEditing(false);
    } catch (e) {
      setEditError(String(e));
    } finally {
      setSaving(false);
    }
  };

  if (isTool) {
    return (
      <div className="my-1 flex justify-start">
        <div className="max-w-[90%] rounded-lg border border-border bg-surface/50 px-3 py-1.5 text-xs text-muted-foreground">
          <span className="font-mono">{message.content}</span>
        </div>
      </div>
    );
  }

  const avatarClass = cn(
    "flex h-8 w-8 shrink-0 items-center justify-center rounded-lg",
    isUser ? "bg-surface-3 text-foreground" : "bg-primary/15 text-primary"
  );

  const canManage = !isStreaming && !message.id.startsWith("__");

  return (
    <div className={cn("group flex gap-3 py-3", isUser ? "flex-row-reverse" : "flex-row")}>
      <div className={avatarClass}>{isUser ? <User size={16} /> : <Bot size={16} />}</div>

      <div
        className={cn(
          "flex min-w-0 flex-1 flex-col gap-1",
          isUser ? "items-end" : "items-start"
        )}
      >
        <div
          className={cn(
            isUser ? "" : "w-full max-w-full",
            isStreaming && "opacity-90"
          )}
          ref={contentRef}
        >
          {editing ? (
            <div className={cn("w-full", isUser && "flex justify-end")}>
              <div
                className={cn(
                  "w-full rounded-2xl border border-primary/40 bg-surface-2 p-2",
                  isUser && "max-w-xl"
                )}
              >
                <textarea
                  value={draft}
                  autoFocus
                  onChange={(e) => setDraft(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" && !e.shiftKey) {
                      e.preventDefault();
                      void saveEdit();
                    }
                    if (e.key === "Escape") {
                      e.preventDefault();
                      cancelEdit();
                    }
                  }}
                  rows={Math.min(12, Math.max(2, draft.split("\n").length + 1))}
                  className="w-full resize-y bg-transparent px-2 py-1 text-sm outline-none"
                />
                {editError && (
                  <p className="px-2 pb-1 text-[11px] text-destructive">{editError}</p>
                )}
                <div className="flex items-center justify-end gap-1.5 pt-1">
                  <button
                    onClick={cancelEdit}
                    className="flex items-center gap-1 rounded-md px-2 py-1 text-[11px] text-muted-foreground hover:bg-surface-3 hover:text-foreground cursor-pointer"
                  >
                    <X size={12} /> Cancel
                  </button>
                  <button
                    onClick={() => void saveEdit()}
                    disabled={saving || !draft.trim()}
                    className="flex items-center gap-1 rounded-md bg-primary px-2.5 py-1 text-[11px] text-primary-foreground hover:bg-primary-hover disabled:opacity-50 cursor-pointer"
                  >
                    <Check size={12} /> {saving ? "Saving…" : "Save"}
                  </button>
                </div>
              </div>
            </div>
          ) : isUser ? (
            <div className="whitespace-pre-wrap break-words rounded-2xl rounded-tr-sm border border-border bg-surface-2 px-4 py-2.5 text-sm text-foreground">
              {message.content}
            </div>
          ) : (
            <div className={cn("w-full", isError && "text-destructive")}>
              {isError ? (
                <div className="rounded-lg border border-destructive/30 bg-destructive/10 px-4 py-2.5 text-sm text-destructive">
                  {message.error || message.content}
                </div>
              ) : (
                <Markdown content={message.content} />
              )}
            </div>
          )}
        </div>

        {!editing && canManage && (
          <div className={cn("flex gap-1", isUser && "justify-end")}>
            {!isUser && message.content && onRegenerate && (
              <button
                onClick={() => onRegenerate(message)}
                className="flex items-center gap-1 rounded px-1.5 py-0.5 text-[11px] text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 hover:bg-surface-2 hover:text-foreground cursor-pointer"
              >
                <RefreshCw size={12} /> Regenerate
              </button>
            )}
            {onEdit && message.content && (
              <button
                onClick={startEdit}
                className="flex items-center gap-1 rounded px-1.5 py-0.5 text-[11px] text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 hover:bg-surface-2 hover:text-foreground cursor-pointer"
              >
                <Pencil size={12} /> Edit
              </button>
            )}
            {onDelete && (
              <button
                onClick={() => onDelete(message)}
                className="flex items-center gap-1 rounded px-1.5 py-0.5 text-[11px] text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 hover:bg-surface-2 hover:text-destructive cursor-pointer"
              >
                <Trash2 size={12} /> Delete
              </button>
            )}
          </div>
        )}

        {isStreaming && (
          <div className="flex items-center gap-1 text-[11px] text-muted-foreground">
            <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-primary" />
            Generating…
          </div>
        )}
      </div>
    </div>
  );
}

// A stop button shown while streaming.
export function StopButton({ onClick }: { onClick: () => void }) {
  return (
    <button
      onClick={onClick}
      title="Stop generation"
      className="flex h-8 w-8 items-center justify-center rounded-full border border-border bg-surface-2 text-muted-foreground transition-colors hover:text-foreground cursor-pointer"
    >
      <Square size={12} fill="currentColor" />
    </button>
  );
}