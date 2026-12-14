// Agents page: create and manage custom AI agents (roles) — like custom bots.
import { useEffect, useState } from "react";
import {
  Bot,
  Plus,
  Pencil,
  Trash2,
  Sparkles,
  MessageSquare,
  X,
  Loader2,
  ArrowLeft,
  Save,
  Power,
  Loader,
} from "lucide-react";
import {
  createAgent,
  deleteAgent,
  listAgents,
  setAgentAvatar,
  toggleAgent,
  updateAgent,
  type Agent,
} from "../../lib/api";
import { useAgentStore } from "../../stores/agentStore";
import { useAppStore } from "../../stores/appStore";
import { AGENT_PRESETS, AGENT_ICONS, type AgentPreset } from "./presets";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";
import { Select } from "../../components/ui/select";
import { Toggle } from "../../components/ui/toggle";
import { cn } from "../../lib/utils";

const MODES = [
  { value: "chat", label: "Chat", color: "text-primary bg-primary/10 border-primary/30" },
  { value: "code", label: "Code", color: "text-accent bg-accent/10 border-accent/30" },
  { value: "research", label: "Research", color: "text-[#c084fc] bg-[#c084fc]/10 border-[#c084fc]/30" },
  { value: "mcp", label: "MCP", color: "text-warning bg-warning/10 border-warning/30" },
  { value: "file", label: "File", color: "text-[#38bdf8] bg-[#38bdf8]/10 border-[#38bdf8]/30" },
  { value: "autonomous", label: "Autonomous", color: "text-destructive bg-destructive/10 border-destructive/30" },
];

function modeMeta(mode: string) {
  return MODES.find((m) => m.value === mode) ?? MODES[0];
}

const EMPTY_FORM = {
  name: "",
  mode: "chat",
  description: "",
  systemPrompt: "",
  temperature: "0.7",
  maxTokens: "",
  maxIterations: "10",
  permission: "ask",
  tools: "",
  enabled: true,
  avatar: "",
};

type FormState = typeof EMPTY_FORM;

/** Maps a preset key to a default avatar icon key. */
const PRESET_AVATAR: Record<string, string> = {
  general: "assistant",
  "code-reviewer": "developer",
  debugger: "detective",
  research: "scholar",
  writer: "artist",
  tutor: "librarian",
  "data-analyst": "analyst",
  translator: "navigator",
  devops: "guard",
};

/** Read the avatar key stored in an agent's config JSON. */
function agentAvatarKey(agent: Agent): string | null {
  if (!agent.config) return null;
  try {
    const parsed = JSON.parse(agent.config);
    return typeof parsed.avatar === "string" ? parsed.avatar : null;
  } catch {
    return null;
  }
}

