// Settings page: sectioned navigation with real persistence to SQLite.
import { useEffect, useState } from "react";
import {
  Activity,
  Bot,
  CheckCircle2,
  Cpu,
  Database,
  Globe,
  Languages,
  Loader2,
  Network,
  Palette,
  PlugZap,
  Save,
  Server,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Check,
  XCircle,
} from "lucide-react";
import { useSettingsStore, applyTheme } from "../../stores/settingsStore";
import { getAppInfo, healthCheck, testProviderConnection, type ProviderTestResult, defaultModelsDirectory } from "../../lib/api";
import { pickDirectory } from "../../lib/dialog";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";
import { Toggle } from "../../components/ui/toggle";
import { cn } from "../../lib/utils";
import {
  SectionCard,
  SelectSetting,
  NumberSetting,
  TextSetting,
  ToggleSetting,
  SettingRow,
} from "./controls";

type SectionId =
  | "general"
  | "appearance"
  | "language"
  | "models"
  | "providers"
  | "mcp"
  | "agents"
  | "server"
  | "hardware"
  | "storage"
  | "security"
  | "diagnostics";

const SECTIONS: { id: SectionId; label: string; icon: typeof SlidersHorizontal }[] = [
  { id: "general", label: "General", icon: SlidersHorizontal },
  { id: "appearance", label: "Appearance", icon: Palette },
  { id: "language", label: "Language", icon: Languages },
  { id: "models", label: "Model settings", icon: Bot },
  { id: "providers", label: "Providers", icon: Globe },
  { id: "mcp", label: "MCP", icon: Network },
  { id: "agents", label: "Agents", icon: Sparkles },
  { id: "server", label: "API server", icon: Server },
  { id: "hardware", label: "Hardware", icon: Cpu },
  { id: "storage", label: "Storage", icon: Database },
  { id: "security", label: "Security", icon: ShieldCheck },
  { id: "diagnostics", label: "Diagnostics", icon: Activity },
];

export function SettingsPage() {
  const { load, save, saving, dirty, error } = useSettingsStore();
  const [active, setActive] = useState<SectionId>("general");

  useEffect(() => {
    load().then(() => {
      applyTheme(useSettingsStore.getState().values["app.theme"] ?? "dark");
    });
  }, [load]);

  const dirtyCount = Object.keys(dirty).length;

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">Settings</h1>
          <p className="text-xs text-muted-foreground">Configure NEXUS AI Desktop</p>
        </div>
        <div className="flex items-center gap-3">
          {error && <span className="text-xs text-destructive">Save failed</span>}
          <span className="text-xs text-muted-foreground">
            {dirtyCount ? `${dirtyCount} unsaved change${dirtyCount > 1 ? "s" : ""}` : "All changes saved"}
          </span>
          <Button size="sm" onClick={() => save()} disabled={!dirtyCount || saving}>
            <Save size={14} /> {saving ? "Saving…" : "Save changes"}
          </Button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1">
        {/* Section nav */}
        <nav className="w-56 shrink-0 overflow-y-auto border-r border-border py-3">
          {SECTIONS.map(({ id, label, icon: Icon }) => (
            <button
              key={id}
              onClick={() => setActive(id)}
              className={cn(
                "flex w-full items-center gap-2.5 px-5 py-2 text-sm transition-colors cursor-pointer",
                active === id
                  ? "border-r-2 border-primary bg-surface-2/60 text-foreground"
                  : "text-muted-foreground hover:bg-surface-2/40 hover:text-foreground"
              )}
            >
              <Icon size={15} />
              {label}
            </button>
          ))}
        </nav>

        {/* Content */}
        <div className="min-w-0 flex-1 overflow-y-auto px-6 py-5">
          <div className="mx-auto max-w-3xl space-y-5">
            {active === "general" && <GeneralSection />}
            {active === "appearance" && <AppearanceSection />}
            {active === "language" && <LanguageSection />}
            {active === "models" && <ModelsSection />}
            {active === "providers" && <ProvidersSection />}
            {active === "mcp" && <McpSection />}
            {active === "agents" && <AgentsSection />}
            {active === "server" && <ServerSection />}
            {active === "hardware" && <HardwareSection />}
            {active === "storage" && <StorageSection />}
            {active === "security" && <SecuritySection />}
            {active === "diagnostics" && <DiagnosticsSection />}
          </div>
        </div>
      </div>
    </main>
  );
}

