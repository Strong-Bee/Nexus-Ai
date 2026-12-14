// Model download UI: browse Hugging Face / Local AI Zone and download GGUF models.
import { useEffect, useState } from "react";
import {
  Search,
  Download,
  Loader2,
  HardDrive,
  Cpu,
  Globe,
  Cloud,
  X,
  CheckCircle2,
  AlertTriangle,
  ArrowDownToLine,
  Gauge,
} from "lucide-react";
import {
  localAiZoneSearch,
  huggingfaceListFiles,
  startModelDownload,
  cancelModelDownload,
  importModel,
  type DownloadListing,
  type HfFile,
} from "../../lib/api";
import { useDownloadStore } from "../../stores/downloadStore";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";
import { cn, formatBytes } from "../../lib/utils";

type Tab = "huggingface" | "localaizone";

export function ModelDownloads({ onImported }: { onImported?: () => void }) {
  const [tab, setTab] = useState<Tab>("localaizone");
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<DownloadListing[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);

  const [repo, setRepo] = useState("");
  const [hfFiles, setHfFiles] = useState<HfFile[]>([]);
  const [hfLoading, setHfLoading] = useState(false);
  const [hfError, setHfError] = useState<string | null>(null);
  const [hfLoaded, setHfLoaded] = useState(false);

  const store = useDownloadStore();

  const runLazSearch = async (q: string) => {
    setSearching(true);
    setSearchError(null);
    try {
      setResults(await localAiZoneSearch(q, 40));
    } catch (e) {
      setSearchError(String(e));
    } finally {
      setSearching(false);
    }
  };

  // Preload trending models on mount.
  useEffect(() => {
    runLazSearch("");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const listHf = async () => {
    if (!repo.trim()) return;
    setHfLoading(true);
    setHfError(null);
    setHfLoaded(false);
    setHfFiles([]);
    try {
      setHfFiles(await huggingfaceListFiles(repo.trim()));
      setHfLoaded(true);
    } catch (e) {
      setHfError(String(e));
    } finally {
      setHfLoading(false);
    }
  };

  const download = async (url: string, filename: string, parts = 1) => {
    try {
      const { id } = await startModelDownload({ url, filename, parts });
      store.register(id, filename.split("/").pop() || filename);
    } catch (e) {
      setSearchError(String(e));
    }
  };

  return (
    <div className="space-y-5">
      {/* Source tabs */}
      <div className="flex gap-1 rounded-lg border border-border bg-surface p-1">
        <TabButton
          active={tab === "localaizone"}
          onClick={() => setTab("localaizone")}
          icon={<Cloud size={14} />}
        >
          Local AI Zone
        </TabButton>
        <TabButton
          active={tab === "huggingface"}
          onClick={() => setTab("huggingface")}
          icon={<Globe size={14} />}
        >
          Hugging Face
        </TabButton>
      </div>

      {/* Local AI Zone search */}
      {tab === "localaizone" && (
        <section className="rounded-xl border border-border bg-surface p-4">
          <div className="mb-2 flex items-center gap-2">
            <Cloud size={16} className="text-primary" />
            <h2 className="text-sm font-medium">Local AI Zone catalog</h2>
          </div>
          <p className="mb-2 text-xs text-muted-foreground">
            40,000+ GGUF models, updated daily. Search by name, repo or quantization.
          </p>
          <div className="flex gap-2">
            <div className="flex flex-1 items-center gap-2 rounded-md border border-border bg-background px-2.5">
              <Search size={14} className="text-muted-foreground" />
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && runLazSearch(query)}
                placeholder="e.g. qwen, llama 3, q4_k_m"
                className="h-9 w-full bg-transparent text-sm outline-none placeholder:text-muted"
              />
            </div>
            <Button onClick={() => runLazSearch(query)} disabled={searching}>
              {searching ? <Loader2 size={14} className="animate-spin" /> : <Search size={14} />}
              Search
            </Button>
          </div>
          {searchError && <p className="mt-2 text-xs text-destructive">{searchError}</p>}

          <div className="mt-3 space-y-1.5">
            {searching && results.length === 0 && (
              <p className="py-6 text-center text-xs text-muted-foreground">Loading catalog…</p>
            )}
            {!searching && results.length === 0 && !searchError && (
              <p className="py-6 text-center text-xs text-muted-foreground">
                No models matched “{query}”. Try a different name or quantization.
              </p>
            )}
            {results.map((r, i) => (
              <ListingRow
                key={`${r.repo}-${r.filename}-${i}`}
                name={r.name}
                subtitle={`${r.repo ?? ""} · ${r.filename.split("/").pop()}`}
                quant={r.quant}
                size={r.sizeBytes}
                ram={r.ramGb}
                gpu={r.gpuRequired}
                downloads={r.downloads}
                shards={r.shards}
                onDownload={() => download(r.downloadUrl, r.filename, r.shards)}
              />
            ))}
          </div>
        </section>
      )}

      {/* Hugging Face repo files */}
      {tab === "huggingface" && (
        <section className="rounded-xl border border-border bg-surface p-4">
          <div className="mb-2 flex items-center gap-2">
            <Globe size={16} className="text-primary" />
            <h2 className="text-sm font-medium">Hugging Face repository</h2>
          </div>
          <p className="mb-2 text-xs text-muted-foreground">
            Enter a GGUF repo (e.g. <span className="font-mono">bartowski/Qwen2.5-7B-Instruct-GGUF</span>) to list its
            downloadable files.
          </p>
          <div className="flex gap-2">
            <Input
              value={repo}
              onChange={(e) => setRepo(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && listHf()}
              placeholder="owner/repo"
            />
            <Button onClick={listHf} disabled={hfLoading} className="shrink-0">
              {hfLoading ? <Loader2 size={14} className="animate-spin" /> : <Search size={14} />}
              List files
            </Button>
          </div>
          {hfError && <p className="mt-2 text-xs text-destructive">{hfError}</p>}

          <div className="mt-3 space-y-1.5">
            {hfLoaded && hfFiles.length === 0 && (
              <p className="py-6 text-center text-xs text-muted-foreground">
                This repo has no .gguf files. Try another repo.
              </p>
            )}
            {hfFiles.map((f) => (
              <ListingRow
                key={f.filename}
                name={f.filename.split("/").pop() || f.filename}
                subtitle={f.filename}
                quant={quantFromName(f.filename)}
                size={f.sizeBytes}
                ram={null}
                gpu={null}
                downloads={null}
                shards={shardCount(f.filename)}
                onDownload={() => download(f.downloadUrl, f.filename, shardCount(f.filename))}
              />
            ))}
          </div>
        </section>
      )}

      {/* Active + finished downloads */}
      {store.order.length > 0 && (
        <section className="rounded-xl border border-border bg-surface p-4">
          <div className="mb-2 flex items-center justify-between">
            <h2 className="text-sm font-medium">Downloads</h2>
            <button
              onClick={store.clearFinished}
              className="text-[11px] text-muted-foreground hover:text-foreground cursor-pointer"
            >
              Clear finished
            </button>
          </div>
          <div className="space-y-2">
            {store.order.map((id) => {
              const it = store.items[id];
              if (!it) return null;
              return (
                <DownloadRow
                  key={id}
                  item={it}
                  onCancel={() => cancelModelDownload(it.id)}
                  onRemove={() => store.remove(it.id)}
                  onImport={async () => {
                    if (!it.path) return;
                    try {
                      await importModel({ path: it.path });
                      onImported?.();
                    } catch (e) {
                      console.error("import failed", e);
                    }
                  }}
                />
              );
            })}
          </div>
        </section>
      )}
    </div>
  );
}

function TabButton({
  active,
  onClick,
  icon,
  children,
}: {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={cn(
        "flex flex-1 items-center justify-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer",
        active ? "bg-primary/15 text-primary" : "text-muted-foreground hover:text-foreground"
      )}
    >
      {icon}
      {children}
    </button>
  );
}

function ListingRow({
  name,
  subtitle,
  quant,
  size,
  ram,
  gpu,
  downloads,
  shards,
  onDownload,
}: {
  name: string;
  subtitle: string;
  quant: string | null;
  size: number | null;
  ram: number | null;
  gpu: boolean | null;
  downloads: number | null;
  shards: number;
  onDownload: () => void;
}) {
  return (
    <div className="flex items-center justify-between gap-3 rounded-lg border border-border bg-background px-3 py-2">
      <div className="min-w-0">
        <p className="truncate text-sm font-medium text-foreground">{name}</p>
        <div className="mt-0.5 flex flex-wrap items-center gap-x-3 gap-y-0.5 text-[11px] text-muted-foreground">
          <span className="truncate font-mono">{subtitle}</span>
          {size != null && size > 0 && (
            <span className="flex items-center gap-1">
              <HardDrive size={10} /> {formatBytes(size)}
            </span>
          )}
          {ram != null && ram > 0 && (
            <span className="flex items-center gap-1">
              <Cpu size={10} /> {ram} GB RAM
            </span>
          )}
          {gpu && <span className="text-warning">GPU</span>}
          {downloads != null && downloads > 0 && (
            <span className="flex items-center gap-1">
              <Gauge size={10} /> {formatDownloads(downloads)}
            </span>
          )}
          {shards > 1 && <span>{shards} shards</span>}
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-2">
        {quant && (
          <span className="rounded border border-border px-1.5 py-0.5 text-[10px] text-muted-foreground">
            {quant}
          </span>
        )}
        <Button size="sm" variant="secondary" onClick={onDownload}>
          <Download size={13} /> Download
        </Button>
      </div>
    </div>
  );
}

function DownloadRow({
  item,
  onCancel,
  onRemove,
  onImport,
}: {
  item: import("../../stores/downloadStore").DownloadItem;
  onCancel: () => void;
  onRemove: () => void;
  onImport: () => void;
}) {
  const done = item.status === "done";
  const error = item.status === "error";
  return (
    <div className="rounded-lg border border-border bg-background px-3 py-2">
      <div className="flex items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          {done ? (
            <CheckCircle2 size={14} className="shrink-0 text-accent" />
          ) : error ? (
            <AlertTriangle size={14} className="shrink-0 text-destructive" />
          ) : (
            <Loader2 size={14} className="shrink-0 animate-spin text-primary" />
          )}
          <span className="truncate text-xs font-medium text-foreground">{item.filename}</span>
        </div>
        <div className="flex shrink-0 items-center gap-1">
          {item.status === "downloading" && (
            <button
              onClick={onCancel}
              className="rounded px-1.5 py-0.5 text-[11px] text-muted-foreground hover:bg-surface-2 hover:text-destructive cursor-pointer"
            >
              Cancel
            </button>
          )}
          {done && (
            <button
              onClick={onImport}
              className="flex items-center gap-1 rounded border border-border px-1.5 py-0.5 text-[11px] text-foreground hover:bg-surface-2 cursor-pointer"
            >
              <ArrowDownToLine size={11} /> Import
            </button>
          )}
          <button
            onClick={onRemove}
            className="rounded p-0.5 text-muted-foreground hover:text-foreground cursor-pointer"
            title="Remove"
          >
            <X size={12} />
          </button>
        </div>
      </div>

      {!error ? (
        <>
          <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full bg-surface-3">
            <div
              className={cn("h-full rounded-full transition-all", done ? "bg-accent" : "bg-primary")}
              style={{ width: `${Math.min(100, item.percent).toFixed(1)}%` }}
            />
          </div>
          <div className="mt-1 flex items-center justify-between text-[10px] text-muted-foreground">
            <span>
              {formatBytes(item.downloaded)}
              {item.total > 0 && ` / ${formatBytes(item.total)}`}
            </span>
            <span>
              {item.percent.toFixed(1)}%
              {item.parts > 1 && ` · part ${item.part}/${item.parts}`}
            </span>
          </div>
        </>
      ) : (
        <p className="mt-1 text-[11px] text-destructive">{item.error}</p>
      )}
    </div>
  );
}

function quantFromName(name: string): string | null {
  const m = name.toLowerCase().match(/(q\d[_a-z0-9]*|f16|bf16|f32|iq\d[_a-z0-9]*|q\d_k_[a-z])/);
  return m ? m[0].toUpperCase() : null;
}

function shardCount(name: string): number {
  const m = name.match(/-(\d{5})-of-(\d{5})\.gguf$/);
  return m ? parseInt(m[2], 10) : 1;
}

function formatDownloads(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(n);
}