export function AgentsPage() {
  const { agents, loading, error, setAgents, setLoading, setError } = useAgentStore();
  const [editorOpen, setEditorOpen] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [form, setForm] = useState<FormState>(EMPTY_FORM);
  const [saving, setSaving] = useState(false);

  const refresh = async () => {
    setLoading(true);
    try {
      setAgents(await listAgents());
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const openNew = (preset?: AgentPreset) => {
    setEditingId(null);
    if (preset) {
      setForm({
        ...EMPTY_FORM,
        name: preset.label,
        mode: preset.mode,
        description: preset.description,
        systemPrompt: preset.systemPrompt,
        temperature: preset.temperature != null ? String(preset.temperature) : "0.7",
        avatar: PRESET_AVATAR[preset.key] ?? "",
      });
    } else {
      setForm(EMPTY_FORM);
    }
    setEditorOpen(true);
  };

  const openEdit = (agent: Agent) => {
    setEditingId(agent.id);
    setForm({
      name: agent.name,
      mode: agent.mode,
      description: agent.description ?? "",
      systemPrompt: agent.system_prompt ?? "",
      temperature: agent.temperature != null ? String(agent.temperature) : "",
      maxTokens: agent.max_tokens != null ? String(agent.max_tokens) : "",
      maxIterations: String(agent.max_iterations ?? 10),
      permission: agent.permission,
      tools: agent.tools ?? "",
      enabled: agent.enabled === 1,
      avatar: agentAvatarKey(agent) ?? "",
    });
    setEditorOpen(true);
  };

  const save = async () => {
    if (!form.name.trim()) {
      setError("Agent name is required.");
      return;
    }
    setSaving(true);
    try {
      const payload = {
        name: form.name.trim(),
        mode: form.mode,
        description: form.description || undefined,
        systemPrompt: form.systemPrompt || undefined,
        temperature: form.temperature ? Number(form.temperature) : undefined,
        maxTokens: form.maxTokens ? Number(form.maxTokens) : undefined,
        maxIterations: form.maxIterations ? Number(form.maxIterations) : undefined,
        permission: form.permission,
        tools: form.tools || undefined,
        enabled: form.enabled,
      };
      if (editingId) {
        await updateAgent({ id: editingId, ...payload });
        await setAgentAvatar(editingId, form.avatar || null);
      } else {
        const created = await createAgent(payload);
        await setAgentAvatar(created.id, form.avatar || null);
      }
      setEditorOpen(false);
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const remove = async (id: string) => {
    try {
      await deleteAgent(id);
      if (useAgentStore.getState().selectedAgentId === id) {
        useAgentStore.getState().select(null);
      }
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const toggle = async (agent: Agent) => {
    try {
      await toggleAgent(agent.id, agent.enabled !== 1);
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">Agents</h1>
          <p className="text-xs text-muted-foreground">
            Create custom AI agents with their own role and personality
          </p>
        </div>
        <Button size="sm" onClick={() => openNew()}>
          <Plus size={14} /> New agent
        </Button>
      </header>

      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto max-w-5xl space-y-6 px-6 py-5">
          {error && (
            <div className="rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">
              {error}
            </div>
          )}

          {/* Preset templates */}
          <section>
            <h2 className="mb-2 flex items-center gap-1.5 text-sm font-medium text-muted-foreground">
              <Sparkles size={14} className="text-primary" /> Start from a template
            </h2>
            <div className="flex flex-wrap gap-2">
              {AGENT_PRESETS.map((p) => (
                <button
                  key={p.key}
                  onClick={() => openNew(p)}
                  className="rounded-lg border border-border bg-surface px-3 py-1.5 text-xs text-foreground transition-colors hover:border-primary/40 hover:bg-primary/5 cursor-pointer"
                >
                  {p.label}
                </button>
              ))}
            </div>
          </section>

          {/* Agent list */}
          <section>
            <h2 className="mb-2 text-sm font-medium text-muted-foreground">
              Your agents ({agents.length})
            </h2>
            {loading && agents.length === 0 ? (
              <div className="flex items-center justify-center py-10 text-sm text-muted-foreground">
                <Loader2 size={16} className="mr-2 animate-spin" /> Loading…
              </div>
            ) : agents.length === 0 ? (
              <div className="rounded-xl border border-dashed border-border px-4 py-10 text-center text-sm text-muted-foreground">
                No agents yet. Click <span className="text-foreground">New agent</span> or pick a
                template above.
              </div>
            ) : (
              <div className="grid gap-2 sm:grid-cols-2">
                {agents.map((agent) => (
                  <AgentCard
                    key={agent.id}
                    agent={agent}
                    onEdit={() => openEdit(agent)}
                    onDelete={() => remove(agent.id)}
                    onToggle={() => toggle(agent)}
                  />
                ))}
              </div>
            )}
          </section>
        </div>
      </div>

      {editorOpen && (
        <AgentEditor
          editing={editingId !== null}
          form={form}
          setForm={setForm}
          saving={saving}
          onClose={() => setEditorOpen(false)}
          onSave={save}
        />
      )}
    </main>
  );
}

function AgentCard({
  agent,
  onEdit,
  onDelete,
  onToggle,
}: {
  agent: Agent;
  onEdit: () => void;
  onDelete: () => void;
  onToggle: () => void;
}) {
  const meta = modeMeta(agent.mode);
  const avatarKey = agentAvatarKey(agent);
  const selectedAgentId = useAgentStore((s) => s.selectedAgentId);
  const select = useAgentStore((s) => s.select);
  const setView = useAppStore((s) => s.setView);
  const isSelected = selectedAgentId === agent.id;
  const disabled = agent.enabled !== 1;

  return (
    <div
      className={cn(
        "flex flex-col rounded-xl border bg-surface p-4 transition-colors",
        isSelected ? "border-primary/50" : "border-border",
        disabled && "opacity-60"
      )}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          {avatarKey ? (
            <img
              src={`/agent-icons/${avatarKey}.svg`}
              alt={agent.name}
              className="h-9 w-9 shrink-0 select-none rounded-lg object-contain"
              draggable={false}
            />
          ) : (
            <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary/15 text-primary">
              <Bot size={16} />
            </div>
          )}
          <div className="min-w-0">
            <p className="truncate text-sm font-semibold text-foreground">{agent.name}</p>
            <span
              className={cn(
                "mt-0.5 inline-block rounded border px-1.5 py-0.5 text-[10px] font-medium",
                meta.color
              )}
            >
              {meta.label}
            </span>
          </div>
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={onToggle}
            title={disabled ? "Enable" : "Disable"}
            className={cn(
              "flex h-7 w-7 items-center justify-center rounded-md transition-colors cursor-pointer",
              disabled
                ? "text-muted-foreground hover:bg-surface-2"
                : "text-accent hover:bg-surface-2"
            )}
          >
            <Power size={14} />
          </button>
          <button
            onClick={onEdit}
            title="Edit"
            className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-surface-2 hover:text-foreground cursor-pointer"
          >
            <Pencil size={13} />
          </button>
          <button
            onClick={onDelete}
            title="Delete"
            className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-surface-2 hover:text-destructive cursor-pointer"
          >
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      {agent.description && (
        <p className="mt-2 line-clamp-2 text-xs text-muted-foreground">{agent.description}</p>
      )}
      {agent.system_prompt && (
        <p className="mt-2 line-clamp-2 rounded-md bg-surface-2/60 px-2 py-1.5 text-[11px] italic text-muted-foreground">
          “{agent.system_prompt}”
        </p>
      )}

      <div className="mt-3 flex items-center justify-between">
        <div className="flex gap-2 text-[10px] text-muted-foreground">
          {agent.temperature != null && <span>temp {agent.temperature}</span>}
          <span>iter {agent.max_iterations}</span>
          <span>{agent.permission}</span>
        </div>
        <button
          onClick={() => {
            select(isSelected ? null : agent.id);
            if (!isSelected) setView("chat");
          }}
          className={cn(
            "flex items-center gap-1 rounded-md px-2 py-1 text-[11px] transition-colors cursor-pointer",
            isSelected
              ? "bg-primary text-primary-foreground"
              : "border border-border text-muted-foreground hover:bg-surface-2 hover:text-foreground"
          )}
        >
          <MessageSquare size={11} />
          {isSelected ? "Using in chat" : "Use in chat"}
        </button>
      </div>
    </div>
  );
}

function AgentEditor({
  editing,
  form,
  setForm,
  saving,
  onClose,
  onSave,
}: {
  editing: boolean;
  form: FormState;
  setForm: (f: FormState) => void;
  saving: boolean;
  onClose: () => void;
  onSave: () => void;
}) {
  const update = (patch: Partial<FormState>) => setForm({ ...form, ...patch });

  return (
    <div className="fixed inset-0 z-40 flex justify-end">
      <div className="absolute inset-0 bg-black/50" onClick={onClose} />
      <div className="relative flex h-full w-[520px] max-w-full flex-col border-l border-border bg-background shadow-xl">
        <header className="flex items-center justify-between border-b border-border px-5 py-3.5">
          <div className="flex items-center gap-2">
            <button
              onClick={onClose}
              className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer"
            >
              <ArrowLeft size={16} />
            </button>
            <h2 className="text-sm font-semibold">{editing ? "Edit agent" : "New agent"}</h2>
          </div>
          <button
            onClick={onClose}
            className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer"
          >
            <X size={16} />
          </button>
        </header>

        <div className="flex-1 space-y-4 overflow-y-auto px-5 py-4">
          {/* Quick role presets */}
          <div>
            <label className="text-xs font-medium text-muted-foreground">Quick role templates</label>
            <div className="mt-1.5 flex flex-wrap gap-1.5">
              {AGENT_PRESETS.map((p) => (
                <button
                  key={p.key}
                  onClick={() =>
                    update({
                      name: form.name || p.label,
                      mode: p.mode,
                      description: p.description,
                      systemPrompt: p.systemPrompt,
                      temperature: p.temperature != null ? String(p.temperature) : form.temperature,
                    })
                  }
                  className="rounded-md border border-border px-2 py-0.5 text-[11px] text-muted-foreground transition-colors hover:bg-surface-2 hover:text-foreground cursor-pointer"
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          <Field label="Name">
            <Input
              value={form.name}
              onChange={(e) => update({ name: e.target.value })}
              placeholder="e.g. Security Auditor"
            />
          </Field>

          <Field label="Avatar" description="Pick an icon for this agent">
            <div className="grid grid-cols-8 gap-1.5">
              {AGENT_ICONS.map((icon) => (
                <button
                  key={icon.key}
                  type="button"
                  title={icon.label}
                  onClick={() => update({ avatar: form.avatar === icon.key ? "" : icon.key })}
                  className={cn(
                    "flex aspect-square items-center justify-center rounded-lg border p-1 transition-colors cursor-pointer",
                    form.avatar === icon.key
                      ? "border-primary bg-primary/10"
                      : "border-border hover:border-border-2 hover:bg-surface-2"
                  )}
                >
                  <img
                    src={`/agent-icons/${icon.key}.svg`}
                    alt={icon.label}
                    className="h-full w-full object-contain"
                    draggable={false}
                  />
                </button>
              ))}
            </div>
          </Field>

          <Field label="Mode" description="How the agent is used">
            <Select value={form.mode} onChange={(e) => update({ mode: e.target.value })}>
              {MODES.map((m) => (
                <option key={m.value} value={m.value}>
                  {m.label}
                </option>
              ))}
            </Select>
          </Field>

          <Field label="Description">
            <Input
              value={form.description}
              onChange={(e) => update({ description: e.target.value })}
              placeholder="Short summary of this agent's purpose"
            />
          </Field>

          <Field
            label="Role / System prompt"
            description="Defines the agent's persona and behaviour"
          >
            <textarea
              value={form.systemPrompt}
              onChange={(e) => update({ systemPrompt: e.target.value })}
              rows={6}
              placeholder="You are a…"
              className="w-full resize-none rounded-md border border-border bg-background px-3 py-2 text-sm outline-none focus:border-primary/50"
            />
          </Field>

          <div className="grid grid-cols-2 gap-3">
            <Field label="Temperature">
              <Input
                type="number"
                min={0}
                max={2}
                step={0.1}
                value={form.temperature}
                onChange={(e) => update({ temperature: e.target.value })}
                placeholder="0.7"
              />
            </Field>
            <Field label="Max tokens">
              <Input
                type="number"
                value={form.maxTokens}
                onChange={(e) => update({ maxTokens: e.target.value })}
                placeholder="auto"
              />
            </Field>
            <Field label="Max iterations">
              <Input
                type="number"
                min={1}
                value={form.maxIterations}
                onChange={(e) => update({ maxIterations: e.target.value })}
                placeholder="10"
              />
            </Field>
            <Field label="Tool permission">
              <Select
                value={form.permission}
                onChange={(e) => update({ permission: e.target.value })}
              >
                <option value="ask">Ask every time</option>
                <option value="allow">Allow</option>
                <option value="deny">Deny</option>
              </Select>
            </Field>
          </div>

          <Field label="Allowed tools" description="Comma-separated tool names (optional)">
            <Input
              value={form.tools}
              onChange={(e) => update({ tools: e.target.value })}
              placeholder="web_search, read_file"
            />
          </Field>

          <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-3 py-2.5">
            <div>
              <p className="text-sm font-medium text-foreground">Enabled</p>
              <p className="text-xs text-muted-foreground">Show this agent as available</p>
            </div>
            <Toggle checked={form.enabled} onChange={(v) => update({ enabled: v })} />
          </div>
        </div>

        <footer className="flex items-center justify-end gap-2 border-t border-border px-5 py-3">
          <Button variant="ghost" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button size="sm" onClick={onSave} disabled={saving}>
            {saving ? <Loader size={14} className="animate-spin" /> : <Save size={14} />}
            {saving ? "Saving…" : editing ? "Save changes" : "Create agent"}
          </Button>
        </footer>
      </div>
    </div>
  );
}

function Field({
  label,
  description,
  children,
}: {
  label: string;
  description?: string;
  children: React.ReactNode;
}) {
  return (
    <div>
      <label className="block text-sm font-medium text-foreground">{label}</label>
      {description && <p className="mt-0.5 text-xs text-muted-foreground">{description}</p>}
      <div className="mt-1.5">{children}</div>
    </div>
  );
}