// ---------------------------------------------------------------------------
// Sections
// ---------------------------------------------------------------------------

function GeneralSection() {
  const [info, setInfo] = useState<{ version: string; tauriVersion: string; dataDir: string } | null>(null);
  useEffect(() => {
    getAppInfo()
      .then((i) => setInfo({ version: i.version, tauriVersion: i.tauriVersion, dataDir: i.dataDir }))
      .catch(() => {});
  }, []);

  return (
    <>
      <SectionCard title="Application" description="General information about this installation">
        <SettingRow label="Application name">
          <span className="text-sm text-muted-foreground">NEXUS AI Desktop</span>
        </SettingRow>
        <SettingRow label="Version">
          <span className="font-mono text-sm text-muted-foreground">{info?.version ?? "0.1.0"}</span>
        </SettingRow>
        <SettingRow label="Tauri runtime">
          <span className="font-mono text-sm text-muted-foreground">{info?.tauriVersion ?? "2.x"}</span>
        </SettingRow>
        <SettingRow label="Data directory" description="Where conversations and settings are stored">
          <span className="truncate text-right font-mono text-xs text-muted-foreground">
            {info?.dataDir ?? "—"}
          </span>
        </SettingRow>
      </SectionCard>

      <SectionCard title="Startup" description="Behaviour when the application launches">
        <ToggleSetting
          settingKey="app.auto_start_server"
          label="Auto-start inference server"
          description="Launch the local llama-server automatically when a default model is set"
        />
        <ToggleSetting
          settingKey="app.auto_connect_mcp"
          label="Auto-connect MCP servers"
          description="Connect enabled MCP servers on startup"
          defaultValue="true"
        />
      </SectionCard>
    </>
  );
}

function AppearanceSection() {
  const theme = useSettingsStore((s) => s.values["app.theme"] ?? "dark");
  const set = useSettingsStore((s) => s.set);

  const themes = [
    { value: "dark", label: "Dark", swatch: "bg-[#0f1115] border-[#2a3038]" },
    { value: "light", label: "Light", swatch: "bg-[#f7f8fa] border-[#e2e6ec]" },
    { value: "system", label: "System", swatch: "bg-gradient-to-br from-[#0f1115] to-[#f7f8fa] border-[#2a3038]" },
  ];

  return (
    <SectionCard title="Theme" description="Choose how NEXUS AI looks">
      <div className="grid grid-cols-3 gap-3 py-4">
        {themes.map((t) => (
          <button
            key={t.value}
            onClick={() => set("app.theme", t.value)}
            className={cn(
              "flex flex-col items-center gap-2 rounded-lg border-2 p-3 transition-colors cursor-pointer",
              theme === t.value ? "border-primary" : "border-border hover:border-border-2"
            )}
          >
            <span className={cn("h-12 w-full rounded-md border", t.swatch)} />
            <span className="flex items-center gap-1 text-xs font-medium">
              {theme === t.value && <Check size={12} className="text-primary" />}
              {t.label}
            </span>
          </button>
        ))}
      </div>
      <SettingRow label="Reduce motion" description="Disable non-essential animations">
        <ToggleSettingInner settingKey="app.reduce_motion" />
      </SettingRow>
    </SectionCard>
  );
}

function LanguageSection() {
  return (
    <SectionCard title="Language" description="Interface language">
      <SelectSetting
        settingKey="app.language"
        label="Display language"
        description="Language used across the interface"
        options={[
          { value: "en", label: "English" },
          { value: "id", label: "Bahasa Indonesia" },
          { value: "es", label: "Español" },
          { value: "fr", label: "Français" },
          { value: "de", label: "Deutsch" },
          { value: "ja", label: "日本語" },
          { value: "zh", label: "中文" },
        ]}
      />
    </SectionCard>
  );
}

