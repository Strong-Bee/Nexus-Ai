// Model Library: scan directories for GGUF files, inspect, import, load/unload.
import { useEffect, useState } from "react";
import {
  AlertTriangle,
  Box,
  Cpu,
  Download,
  FolderOpen,
  HardDrive,
  Loader2,
  Play,
  RefreshCw,
  Square,
  Trash2,
} from "lucide-react";
import {
  deleteModel,
  importModel,
  inferenceServerStart,
  inferenceServerStop,
  inferenceStatus,
  listModels,
  loadModel,
  scanModelDirectories,
  unloadModel,
  type GgufEntry,
} from "../../lib/api";
import { cn, formatBytes } from "../../lib/utils";
import { pickDirectory } from "../../lib/dialog";
import { Button } from "../../components/ui/button";
import { useModelStore } from "../../stores/modelStore";
import { useSettingsStore } from "../../stores/settingsStore";
import { ModelDownloads } from "./ModelDownloads";

export function ModelLibrary() {
  const {
    scanned,
    imported,
    loading,
    scanning,
    error,
    setScanned,
    setImported,
    setLoading,
    setScanning,
    setError,
    setLoadState,
    activeModelPath,
    serverStatus,
    setServerStatus,
    setActiveModelPath,
  } = useModelStore();

  const [directories, setDirectories] = useState<string>("");
  const [dirLoaded, setDirLoaded] = useState(false);
  const [tab, setTab] = useState<"library" | "download">("library");

  // Load imported models + server status + configured models directory on mount.
  useEffect(() => {
    refreshImported();
    refreshStatus();
    useSettingsStore
      .getState()
      .load()
      .then(() => {
        const dir = useSettingsStore.getState().values["models.directory"] ?? "";
        if (dir) setDirectories(dir);
        setDirLoaded(true);
      })
      .catch(() => setDirLoaded(true));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const browseDirectory = async () => {
    const picked = await pickDirectory("Select models folder");
    if (!picked) return;
    // Append the picked folder if not already present.
    setDirectories((prev) => {
      const parts = prev
        .split(/[\n;]+/)
        .map((d) => d.trim())
        .filter(Boolean);
      if (!parts.includes(picked)) parts.push(picked);
      return parts.join("\n");
    });
  };

  const refreshImported = async () => {
    setLoading(true);
    try {
      const models = await listModels();
      setImported(models);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const refreshStatus = async () => {
    try {
      const status = await inferenceStatus();
      setServerStatus(status.server);
    } catch {
      // ignore — status is best-effort
    }
  };

  const handleScan = async () => {
    const dirs = directories
      .split(/[\n;]+/)
      .map((d) => d.trim())
      .filter(Boolean);
    if (!dirs.length) {
      setError("Enter at least one directory path to scan.");
      return;
    }
    setScanning(true);
    setError(null);
    try {
      const result = await scanModelDirectories(dirs);
      setScanned(result.models);
      if (result.errors.length) {
        setError(`${result.errors.length} file(s) could not be read.`);
      }
      // Remember the primary directory for next time.
      useSettingsStore
        .getState()
        .set("models.directory", dirs[0]);
      useSettingsStore.getState().save().catch(() => {});
    } catch (e) {
      setError(String(e));
    } finally {
      setScanning(false);
    }
  };

  const handleImport = async (entry: GgufEntry) => {
    try {
      await importModel({ path: entry.path, displayName: entry.name ?? entry.fileName });
      await refreshImported();
    } catch (e) {
      setError(String(e));
    }
  };

  const handleLoad = async (modelId: string, path: string) => {
    setLoadState(modelId, "loading");
    try {
      await loadModel({ modelId });
      setActiveModelPath(path);
      setLoadState(modelId, "loaded");
      // Remember this model for auto-start on next launch.
      useSettingsStore.getState().set("llama.model.default", path);
      useSettingsStore.getState().save().catch(() => {});
      await refreshStatus();
    } catch (e) {
      setLoadState(modelId, "error");
      setError(String(e));
    }
  };

  const handleUnload = async () => {
    try {
      await unloadModel();
      setActiveModelPath(null);
      await refreshStatus();
    } catch (e) {
      setError(String(e));
    }
  };

  const handleServer = async (start: boolean) => {
    try {
      if (start) {
        await inferenceServerStart();
      } else {
        await inferenceServerStop();
      }
      await refreshStatus();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">Model Library</h1>
          <p className="text-xs text-muted-foreground">
            Import and manage GGUF models for local inference
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline" size="sm" onClick={refreshImported} disabled={loading}>
            <RefreshCw size={14} className={cn(loading && "animate-spin")} />
            Refresh
          </Button>
          {serverStatusIsRunning(serverStatus) ? (
            <Button variant="destructive" size="sm" onClick={handleUnload}>
              <Square size={13} /> Unload
            </Button>
          ) : (
            <Button variant="secondary" size="sm" onClick={() => handleServer(true)}>
              <Play size={13} /> Start server
            </Button>
          )}
        </div>
      </header>

      {/* Library / Download tabs */}
      <div className="flex gap-1 border-b border-border px-6 py-2">
        <button
          onClick={() => setTab("library")}
          className={cn(
            "rounded-md px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer",
            tab === "library"
              ? "bg-primary/15 text-primary"
              : "text-muted-foreground hover:text-foreground"
          )}
        >
          Library
        </button>
        <button
          onClick={() => setTab("download")}
          className={cn(
            "flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer",
            tab === "download"
              ? "bg-primary/15 text-primary"
              : "text-muted-foreground hover:text-foreground"
          )}
        >
          <Download size={13} /> Download models
        </button>
      </div>

      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto max-w-5xl space-y-6 px-6 py-5">
          {tab === "download" && <ModelDownloads onImported={refreshImported} />}
          {tab === "library" && (
            <>
          {error && (
            <div className="flex items-start gap-2 rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">
              <AlertTriangle size={16} className="mt-0.5 shrink-0" />
              <span>{error}</span>
            </div>
          )}

          {/* Scan directories */}
          <section className="rounded-xl border border-border bg-surface p-4">
            <div className="mb-2 flex items-center gap-2">
              <FolderOpen size={16} className="text-primary" />
              <h2 className="text-sm font-medium">Scan for GGUF files</h2>
            </div>
            <p className="mb-2 text-xs text-muted-foreground">
              The configured models folder is pre-filled. Add more folders (one per line) or use
              Browse to pick any location on your disk.
            </p>
            <textarea
              value={directories}
              onChange={(e) => setDirectories(e.target.value)}
              rows={2}
              placeholder={"C:\\Users\\You\\models\nD:\\llm"}
              className="w-full resize-none rounded-md border border-border bg-background px-3 py-2 font-mono text-xs outline-none focus:border-primary/40"
            />
            <div className="mt-2 flex items-center justify-between">
              <Button variant="outline" size="sm" onClick={browseDirectory} disabled={!dirLoaded}>
                <FolderOpen size={14} /> Browse…
              </Button>
              <Button size="sm" onClick={handleScan} disabled={scanning}>
                {scanning ? <Loader2 size={14} className="animate-spin" /> : <Download size={14} />}
                {scanning ? "Scanning…" : "Scan"}
              </Button>
            </div>
          </section>

          {/* Scanned models */}
          {scanned.length > 0 && (
            <section>
              <h2 className="mb-2 text-sm font-medium text-muted-foreground">
                Discovered ({scanned.length})
              </h2>
              <div className="grid gap-2">
                {scanned.map((entry) => (
                  <ModelCard
                    key={entry.path}
                    entry={entry}
                    onImport={() => handleImport(entry)}
                  />
                ))}
              </div>
            </section>
          )}

          {/* Imported models */}
          <section>
            <h2 className="mb-2 text-sm font-medium text-muted-foreground">
              Library ({imported.length})
            </h2>
            {imported.length === 0 ? (
              <div className="rounded-xl border border-dashed border-border px-4 py-10 text-center text-sm text-muted-foreground">
                No models imported yet. Scan a directory and import a GGUF file.
              </div>
            ) : (
              <div className="grid gap-2">
                {imported.map((m) => (
                  <ImportedModelCard
                    key={m.id}
                    model={m}
                    active={activeModelPath === m.path}
                    onLoad={() => handleLoad(m.id, m.path)}
                    onUnload={handleUnload}
                    onDelete={async () => {
                      await deleteModel(m.id);
                      await refreshImported();
                    }}
                  />
                ))}
              </div>
            )}
          </section>
            </>
          )}
        </div>
      </div>
    </main>
  );
}

function ModelCard({ entry, onImport }: { entry: GgufEntry; onImport: () => void }) {
  return (
    <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-4 py-3">
      <div className="min-w-0">
        <p className="truncate text-sm font-medium text-foreground">{entry.name || entry.fileName}</p>
        <div className="mt-1 flex flex-wrap gap-x-3 gap-y-0.5 text-[11px] text-muted-foreground">
          <span className="flex items-center gap-1">
            <HardDrive size={11} /> {formatBytes(entry.sizeBytes)}
          </span>
          {entry.architecture && <span>arch: {entry.architecture}</span>}
          {entry.quantization && <span>{entry.quantization}</span>}
          {entry.params && <span>{entry.params}B params</span>}
          {entry.contextLength && <span>ctx {entry.contextLength}</span>}
        </div>
      </div>
      <Button variant="secondary" size="sm" onClick={onImport}>
        Import
      </Button>
    </div>
  );
}

function ImportedModelCard({
  model,
  active,
  onLoad,
  onUnload,
  onDelete,
}: {
  model: { id: string; name: string; displayName: string; path: string; sizeBytes: number; quantization?: string | null; contextSize?: number | null };
  active: boolean;
  onLoad: () => void;
  onUnload: () => void;
  onDelete: () => void;
}) {
  return (
    <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-4 py-3">
      <div className="min-w-0">
        <div className="flex items-center gap-2">
          <Box size={14} className="text-primary" />
          <p className="truncate text-sm font-medium text-foreground">
            {model.displayName || model.name}
          </p>
          {active && (
            <span className="rounded-full bg-accent/15 px-2 py-0.5 text-[10px] text-accent">Loaded</span>
          )}
        </div>
        <div className="mt-1 flex flex-wrap gap-x-3 gap-y-0.5 text-[11px] text-muted-foreground">
          <span className="flex items-center gap-1">
            <HardDrive size={11} /> {formatBytes(model.sizeBytes || 0)}
          </span>
          {model.quantization && <span>{model.quantization}</span>}
          {model.contextSize ? <span>ctx {model.contextSize}</span> : null}
        </div>
      </div>
      <div className="flex items-center gap-1.5">
        {active ? (
          <Button variant="destructive" size="sm" onClick={onUnload}>
            <Square size={12} /> Unload
          </Button>
        ) : (
          <Button variant="secondary" size="sm" onClick={onLoad}>
            <Cpu size={13} /> Load
          </Button>
        )}
        <button
          onClick={onDelete}
          className="flex h-8 w-8 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-surface-2 hover:text-destructive cursor-pointer"
          title="Remove from library"
        >
          <Trash2 size={14} />
        </button>
      </div>
    </div>
  );
}

function serverStatusIsRunning(status: unknown): boolean {
  if (typeof status === "string") return status === "Running";
  if (status && typeof status === "object" && "running" in status) {
    return Boolean((status as { running: boolean }).running);
  }
  if (status && typeof status === "object" && "status" in status) {
    const s = (status as { status: unknown }).status;
    return s === "running" || s === "Running";
  }
  return false;
}