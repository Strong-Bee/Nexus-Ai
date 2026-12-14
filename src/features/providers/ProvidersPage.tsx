// Providers page: manage local/cloud providers with secure API keys.
import { useEffect, useState } from "react";
import {
  Globe,
  Plus,
  Pencil,
  Trash2,
  X,
  ArrowLeft,
  Save,
  CheckCircle2,
  XCircle,
  PlugZap,
  Star,
  Loader2,
  KeyRound,
} from "lucide-react";
import {
  createProvider,
  deleteProvider,
  listProviders,
  setDefaultProvider,
  testProviderConnection,
  testSavedProvider,
  toggleProvider,
  updateProvider,
  hasProviderKey,
  type ProviderRow,
  type ProviderTestResult,
} from "../../lib/api";
import { useProviderStore } from "../../stores/providerStore";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";
import { Select } from "../../components/ui/select";
import { Toggle } from "../../components/ui/toggle";
import { cn } from "../../lib/utils";

const TYPES: { value: string; label: string; kind: string; base: string }[] = [
  { value: "llamacpp", label: "llama.cpp", kind: "local", base: "http://127.0.0.1:8080/v1" },
  { value: "lmstudio", label: "LM Studio", kind: "local", base: "http://127.0.0.1:1234/v1" },
  { value: "ollama", label: "Ollama", kind: "local", base: "http://127.0.0.1:11434/v1" },
  { value: "openai", label: "OpenAI", kind: "cloud", base: "https://api.openai.com/v1" },
  { value: "anthropic", label: "Anthropic", kind: "cloud", base: "https://api.anthropic.com/v1" },
  { value: "gemini", label: "Google Gemini", kind: "cloud", base: "https://generativelanguage.googleapis.com/v1beta/openai" },
  { value: "openrouter", label: "OpenRouter", kind: "cloud", base: "https://openrouter.ai/api/v1" },
  { value: "custom", label: "Custom", kind: "custom", base: "" },
];

function typeMeta(t: string) {
  return TYPES.find((x) => x.value === t) ?? TYPES[7];
}

const EMPTY = { name: "", kind: "cloud", providerType: "openai", baseUrl: "", apiKey: "", enabled: true, isDefault: false };
type Form = typeof EMPTY;