function ModelsSection() {
  return (
    <>
      <SectionCard title="Model storage" description="Where GGUF models are stored and scanned">
        <ModelsDirectoryRow />
      </SectionCard>

      <SectionCard title="Local inference server" description="llama.cpp server connection">
        <TextSetting
          settingKey="llama.server.host"
          label="Host"
          description="Bind address for the local inference server"
          placeholder="127.0.0.1"
        />
        <NumberSetting
          settingKey="llama.server.port"
          label="Port"
          description="Port the OpenAI-compatible endpoint listens on"
          placeholder="8080"
          min={1}
          max={65535}
        />
        <TextSetting
          settingKey="llama.server.executable"
          label="llama-server executable"
          description="Absolute path to llama-server (.exe). Leave empty to auto-detect on PATH."
          placeholder="C:\\llama.cpp\\llama-server.exe"
        />
        <TextSetting
          settingKey="llama.model.default"
          label="Default model (auto-start)"
          description="Absolute path to the GGUF loaded automatically at launch. Leave empty to auto-detect from the models directory."
          placeholder="C:\\Users\\You\\models\\model.gguf"
        />
      </SectionCard>

      <SectionCard title="Generation defaults" description="Default sampling parameters">
        <NumberSetting
          settingKey="llama.model.context_size"
          label="Context size"
          description="Maximum tokens in the context window"
          placeholder="8192"
          min={512}
          step={512}
        />
        <NumberSetting
          settingKey="llama.model.temperature"
          label="Temperature"
          description="Higher = more creative, lower = more focused"
          placeholder="0.7"
          min={0}
          max={2}
          step={0.1}
        />
        <NumberSetting
          settingKey="llama.model.top_p"
          label="Top-P"
          description="Nucleus sampling probability mass"
          placeholder="0.9"
          min={0}
          max={1}
          step={0.05}
        />
        <NumberSetting
          settingKey="llama.model.top_k"
          label="Top-K"
          description="Limit sampling to the K most likely tokens (0 = disabled)"
          placeholder="40"
          min={0}
        />
        <NumberSetting
          settingKey="llama.model.repeat_penalty"
          label="Repeat penalty"
          description="Penalize repeated tokens"
          placeholder="1.1"
          min={0.9}
          max={2}
          step={0.05}
        />
      </SectionCard>
    </>
  );
}

