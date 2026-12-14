// Composer: multiline input with model/provider/agent selectors and send/stop.
import { useState } from "react";
import { ArrowUp, Paperclip, Sparkles } from "lucide-react";
import { AGENT_MODES } from "../types";
import { cn } from "../lib/utils";
import { AutoResizeTextarea } from "./ui/textarea";
import { StopButton } from "./MessageBubble";

interface ComposerProps {
  onSend: (content: string) => void;
  onStop: () => void;
  isGenerating: boolean;
  disabled?: boolean;
}

export function Composer({ onSend, onStop, isGenerating, disabled }: ComposerProps) {
  const [value, setValue] = useState("");
  const [agentMode, setAgentMode] = useState("chat");

  const submit = () => {
    const text = value.trim();
    if (!text || isGenerating) return;
    onSend(text);
    setValue("");
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      submit();
    }
  };

  return (
    <div className="border-t border-border bg-background px-4 pb-4 pt-3">
      <div className="mx-auto max-w-3xl">
        <div
          className={cn(
            "rounded-2xl border border-border bg-surface transition-colors",
            "focus-within:border-primary/40"
          )}
        >
          <AutoResizeTextarea
            value={value}
            onChange={(e) => setValue(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={
              agentMode === "autonomous"
                ? "Describe the task to run autonomously…"
                : "Message NEXUS AI…"
            }
            className="max-h-[200px] min-h-[44px] w-full resize-none bg-transparent px-4 py-3 text-sm outline-none placeholder:text-muted"
            disabled={disabled}
          />

          <div className="flex items-center justify-between gap-2 px-3 pb-2.5">
            <div className="flex items-center gap-1.5">
              {/* Attachment */}
              <button
                className="flex h-7 items-center gap-1.5 rounded-md px-2 text-xs text-muted-foreground transition-colors hover:bg-surface-2 hover:text-foreground cursor-pointer"
                title="Attach files (coming soon)"
              >
                <Paperclip size={14} />
              </button>

              {/* Agent mode selector */}
              <div className="flex items-center gap-1 rounded-md border border-border bg-surface-2 px-1 py-0.5">
                <Sparkles size={12} className="ml-1 text-primary" />
                {AGENT_MODES.slice(0, 3).map((m) => (
                  <button
                    key={m.value}
                    onClick={() => setAgentMode(m.value)}
                    className={cn(
                      "rounded px-2 py-0.5 text-[11px] transition-colors cursor-pointer",
                      agentMode === m.value
                        ? "bg-primary/20 text-primary"
                        : "text-muted-foreground hover:text-foreground"
                    )}
                  >
                    {m.label}
                  </button>
                ))}
                <select
                  value={agentMode}
                  onChange={(e) => setAgentMode(e.target.value)}
                  className="h-5 rounded border-0 bg-transparent text-[11px] text-muted-foreground outline-none cursor-pointer"
                  title="More agent modes"
                >
                  {AGENT_MODES.slice(3).map((m) => (
                    <option key={m.value} value={m.value}>
                      {m.label}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            {/* Send / Stop */}
            {isGenerating ? (
              <StopButton onClick={onStop} />
            ) : (
              <button
                onClick={submit}
                disabled={!value.trim() || disabled}
                className={cn(
                  "flex h-8 w-8 items-center justify-center rounded-full transition-all",
                  value.trim() && !disabled
                    ? "bg-primary text-primary-foreground hover:bg-primary-hover cursor-pointer"
                    : "bg-surface-2 text-muted"
                )}
                title="Send message"
              >
                <ArrowUp size={16} />
              </button>
            )}
          </div>
        </div>

        <p className="mt-2 text-center text-[11px] text-muted-foreground">
          NEXUS AI can make mistakes. Verify important information.
        </p>
      </div>
    </div>
  );
}