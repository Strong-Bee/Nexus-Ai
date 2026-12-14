// Composer: multiline input with model/provider/agent selectors and send/stop.
import { useState } from "react";
import { ArrowUp, Bot, Cpu, Globe, Paperclip, Sparkles } from "lucide-react";
import { AGENT_MODES } from "../types";
import { cn } from "../lib/utils";
import { AutoResizeTextarea } from "./ui/textarea";
import { StopButton } from "./MessageBubble";
import { useAgentStore } from "../stores/agentStore";
import { useProviderStore } from "../stores/providerStore";
import { useModelStore } from "../stores/modelStore";

interface ComposerProps {
  onSend: (content: string) => void;
  onStop: () => void;
  isGenerating: boolean;
  disabled?: boolean;
}

export function Composer({ onSend, onStop, isGenerating, disabled }: ComposerProps) {
  const [value, setValue] = useState("");
  const [agentMode, setAgentMode] = useState("chat");
  const agents = useAgentStore((s) => s.agents);
  const selectedAgentId = useAgentStore((s) => s.selectedAgentId);
  const selectAgent = useAgentStore((s) => s.select);
  const enabledAgents = agents.filter((a) => a.enabled === 1);
  const providers = useProviderStore((s) => s.providers);
  const selectedProviderId = useProviderStore((s) => s.selectedProviderId);
  const selectProvider = useProviderStore((s) => s.select);
  const enabledProviders = providers.filter((p) => p.enabled === 1);
  const importedModels = useModelStore((s) => s.imported);
  const chatModelId = useModelStore((s) => s.chatModelId);
  const setChatModel = useModelStore((s) => s.setChatModel);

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

              {/* Provider selector */}
              {enabledProviders.length > 0 && (
                <div className="flex items-center gap-1 rounded-md border border-border bg-surface-2 px-1.5 py-0.5">
                  <Globe size={12} className="text-primary" />
                  <select
                    value={selectedProviderId ?? ""}
                    onChange={(e) => selectProvider(e.target.value || null)}
                    className="h-5 max-w-[150px] rounded border-0 bg-transparent text-[11px] text-muted-foreground outline-none cursor-pointer"
                    title="Provider"
                  >
                    <option value="">Provider: Default</option>
                    {enabledProviders.map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.name}
                      </option>
                    ))}
                  </select>
                </div>
              )}

              {/* AI model selector (local GGUF models) — always visible in chat */}
              <div className="flex items-center gap-1 rounded-md border border-border bg-surface-2 px-1.5 py-0.5">
                <Cpu size={12} className="text-primary" />
                <select
                  value={chatModelId ?? ""}
                  onChange={(e) => setChatModel(e.target.value || null)}
                  className="h-5 max-w-[190px] rounded border-0 bg-transparent text-[11px] text-muted-foreground outline-none cursor-pointer"
                  title="AI model used for chat"
                >
                  <option value="">
                    {importedModels.length > 0
                      ? "Model: Auto (running server)"
                      : "Model: no local models yet"}
                  </option>
                  {importedModels.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.displayName || m.name}
                      {m.quantization ? ` · ${m.quantization}` : ""}
                    </option>
                  ))}
                </select>
              </div>

              {/* Custom agent (role) selector */}
              {enabledAgents.length > 0 && (
                <div className="flex items-center gap-1 rounded-md border border-border bg-surface-2 px-1.5 py-0.5">
                  <Bot size={12} className="text-primary" />
                  <select
                    value={selectedAgentId ?? ""}
                    onChange={(e) => selectAgent(e.target.value || null)}
                    className="h-5 max-w-[150px] rounded border-0 bg-transparent text-[11px] text-muted-foreground outline-none cursor-pointer"
                    title="Chat role (custom agent)"
                  >
                    <option value="">Role: Default</option>
                    {enabledAgents.map((a) => (
                      <option key={a.id} value={a.id}>
                        {a.name}
                      </option>
                    ))}
                  </select>
                </div>
              )}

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