function ProvidersSection() {
  const baseUrl = useSettingsStore((s) => s.values["providers.default_base_url"] ?? "");
  const set = useSettingsStore((s) => s.set);
  const [apiKey, setApiKey] = useState("");
  const [testing, setTesting] = useState(false);
  const [result, setResult] = useState<ProviderTestResult | null>(null);
  const [inputError, setInputError] = useState<string | null>(null);

  const presets = [
    { label: "OpenAI", url: "https://api.openai.com/v1" },
    { label: "OpenRouter", url: "https://openrouter.ai/api/v1" },
    { label: "Ollama", url: "http://localhost:11434/v1" },
    { label: "LM Studio", url: "http://localhost:1234/v1" },
    { label: "llama.cpp", url: "http://127.0.0.1:8080/v1" },
  ];

  const runTest = async () => {
    setInputError(null);
    setResult(null);
    if (!baseUrl.trim()) {
      setInputError("Enter a base URL first.");
      return;
    }
    setTesting(true);
    try {
      const res = await testProviderConnection(baseUrl.trim(), apiKey.trim() || undefined);
      setResult(res);
    } catch (e) {
      setResult({
        ok: false,
        endpoint: baseUrl.trim(),
        status: null,
        latencyMs: 0,
        modelCount: null,
        error: String(e),
      });
    } finally {
      setTesting(false);
    }
  };

  return (
    <>
      <SectionCard title="Providers" description="Connect to OpenAI-compatible endpoints (local or cloud)">
        <div className="py-3.5">
          <p className="text-sm font-medium text-foreground">Presets</p>
          <p className="mt-0.5 text-xs text-muted-foreground">
            Quickly fill the base URL for a known provider
          </p>
          <div className="mt-2 flex flex-wrap gap-1.5">
            {presets.map((p) => (
              <button
                key={p.label}
                onClick={() => set("providers.default_base_url", p.url)}
                className={cn(
                  "rounded-md border px-2.5 py-1 text-xs transition-colors cursor-pointer",
                  baseUrl === p.url
                    ? "border-primary/50 bg-primary/10 text-primary"
                    : "border-border text-muted-foreground hover:bg-surface-2 hover:text-foreground"
                )}
              >
                {p.label}
              </button>
            ))}
          </div>
        </div>

        <TextSetting
          settingKey="providers.default_base_url"
          label="Base URL"
          description="OpenAI-compatible endpoint (must include /v1 for most providers)"
          placeholder="https://api.example.com/v1"
        />
        <NumberSetting
          settingKey="providers.timeout_seconds"
          label="Request timeout"
          description="Seconds before a provider request times out"
          placeholder="120"
          min={5}
        />
      </SectionCard>

      <SectionCard title="Connection test" description="Verify the endpoint is reachable and returns models">
        <div className="space-y-3 py-4">
          <div>
            <label className="block text-sm font-medium text-foreground">API key (optional)</label>
            <p className="mt-0.5 text-xs text-muted-foreground">
              Used only for this test and never stored. Local providers usually need no key.
            </p>
            <div className="mt-2 flex gap-2">
              <Input
                type="password"
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                placeholder="sk-… (optional)"
                autoComplete="off"
              />
              <Button onClick={runTest} disabled={testing} className="shrink-0">
                {testing ? <Loader2 size={14} className="animate-spin" /> : <PlugZap size={14} />}
                {testing ? "Testing…" : "Test connection"}
              </Button>
            </div>
          </div>

          <div className="rounded-md border border-border bg-background px-3 py-2 text-xs">
            <span className="text-muted-foreground">Endpoint: </span>
            <span className="font-mono text-foreground">{baseUrl || "—"}</span>
          </div>

          {inputError && (
            <div className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive">
              {inputError}
            </div>
          )}

          {result && (
            <div
              className={cn(
                "rounded-md border px-3 py-2.5 text-xs",
                result.ok
                  ? "border-accent/30 bg-accent/10 text-accent"
                  : "border-destructive/30 bg-destructive/10 text-destructive"
              )}
            >
              <div className="flex items-center gap-1.5 font-medium">
                {result.ok ? <CheckCircle2 size={14} /> : <XCircle size={14} />}
                {result.ok ? "Connection successful" : "Connection failed"}
              </div>
              <div className="mt-1 space-y-0.5 font-mono text-[11px] opacity-90">
                <div>endpoint: {result.endpoint}</div>
                {result.status != null && <div>status: HTTP {result.status}</div>}
                {result.ok && <div>latency: {result.latencyMs} ms</div>}
                {result.modelCount != null && <div>models: {result.modelCount}</div>}
                {result.error && <div className="break-words">error: {result.error}</div>}
              </div>
            </div>
          )}
        </div>
      </SectionCard>
    </>
  );
}

function McpSection() {
  return (
    <SectionCard
      title="Model Context Protocol"
      description="MCP client configuration (Phase 4)"
    >
      <ToggleSetting
        settingKey="mcp.require_approval"
        label="Require approval for tool execution"
        description="Ask before running any MCP tool that can modify data"
        defaultValue="true"
      />
      <ToggleSetting
        settingKey="mcp.auto_reconnect"
        label="Auto-reconnect servers"
        description="Reconnect dropped MCP servers automatically"
        defaultValue="true"
      />
      <NumberSetting
        settingKey="mcp.timeout_seconds"
        label="Tool timeout"
        description="Max seconds a tool execution may run"
        placeholder="60"
        min={1}
      />
    </SectionCard>
  );
}

function AgentsSection() {
  return (
    <SectionCard title="Agents" description="Defaults for the agent execution engine (Phase 5)">
      <NumberSetting
        settingKey="agents.max_iterations"
        label="Max iterations"
        description="Upper bound on reasoning/tool steps per task"
        placeholder="10"
        min={1}
        max={100}
      />
      <SelectSetting
        settingKey="agents.default_permission"
        label="Default permission"
        description="How autonomous tool use is authorized"
        options={[
          { value: "ask", label: "Ask every time" },
          { value: "allow", label: "Allow" },
          { value: "deny", label: "Deny" },
        ]}
      />
      <ToggleSetting
        settingKey="agents.allow_autonomous"
        label="Allow autonomous mode"
        description="Permit unrestricted multi-step execution (use with care)"
      />
    </SectionCard>
  );
}

