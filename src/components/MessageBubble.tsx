// A single chat message bubble (user or assistant).
import { useEffect, useRef } from "react";
import { Bot, RefreshCw, Square, User } from "lucide-react";
import type { Message } from "../types";
import { cn } from "../lib/utils";
import { Markdown } from "./Markdown";

interface MessageBubbleProps {
  message: Message;
  isStreaming?: boolean;
  onRegenerate?: (message: Message) => void;
}

export function MessageBubble({ message, isStreaming, onRegenerate }: MessageBubbleProps) {
  const isUser = message.role === "user";
  const isTool = message.role === "tool";
  const isError = Boolean(message.error);

  const contentRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (contentRef.current && isStreaming) {
      contentRef.current.scrollTop = contentRef.current.scrollHeight;
    }
  }, [message.content, isStreaming]);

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
          {isUser ? (
            <div className="rounded-2xl rounded-tr-sm border border-border bg-surface-2 px-4 py-2.5 text-sm text-foreground">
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

        {!isUser && !isStreaming && message.content && (
          <div className="flex gap-1">
            {onRegenerate && (
              <button
                onClick={() => onRegenerate(message)}
                className="flex items-center gap-1 rounded px-1.5 py-0.5 text-[11px] text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 hover:bg-surface-2 hover:text-foreground cursor-pointer"
              >
                <RefreshCw size={12} /> Regenerate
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