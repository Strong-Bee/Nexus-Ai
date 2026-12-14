// Virtual Office: a live 2D room showing agent bots "working" at their desks.
import { useEffect, useMemo, useState } from "react";
import {
  Building2,
  Coffee,
  Leaf,
  Monitor,
  Sun,
  MessageSquare,
  Play,
  Pause,
} from "lucide-react";
import { useAgentStore } from "../../stores/agentStore";
import { useAppStore } from "../../stores/appStore";
import type { Agent } from "../../lib/api";
import { cn } from "../../lib/utils";

interface Pod {
  id: string;
  name: string;
  mode: string;
  avatar: string;
  isNexus?: boolean;
}

function agentAvatarKey(agent: Agent): string {
  if (agent.config) {
    try {
      const parsed = JSON.parse(agent.config);
      if (typeof parsed.avatar === "string") return parsed.avatar;
    } catch {
      /* ignore */
    }
  }
  return "assistant";
}

const MODE_LABEL: Record<string, string> = {
  chat: "Chat",
  code: "Code",
  research: "Research",
  mcp: "MCP",
  file: "File",
  autonomous: "Autonomous",
};

export function VirtualOffice() {
  const agents = useAgentStore((s) => s.agents);
  const selectedAgentId = useAgentStore((s) => s.selectedAgentId);
  const select = useAgentStore((s) => s.select);
  const isGenerating = useAppStore((s) => s.isGenerating);
  const setView = useAppStore((s) => s.setView);

  const [simulate, setSimulate] = useState(false);
  const [simIndex, setSimIndex] = useState(0);

  const enabledAgents = useMemo(() => agents.filter((a) => a.enabled === 1), [agents]);

  const pods: Pod[] = useMemo(
    () => [
      { id: "__nexus__", name: "NEXUS Assistant", mode: "chat", avatar: "assistant", isNexus: true },
      ...enabledAgents.map((a) => ({
        id: a.id,
        name: a.name,
        mode: a.mode,
        avatar: agentAvatarKey(a),
      })),
    ],
    [enabledAgents]
  );

  const isWorking = (pod: Pod) =>
    isGenerating &&
    (pod.isNexus ? !selectedAgentId : selectedAgentId === pod.id);

  // Demo mode: rotate the "working" agent so the office feels alive.
  useEffect(() => {
    if (!simulate || pods.length === 0) return;
    const t = setInterval(() => setSimIndex((i) => (i + 1) % pods.length), 2200);
    return () => clearInterval(t);
  }, [simulate, pods.length]);

  const isBusy = (pod: Pod) => {
    if (isWorking(pod)) return true;
    if (simulate && pods.length > 0) {
      return pods[simIndex % pods.length].id === pod.id;
    }
    return false;
  };

  const workingCount = pods.filter(isBusy).length;

  const openChatWith = (pod: Pod) => {
    select(pod.isNexus ? null : pod.id);
    setView("chat");
  };

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div className="flex items-center gap-2">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/15 text-primary">
            <Building2 size={16} />
          </div>
          <div>
            <h1 className="text-lg font-semibold">Virtual Office</h1>
            <p className="text-xs text-muted-foreground">
              Watch your agents work in real time
            </p>
          </div>
        </div>
        <div className="flex items-center gap-4 text-xs">
          <button
            onClick={() => setSimulate((v) => !v)}
            className="flex items-center gap-1.5 rounded-md border border-border px-2 py-1 text-[11px] text-muted-foreground transition-colors hover:bg-surface-2 hover:text-foreground cursor-pointer"
            title="Toggle a demo animation of agents working"
          >
            {simulate ? <Pause size={12} /> : <Play size={12} />}
            {simulate ? "Stop demo" : "Simulate activity"}
          </button>
          <span className="flex items-center gap-1.5 text-accent">
            <span className="h-2 w-2 rounded-full bg-accent" /> {workingCount} working
          </span>
          <span className="flex items-center gap-1.5 text-muted-foreground">
            <span className="h-2 w-2 rounded-full bg-surface-3" /> {pods.length - workingCount} idle
          </span>
        </div>
      </header>

      {/* Room */}
      <div className="flex-1 overflow-y-auto p-6">
        <div className="relative mx-auto max-w-6xl overflow-hidden rounded-2xl border border-border">
          {/* Wall */}
          <div className="relative h-16 bg-gradient-to-b from-surface-2 to-surface">
            <div className="absolute left-6 top-3 flex items-center gap-2 text-muted-foreground">
              <Sun size={16} className="text-warning" />
              <span className="text-[11px]">NEXUS HQ · always on</span>
            </div>
            {/* wall clock */}
            <div className="absolute right-8 top-2 flex h-10 w-10 items-center justify-center rounded-full border-2 border-border-2 bg-background text-[10px] text-muted-foreground">
              HQ
            </div>
          </div>

          {/* Floor with perspective grid */}
          <div
            className="relative min-h-[420px] px-6 pb-8 pt-6"
            style={{
              backgroundImage:
                "linear-gradient(180deg, rgba(108,140,255,0.05), transparent 40%), repeating-linear-gradient(90deg, rgba(255,255,255,0.03) 0 1px, transparent 1px 64px), repeating-linear-gradient(0deg, rgba(255,255,255,0.03) 0 1px, transparent 1px 64px)",
            }}
          >
            {/* Decorations */}
            <Leaf size={22} className="absolute bottom-4 left-4 text-accent/60" />
            <Coffee size={20} className="absolute bottom-4 right-4 text-muted-foreground/60" />

            <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 xl:grid-cols-4">
              {pods.map((pod) => (
                <Desk
                  key={pod.id}
                  pod={pod}
                  working={isBusy(pod)}
                  selected={pod.isNexus ? !selectedAgentId : selectedAgentId === pod.id}
                  onOpen={() => openChatWith(pod)}
                />
              ))}
            </div>

            {pods.length <= 1 && (
              <div className="mt-8 text-center text-sm text-muted-foreground">
                No custom agents yet. Create some in the{" "}
                <button
                  onClick={() => setView("agents")}
                  className="text-primary hover:underline cursor-pointer"
                >
                  Agents
                </button>{" "}
                tab to fill the office.
              </div>
            )}
          </div>
        </div>

        <p className="mt-3 text-center text-[11px] text-muted-foreground">
          Tip: the agent whose response is being generated lights up at its desk.
        </p>
      </div>
    </main>
  );
}