export function ProvidersPage() {
  const { providers, loading, setProviders, setLoading } = useProviderStore();
  const [editorOpen, setEditorOpen] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [form, setForm] = useState<Form>(EMPTY);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<ProviderTestResult | null>(null);
  const [testing, setTesting] = useState(false);
  const [keySet, setKeySet] = useState(false);

  const refresh = async () => {
    setLoading(true);
    try {
      setProviders(await listProviders());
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

  const openNew = (type?: (typeof TYPES)[number]) => {
    setEditingId(null);
    setTestResult(null);
    setKeySet(false);
    const t = type ?? TYPES[3];
    setForm({ ...EMPTY, kind: t.kind, providerType: t.value, baseUrl: t.base });
    setEditorOpen(true);
  };

  const openEdit = async (p: ProviderRow) => {
    setEditingId(p.id);
    setTestResult(null);
    setForm({
      name: p.name,
      kind: p.kind,
      providerType: p.provider_type,
      baseUrl: p.base_url ?? "",
      apiKey: "",
      enabled: p.enabled === 1,
      isDefault: p.is_default === 1,
    });
    try {
      setKeySet(await hasProviderKey(p.id));
    } catch {
      setKeySet(false);
    }
    setEditorOpen(true);
  };

  const save = async () => {
    if (!form.name.trim()) {
      setError("Provider name is required.");
      return;
    }
    setSaving(true);
    try {
      if (editingId) {
        await updateProvider({
          id: editingId,
          name: form.name.trim(),
          kind: form.kind,
          providerType: form.providerType,
          baseUrl: form.baseUrl,
          apiKey: form.apiKey || undefined,
          enabled: form.enabled,
        });
        if (form.isDefault) await setDefaultProvider(editingId);
      } else {
        const { id } = await createProvider({
          name: form.name.trim(),
          kind: form.kind,
          providerType: form.providerType,
          baseUrl: form.baseUrl,
          apiKey: form.apiKey || undefined,
          isDefault: form.isDefault,
        });
        if (!form.isDefault && providers.length === 0) await setDefaultProvider(id);
      }
      setEditorOpen(false);
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const test = async () => {
    setTesting(true);
    setTestResult(null);
    try {
      setTestResult(await testProviderConnection(form.baseUrl, form.apiKey || undefined));
    } catch (e) {
      setTestResult({ ok: false, endpoint: form.baseUrl, status: null, latencyMs: 0, modelCount: null, error: String(e) });
    } finally {
      setTesting(false);
    }
  };

  const setType = (value: string) => {
    const t = typeMeta(value);
    setForm((f) => ({
      ...f,
      providerType: value,
      kind: t.kind,
      baseUrl: f.baseUrl || t.base,
    }));
  };

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">Providers</h1>
          <p className="text-xs text-muted-foreground">
            Connect local and cloud AI providers (OpenAI, Anthropic, Gemini, OpenRouter, …)
          </p>
        </div>
        <Button size="sm" onClick={() => openNew()}>
          <Plus size={14} /> Add provider
        </Button>
      </header>

      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto max-w-5xl space-y-4 px-6 py-5">
          {error && (
            <div className="rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">
              {error}
            </div>
          )}
          {loading && providers.length === 0 && (
            <div className="flex items-center justify-center py-10 text-sm text-muted-foreground">
              <Loader2 size={16} className="mr-2 animate-spin" /> Loading…
            </div>
          )}
          <div className="grid gap-2 sm:grid-cols-2">
            {providers.map((p) => (
              <ProviderCard
                key={p.id}
                provider={p}
                onEdit={() => openEdit(p)}
                onDelete={async () => {
                  await deleteProvider(p.id);
                  await refresh();
                }}
                onToggle={async () => {
                  await toggleProvider(p.id, p.enabled !== 1);
                  await refresh();
                }}
                onDefault={async () => {
                  await setDefaultProvider(p.id);
                  await refresh();
                }}
                onTest={async () => {
                  try {
                    const r = await testSavedProvider(p.id);
                    await refresh();
                    return r;
                  } catch (e) {
                    return { ok: false, endpoint: p.base_url ?? "", status: null, latencyMs: 0, modelCount: null, error: String(e) } as ProviderTestResult;
                  }
                }}
              />
            ))}
          </div>
        </div>
      </div>

      {editorOpen && (
        <div className="fixed inset-0 z-40 flex justify-end">
          <div className="absolute inset-0 bg-black/50" onClick={() => setEditorOpen(false)} />
          <div className="relative flex h-full w-[480px] max-w-full flex-col border-l border-border bg-background shadow-xl">
            <header className="flex items-center justify-between border-b border-border px-5 py-3.5">
              <div className="flex items-center gap-2">
                <button onClick={() => setEditorOpen(false)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer">
                  <ArrowLeft size={16} />
                </button>
                <h2 className="text-sm font-semibold">{editingId ? "Edit provider" : "Add provider"}</h2>
              </div>
              <button onClick={() => setEditorOpen(false)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer">
                <X size={16} />
              </button>
            </header>

            <div className="flex-1 space-y-4 overflow-y-auto px-5 py-4">
              <Field label="Name">
                <Input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="e.g. OpenAI GPT" />
              </Field>
              <Field label="Provider type">
                <Select value={form.providerType} onChange={(e) => setType(e.target.value)}>
                  {TYPES.map((t) => (
                    <option key={t.value} value={t.value}>{t.label}</option>
                  ))}
                </Select>
              </Field>
              <Field label="Base URL" description="OpenAI-compatible endpoint (include /v1)">
                <Input value={form.baseUrl} onChange={(e) => setForm({ ...form, baseUrl: e.target.value })} placeholder="https://api.example.com/v1" />
              </Field>
              <Field label="API key" description={keySet ? "A key is already stored. Leave blank to keep it." : "Stored securely in the OS credential store."}>
                <div className="flex gap-2">
                  <Input type="password" value={form.apiKey} onChange={(e) => setForm({ ...form, apiKey: e.target.value })} placeholder="sk-… (optional)" autoComplete="off" />
                  <div className="flex shrink-0 items-center gap-1 rounded-md border border-border px-2 text-[11px] text-muted-foreground">
                    <KeyRound size={12} /> {keySet ? "set" : "none"}
                  </div>
                </div>
              </Field>

              <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-3 py-2.5">
                <div>
                  <p className="text-sm font-medium">Enabled</p>
                  <p className="text-xs text-muted-foreground">Available for chat</p>
                </div>
                <Toggle checked={form.enabled} onChange={(v) => setForm({ ...form, enabled: v })} />
              </div>
              <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-3 py-2.5">
                <div>
                  <p className="text-sm font-medium">Default provider</p>
                  <p className="text-xs text-muted-foreground">Used by default for new chats</p>
                </div>
                <Toggle checked={form.isDefault} onChange={(v) => setForm({ ...form, isDefault: v })} />
              </div>

              <div>
                <Button variant="outline" size="sm" onClick={test} disabled={testing}>
                  {testing ? <Loader2 size={14} className="animate-spin" /> : <PlugZap size={14} />}
                  Test connection
                </Button>
                {testResult && (
                  <div className={cn("mt-2 rounded-md border px-3 py-2 text-xs", testResult.ok ? "border-accent/30 bg-accent/10 text-accent" : "border-destructive/30 bg-destructive/10 text-destructive")}>
                    <div className="flex items-center gap-1.5 font-medium">
                      {testResult.ok ? <CheckCircle2 size={13} /> : <XCircle size={13} />}
                      {testResult.ok ? "Connection successful" : "Connection failed"}
                    </div>
                    <div className="mt-1 font-mono text-[11px] opacity-90">
                      {testResult.status != null && <div>HTTP {testResult.status}</div>}
                      {testResult.ok && <div>{testResult.latencyMs} ms{testResult.modelCount != null ? ` · ${testResult.modelCount} model${testResult.modelCount === 1 ? "" : "s"}` : ""}</div>}
                      {testResult.error && <div className="break-words">{testResult.error}</div>}
                    </div>
                  </div>
                )}
              </div>
            </div>

            <footer className="flex items-center justify-end gap-2 border-t border-border px-5 py-3">
              <Button variant="ghost" size="sm" onClick={() => setEditorOpen(false)}>Cancel</Button>
              <Button size="sm" onClick={save} disabled={saving}>
                {saving ? <Loader2 size={14} className="animate-spin" /> : <Save size={14} />}
                {saving ? "Saving…" : editingId ? "Save changes" : "Add provider"}
              </Button>
            </footer>
          </div>
        </div>
      )}
    </main>
  );
}

function ProviderCard({
  provider,
  onEdit,
  onDelete,
  onToggle,
  onDefault,
  onTest,
}: {
  provider: ProviderRow;
  onEdit: () => void;
  onDelete: () => void;
  onToggle: () => void;
  onDefault: () => void;
  onTest: () => Promise<ProviderTestResult>;
}) {
  const [test, setTest] = useState<ProviderTestResult | null>(null);
  const [testing, setTesting] = useState(false);
  const meta = typeMeta(provider.provider_type);
  const disabled = provider.enabled !== 1;

  return (
    <div className={cn("rounded-xl border bg-surface p-4", provider.is_default === 1 ? "border-primary/50" : "border-border", disabled && "opacity-60")}>
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary/15 text-primary">
            <Globe size={16} />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-1.5">
              <p className="truncate text-sm font-semibold">{provider.name}</p>
              {provider.is_default === 1 && <span className="rounded bg-primary/15 px-1.5 py-0.5 text-[9px] text-primary">default</span>}
            </div>
            <p className="text-[11px] text-muted-foreground">{meta.label} · {provider.kind}</p>
          </div>
        </div>
        <div className="flex items-center gap-1">
          <button onClick={onDefault} title="Set default" className={cn("flex h-7 w-7 items-center justify-center rounded-md cursor-pointer", provider.is_default === 1 ? "text-primary" : "text-muted-foreground hover:bg-surface-2")}>
            <Star size={13} />
          </button>
          <button onClick={onEdit} title="Edit" className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 hover:text-foreground cursor-pointer">
            <Pencil size={13} />
          </button>
          <button onClick={onDelete} title="Delete" className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 hover:text-destructive cursor-pointer">
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      <p className="mt-2 truncate font-mono text-[11px] text-muted-foreground">{provider.base_url ?? "—"}</p>

      <div className="mt-2 flex items-center justify-between">
        <button
          onClick={async () => {
            setTesting(true);
            setTest(await onTest());
            setTesting(false);
          }}
          disabled={testing}
          className="flex items-center gap-1 rounded-md border border-border px-2 py-1 text-[11px] text-muted-foreground hover:bg-surface-2 hover:text-foreground cursor-pointer"
        >
          {testing ? <Loader2 size={11} className="animate-spin" /> : <PlugZap size={11} />} Test
        </button>
        <div className="flex items-center gap-2">
          <Toggle checked={!disabled} onChange={onToggle} />
        </div>
      </div>
      {test && (
        <p className={cn("mt-1.5 text-[11px]", test.ok ? "text-accent" : "text-destructive")}>
          {test.ok ? `OK · ${test.latencyMs}ms` : `Failed${test.status ? ` (HTTP ${test.status})` : ""}`}
        </p>
      )}
    </div>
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