function ServerSection() {
  const enabled = useSettingsStore((s) => s.values["api.server.enabled"] === "true");
  return (
    <SectionCard
      title="Local API server"
      description="OpenAI-compatible HTTP server. Disabled by default; localhost-only."
    >
      <ToggleSetting
        settingKey="api.server.enabled"
        label="Enable local API server"
        description="Expose /v1/chat/completions on the local machine"
      />
      <NumberSetting
        settingKey="api.server.port"
        label="Port"
        description="Does not apply to the inference server port above"
        placeholder="8081"
        min={1}
        max={65535}
      />
      <ToggleSetting
        settingKey="api.server.require_auth"
        label="Require API key"
        description="Reject requests without a valid bearer token"
      />
      <ToggleSetting
        settingKey="api.server.cors"
        label="Enable CORS"
        description="Allow cross-origin requests (use only if needed)"
      />
      {enabled && (
        <div className="py-3 text-xs text-warning">
          ⚠ The server binds to 127.0.0.1 only. Never expose it to public interfaces without
          explicit configuration.
        </div>
      )}
    </SectionCard>
  );
}

function HardwareSection() {
  const profile = useSettingsStore((s) => s.values["app.hardware_profile"] ?? "balanced");
  return (
    <SectionCard title="Hardware profile" description="Optimize resource usage for this machine">
      <div className="grid grid-cols-3 gap-3 py-4">
        {[
          { value: "low", label: "Low-End", desc: "Minimal RAM, CPU only" },
          { value: "balanced", label: "Balanced", desc: "Good trade-off" },
          { value: "performance", label: "Performance", desc: "Max GPU offload" },
        ].map((p) => (
          <HardwareProfileButton
            key={p.value}
            value={p.value}
            label={p.label}
            desc={p.desc}
            active={profile === p.value}
          />
        ))}
      </div>
      <NumberSetting
        settingKey="hardware.gpu_layers"
        label="GPU layers"
        description="Layers offloaded to GPU (-1 = auto, 0 = CPU only)"
        placeholder="0"
      />
      <NumberSetting
        settingKey="hardware.cpu_threads"
        label="CPU threads"
        description="Thread count for inference (0 = auto)"
        placeholder="0"
      />
      <NumberSetting
        settingKey="hardware.batch_size"
        label="Batch size"
        description="Prompt processing batch size"
        placeholder="512"
        min={1}
      />
    </SectionCard>
  );
}

function StorageSection() {
  return (
    <SectionCard title="Storage" description="Database and data files">
      <SettingRow label="Database" description="SQLite with WAL journaling, stored in the data directory">
        <span className="text-xs text-muted-foreground">nexus-ai.db</span>
      </SettingRow>
      <SettingRow label="Export data" description="Export all conversations and settings as JSON (Phase 8)">
        <Button variant="outline" size="sm" disabled>
          Export
        </Button>
      </SettingRow>
      <SettingRow label="Import data" description="Restore from a previously exported archive (Phase 8)">
        <Button variant="outline" size="sm" disabled>
          Import
        </Button>
      </SettingRow>
      <SettingRow label="Clear all conversations" description="Permanently delete every conversation" danger>
        <Button variant="destructive" size="sm" disabled>
          Clear
        </Button>
      </SettingRow>
    </SectionCard>
  );
}

function SecuritySection() {
  return (
    <SectionCard title="Security" description="Permissions and sandboxing">
      <ToggleSetting
        settingKey="security.require_tool_approval"
        label="Require tool approval"
        description="Prompt before executing any tool with side effects"
        defaultValue="true"
      />
      <ToggleSetting
        settingKey="security.fs_sandbox"
        label="Filesystem sandbox"
        description="Restrict file access to configured project directories"
        defaultValue="true"
      />
      <ToggleSetting
        settingKey="security.audit_log"
        label="Audit log"
        description="Record tool executions for review"
        defaultValue="true"
      />
      <SettingRow label="Secrets" description="API keys are stored in the OS credential store, never in the database">
        <span className="text-xs text-muted-foreground">OS keychain</span>
      </SettingRow>
    </SectionCard>
  );
}