function Desk({
  pod,
  working,
  selected,
  onOpen,
}: {
  pod: Pod;
  working: boolean;
  selected: boolean;
  onOpen: () => void;
}) {
  return (
    <div
      className={cn(
        "group relative flex flex-col rounded-xl border bg-surface/80 p-3 transition-colors",
        working
          ? "border-accent/50"
          : selected
            ? "border-primary/50"
            : "border-border hover:border-border-2"
      )}
    >
      {/* status bubble */}
      <div className="mb-1 flex items-center justify-between">
        <span className="flex items-center gap-1.5 text-[11px] font-medium">
          <span
            className={cn(
              "h-2 w-2 rounded-full",
              working ? "bg-accent office-dot" : "bg-surface-3"
            )}
          />
          <span className={working ? "text-accent" : "text-muted-foreground"}>
            {working ? "Working…" : "Idle"}
          </span>
        </span>
        <span className="rounded border border-border px-1.5 py-0.5 text-[9px] uppercase tracking-wide text-muted-foreground">
          {MODE_LABEL[pod.mode] ?? pod.mode}
        </span>
      </div>

      {/* avatar + monitor */}
      <div className="relative flex h-24 items-end justify-center">
        {/* monitor behind */}
        <div className="absolute bottom-6 flex h-12 w-16 items-center justify-center overflow-hidden rounded-md border border-border-2 bg-background">
          <Monitor size={16} className={working ? "text-accent" : "text-muted-foreground/50"} />
          {working && (
            <div className="office-scan absolute inset-x-0 top-0 h-full bg-gradient-to-r from-transparent via-accent/30 to-transparent" />
          )}
        </div>

        {/* avatar */}
        <div
          className={cn(
            "relative z-10 mb-1 flex h-16 w-16 items-center justify-center rounded-2xl",
            working && "office-working-ring rounded-full"
          )}
        >
          <img
            src={`/agent-icons/${pod.avatar}.svg`}
            alt={pod.name}
            className={cn("h-16 w-16 object-contain select-none", !working && "office-float")}
            draggable={false}
          />
          {working && (
            <div className="absolute -right-2 -top-2 flex items-center gap-0.5 rounded-full border border-border bg-background px-1.5 py-1">
              <span className="office-dot h-1 w-1 rounded-full bg-accent" />
              <span className="office-dot h-1 w-1 rounded-full bg-accent" />
              <span className="office-dot h-1 w-1 rounded-full bg-accent" />
            </div>
          )}
        </div>
      </div>

      {/* desk surface */}
      <div className="mx-1 h-2 rounded-md bg-gradient-to-b from-surface-3 to-surface-2 shadow-inner" />

      {/* nameplate */}
      <div className="mt-2 flex items-center justify-between gap-1">
        <div className="min-w-0">
          <p className="truncate text-xs font-semibold text-foreground">{pod.name}</p>
          <p className="truncate text-[10px] text-muted-foreground">
            {pod.isNexus ? "Default assistant" : "Custom agent"}
          </p>
        </div>
        <button
          onClick={onOpen}
          className="flex shrink-0 items-center gap-1 rounded-md border border-border px-1.5 py-1 text-[10px] text-muted-foreground transition-colors hover:bg-surface-2 hover:text-foreground cursor-pointer"
          title="Open chat with this agent"
        >
          <MessageSquare size={10} />
          Chat
        </button>
      </div>
    </div>
  );
}