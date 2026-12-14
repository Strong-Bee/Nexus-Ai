// MCP servers: manage configuration (stdio/http/sse), permissions and status.
import { useEffect, useState } from "react";
import {
  Plus,
  Pencil,
  Trash2,
  X,
  ArrowLeft,
  Save,
  Loader2,
  Terminal,
  Globe,
} from "lucide-react";
import {
  createMcpServer,
  deleteMcpServer,
  listMcpServers,
  toggleMcpServer,
  updateMcpServer,
  mcpConnect,
  mcpDisconnect,
  mcpConnectionInfo,
  type McpServerRow,
  type McpConnectionInfo,
} from "../../lib/api";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";
import { Select } from "../../components/ui/select";
import { Toggle } from "../../components/ui/toggle";
import { cn } from "../../lib/utils";

const EMPTY = {
  name: "",
  transport: "stdio",
  command: "",
  args: "",
  url: "",
  env: "",
  workingDir: "",
  permission: "ask",
  enabled: true,
  autoConnect: true,
};
type Form = typeof EMPTY;

export function McpPage() {
  const [servers, setServers] = useState<McpServerRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editorOpen, setEditorOpen] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [form, setForm] = useState<Form>(EMPTY);
  const [saving, setSaving] = useState(false);
  const [conn, setConn] = useState<Record<string, McpConnectionInfo>>({});
  const [busy, setBusy] = useState<string | null>(null);

  const refresh = async () => {
    setLoading(true);
    try {
      const list = await listMcpServers();
      setServers(list);
      const infos: Record<string, McpConnectionInfo> = {};
      for (const s of list) {
        try {
          infos[s.id] = await mcpConnectionInfo(s.id);
        } catch {
          infos[s.id] = { connected: false };
        }
      }
      setConn(infos);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const connect = async (id: string, connectNow: boolean) => {
    setBusy(id);
    try {
      if (connectNow) {
        const info = await mcpConnect(id);
        setConn((c) => ({ ...c, [id]: info }));
      } else {
        await mcpDisconnect(id);
        setConn((c) => ({ ...c, [id]: { connected: false } }));
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  useEffect(() => {
    refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const openNew = () => {
    setEditingId(null);
    setForm(EMPTY);
    setEditorOpen(true);
  };

  const openEdit = (s: McpServerRow) => {
    setEditingId(s.id);
    setForm({
      name: s.name,
      transport: s.transport,
      command: s.command ?? "",
      args: s.args ?? "",
      url: s.url ?? "",
      env: s.env ?? "",
      workingDir: s.working_dir ?? "",
      permission: s.permission,
      enabled: s.enabled === 1,
      autoConnect: s.auto_connect === 1,
    });
    setEditorOpen(true);
  };

  const save = async () => {
    if (!form.name.trim()) {
      setError("Server name is required.");
      return;
    }
    setSaving(true);
    try {
      const payload = {
        name: form.name.trim(),
        transport: form.transport,
        command: form.command || undefined,
        args: form.args || undefined,
        url: form.url || undefined,
        env: form.env || undefined,
        workingDir: form.workingDir || undefined,
        permission: form.permission,
        enabled: form.enabled,
        autoConnect: form.autoConnect,
      };
      if (editingId) await updateMcpServer({ id: editingId, ...payload });
      else await createMcpServer(payload);
      setEditorOpen(false);
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">MCP Servers</h1>
          <p className="text-xs text-muted-foreground">
            Model Context Protocol servers over STDIO, Streamable HTTP or SSE
          </p>
        </div>
        <Button size="sm" onClick={openNew}>
          <Plus size={14} /> Add server
        </Button>
      </header>

      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto max-w-5xl space-y-4 px-6 py-5">
          {error && (
            <div className="rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">
              {error}
            </div>
          )}
          <div className="rounded-lg border border-border bg-surface-2/40 px-3 py-2 text-[11px] text-muted-foreground">
            Configure any MCP server (e.g. filesystem, git, fetch). Tools and resources are
            discovered once a server is connected — the STDIO/HTTP client connects here.
          </div>

          {loading && servers.length === 0 && (
            <div className="flex items-center justify-center py-8 text-sm text-muted-foreground">
              <Loader2 size={16} className="mr-2 animate-spin" /> Loading…
            </div>
          )}
          {!loading && servers.length === 0 && (
            <div className="rounded-xl border border-dashed border-border px-4 py-12 text-center text-sm text-muted-foreground">
              No MCP servers configured. Add one to expose tools and resources to agents.
            </div>
          )}
          <div className="grid gap-2 sm:grid-cols-2">
            {servers.map((s) => (
              <div key={s.id} className={cn("rounded-xl border border-border bg-surface p-4", s.enabled !== 1 && "opacity-60")}>
                <div className="flex items-start justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary/15 text-primary">
                      {s.transport === "stdio" ? <Terminal size={15} /> : <Globe size={15} />}
                    </div>
                    <div className="min-w-0">
                      <p className="truncate text-sm font-semibold">{s.name}</p>
                      <span className="rounded border border-border px-1.5 py-0.5 text-[9px] uppercase text-muted-foreground">
                        {s.transport}
                      </span>
                    </div>
                  </div>
                  <div className="flex items-center gap-1">
                    <button onClick={() => openEdit(s)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 hover:text-foreground cursor-pointer" title="Edit">
                      <Pencil size={13} />
                    </button>
                    <button
                      onClick={async () => {
                        await deleteMcpServer(s.id);
                        await refresh();
                      }}
                      className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 hover:text-destructive cursor-pointer"
                      title="Delete"
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                </div>
                <p className="mt-2 truncate font-mono text-[11px] text-muted-foreground">
                  {s.transport === "stdio" ? `${s.command ?? ""} ${s.args ?? ""}`.trim() || "—" : s.url ?? "—"}
                </p>

                {/* Connection status + controls */}
                <div className="mt-2 flex items-center justify-between">
                  <span className="flex items-center gap-1.5 text-[11px]">
                    <span
                      className={cn(
                        "h-2 w-2 rounded-full",
                        conn[s.id]?.connected ? "bg-accent" : "bg-surface-3"
                      )}
                    />
                    <span className={conn[s.id]?.connected ? "text-accent" : "text-muted-foreground"}>
                      {conn[s.id]?.connected
                        ? `Connected · ${conn[s.id]?.tools?.length ?? 0} tools`
                        : "Disconnected"}
                    </span>
                  </span>
                  <Button
                    variant={conn[s.id]?.connected ? "destructive" : "secondary"}
                    size="sm"
                    onClick={() => connect(s.id, !conn[s.id]?.connected)}
                    disabled={busy === s.id}
                  >
                    {busy === s.id ? (
                      <Loader2 size={12} className="animate-spin" />
                    ) : conn[s.id]?.connected ? (
                      "Disconnect"
                    ) : (
                      "Connect"
                    )}
                  </Button>
                </div>

                {conn[s.id]?.connected && (conn[s.id]?.tools?.length ?? 0) > 0 && (
                  <div className="mt-2 space-y-1">
                    {(conn[s.id]?.tools ?? []).slice(0, 8).map((t) => (
                      <div key={t.name} className="rounded border border-border bg-background px-2 py-1">
                        <p className="truncate font-mono text-[11px] text-foreground">{t.name}</p>
                        {t.description && (
                          <p className="truncate text-[10px] text-muted-foreground">{t.description}</p>
                        )}
                      </div>
                    ))}
                    {(conn[s.id]?.tools?.length ?? 0) > 8 && (
                      <p className="text-[10px] text-muted-foreground">
                        +{(conn[s.id]?.tools?.length ?? 0) - 8} more tools
                      </p>
                    )}
                  </div>
                )}

                <div className="mt-2 flex items-center justify-between">
                  <span className="text-[11px] text-muted-foreground">perm: {s.permission}</span>
                  <Toggle
                    checked={s.enabled === 1}
                    onChange={async (v) => {
                      await toggleMcpServer(s.id, v);
                      await refresh();
                    }}
                  />
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>

      {editorOpen && (
        <div className="fixed inset-0 z-40 flex justify-end">
          <div className="absolute inset-0 bg-black/50" onClick={() => setEditorOpen(false)} />
          <div className="relative flex h-full w-[520px] max-w-full flex-col border-l border-border bg-background shadow-xl">
            <header className="flex items-center justify-between border-b border-border px-5 py-3.5">
              <div className="flex items-center gap-2">
                <button onClick={() => setEditorOpen(false)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer">
                  <ArrowLeft size={16} />
                </button>
                <h2 className="text-sm font-semibold">{editingId ? "Edit server" : "Add MCP server"}</h2>
              </div>
              <button onClick={() => setEditorOpen(false)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer">
                <X size={16} />
              </button>
            </header>

            <div className="flex-1 space-y-4 overflow-y-auto px-5 py-4">
              <Field label="Name">
                <Input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="e.g. filesystem" />
              </Field>
              <Field label="Transport">
                <Select value={form.transport} onChange={(e) => setForm({ ...form, transport: e.target.value })}>
                  <option value="stdio">STDIO</option>
                  <option value="http">Streamable HTTP</option>
                  <option value="sse">SSE</option>
                </Select>
              </Field>

              {form.transport === "stdio" ? (
                <>
                  <Field label="Command">
                    <Input value={form.command} onChange={(e) => setForm({ ...form, command: e.target.value })} placeholder="npx" />
                  </Field>
                  <Field label="Arguments" description='JSON array, e.g. ["-y","@modelcontextprotocol/server-filesystem","C:\\Docs"]'>
                    <textarea
                      value={form.args}
                      onChange={(e) => setForm({ ...form, args: e.target.value })}
                      rows={3}
                      className="w-full resize-none rounded-md border border-border bg-background px-3 py-2 font-mono text-xs outline-none focus:border-primary/50"
                      placeholder='["-y","@modelcontextprotocol/server-filesystem","C:\\Docs"]'
                    />
                  </Field>
                  <Field label="Working directory">
                    <Input value={form.workingDir} onChange={(e) => setForm({ ...form, workingDir: e.target.value })} placeholder="C:\\path" />
                  </Field>
                </>
              ) : (
                <Field label="URL">
                  <Input value={form.url} onChange={(e) => setForm({ ...form, url: e.target.value })} placeholder="https://example.com/mcp" />
                </Field>
              )}

              <Field label="Environment" description='JSON object of env vars (optional), e.g. {"API_KEY":"..."}'>
                <textarea
                  value={form.env}
                  onChange={(e) => setForm({ ...form, env: e.target.value })}
                  rows={2}
                  className="w-full resize-none rounded-md border border-border bg-background px-3 py-2 font-mono text-xs outline-none focus:border-primary/50"
                  placeholder='{"KEY":"value"}'
                />
              </Field>

              <Field label="Tool permission">
                <Select value={form.permission} onChange={(e) => setForm({ ...form, permission: e.target.value })}>
                  <option value="ask">Ask every time</option>
                  <option value="allow">Allow</option>
                  <option value="deny">Deny</option>
                </Select>
              </Field>

              <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-3 py-2.5">
                <div>
                  <p className="text-sm font-medium">Enabled</p>
                  <p className="text-xs text-muted-foreground">Available to the agent system</p>
                </div>
                <Toggle checked={form.enabled} onChange={(v) => setForm({ ...form, enabled: v })} />
              </div>
              <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-3 py-2.5">
                <div>
                  <p className="text-sm font-medium">Auto-connect</p>
                  <p className="text-xs text-muted-foreground">Connect on app startup</p>
                </div>
                <Toggle checked={form.autoConnect} onChange={(v) => setForm({ ...form, autoConnect: v })} />
              </div>
            </div>

            <footer className="flex items-center justify-end gap-2 border-t border-border px-5 py-3">
              <Button variant="ghost" size="sm" onClick={() => setEditorOpen(false)}>Cancel</Button>
              <Button size="sm" onClick={save} disabled={saving}>
                {saving ? <Loader2 size={14} className="animate-spin" /> : <Save size={14} />}
                {saving ? "Saving…" : editingId ? "Save changes" : "Add server"}
              </Button>
            </footer>
          </div>
        </div>
      )}
    </main>
  );
}

function Field({ label, description, children }: { label: string; description?: string; children: React.ReactNode }) {
  return (
    <div>
      <label className="block text-sm font-medium text-foreground">{label}</label>
      {description && <p className="mt-0.5 text-xs text-muted-foreground">{description}</p>}
      <div className="mt-1.5">{children}</div>
    </div>
  );
}