function DiagnosticsSection() {
  const [health, setHealth] = useState<string>("unknown");
  const [checking, setChecking] = useState(false);

  const runCheck = async () => {
    setChecking(true);
    try {
      const res = await healthCheck();
      setHealth(res.status === "ok" ? "ok" : `unexpected: ${res.status}`);
    } catch (e) {
      setHealth(`error: ${String(e)}`);
    } finally {
      setChecking(false);
    }
  };

  return (
    <>
      <SectionCard title="Health" description="Backend and database connectivity">
        <SettingRow label="Backend health" description="Checks the Rust backend and SQLite connection">
          <div className="flex items-center gap-2">
            <span
              className={cn(
                "text-xs font-mono",
                health === "ok" ? "text-accent" : health === "unknown" ? "text-muted-foreground" : "text-destructive"
              )}
            >
              {health}
            </span>
            <Button variant="outline" size="sm" onClick={runCheck} disabled={checking}>
              {checking ? "Checking…" : "Run check"}
            </Button>
          </div>
        </SettingRow>
      </SectionCard>

      <SectionCard title="Logging" description="Diagnostics output">
        <SelectSetting
          settingKey="logs.level"
          label="Log level"
          description="Verbosity of backend logs"
          options={[
            { value: "error", label: "Error" },
            { value: "warn", label: "Warn" },
            { value: "info", label: "Info" },
            { value: "debug", label: "Debug" },
            { value: "trace", label: "Trace" },
          ]}
        />
        <ToggleSetting
          settingKey="monitoring.enabled"
          label="System monitoring"
          description="Collect CPU/RAM/VRAM metrics (Phase 7)"
          defaultValue="true"
        />
      </SectionCard>
    </>
  );
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

function ModelsDirectoryRow() {
  const dir = useSettingsStore((s) => s.values["models.directory"] ?? "");
  const set = useSettingsStore((s) => s.set);
  const [busy, setBusy] = useState(false);

  const browse = async () => {
    const picked = await pickDirectory("Select models folder");
    if (picked) set("models.directory", picked);
  };

  const useDefault = async () => {
    setBusy(true);
    try {
      const d = await defaultModelsDirectory();
      set("models.directory", d);
    } catch {
      // ignore — browser without Tauri
    } finally {
      setBusy(false);
    }
  };

  return (
    <SettingRow
      label="Models directory"
      description="Folder scanned for .gguf files. Choose any location on your disk."
      htmlFor="models-directory"
    >
      <div className="flex w-full flex-col gap-1.5">
        <div className="flex gap-1.5">
          <Input
            id="models-directory"
            value={dir}
            onChange={(e) => set("models.directory", e.target.value)}
            placeholder="C:\\Users\\You\\models"
          />
          <Button variant="outline" size="sm" className="shrink-0" onClick={browse}>
            Browse…
          </Button>
        </div>
        <div className="flex justify-end">
          <button
            onClick={useDefault}
            disabled={busy}
            className="text-[11px] text-primary hover:underline cursor-pointer disabled:opacity-50"
          >
            Use default location
          </button>
        </div>
      </div>
    </SettingRow>
  );
}

function ToggleSettingInner({ settingKey }: { settingKey: string }) {
  const value = useSettingsStore((s) => s.values[settingKey] ?? "false");
  const set = useSettingsStore((s) => s.set);
  return (
    <Toggle
      checked={value === "true"}
      onChange={(v) => set(settingKey, String(v))}
    />
  );
}

function HardwareProfileButton({
  value,
  label,
  desc,
  active,
}: {
  value: string;
  label: string;
  desc: string;
  active: boolean;
}) {
  const set = useSettingsStore((s) => s.set);
  return (
    <button
      onClick={() => set("app.hardware_profile", value)}
      className={cn(
        "flex flex-col items-start gap-1 rounded-lg border-2 px-3 py-2.5 text-left transition-colors cursor-pointer",
        active ? "border-primary bg-primary/5" : "border-border hover:border-border-2"
      )}
    >
      <span className="flex items-center gap-1 text-xs font-semibold">
        {active && <Check size={12} className="text-primary" />}
        {label}
      </span>
      <span className="text-[11px] text-muted-foreground">{desc}</span>
    </button>
  );
}