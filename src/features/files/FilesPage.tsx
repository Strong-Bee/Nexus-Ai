// File assistant: sandboxed read/edit with diff preview, apply and discard.
import { useEffect, useState } from "react";
import {
  FileText,
  FolderOpen,
  Save,
  RotateCcw,
  Eye,
  Loader2,
  AlertTriangle,
} from "lucide-react";
import { fsAllowedRoots, fsList, fsRead, fsWrite, type FileContent } from "../../lib/api";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";
import { cn } from "../../lib/utils";

interface Diff {
  removed: string[];
  added: string[];
}

function computeDiff(original: string, edited: string): Diff {
  const a = original.split("\n");
  const b = edited.split("\n");
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let endA = a.length - 1;
  let endB = b.length - 1;
  while (endA >= start && endB >= start && a[endA] === b[endB]) {
    endA--;
    endB--;
  }
  return { removed: a.slice(start, endA + 1), added: b.slice(start, endB + 1) };
}

export function FilesPage() {
  const [roots, setRoots] = useState<string[]>([]);
  const [listDir, setListDir] = useState<string>("");
  const [entries, setEntries] = useState<{ name: string; path: string; isDir: boolean; sizeBytes: number }[]>([]);
  const [path, setPath] = useState("");
  const [file, setFile] = useState<FileContent | null>(null);
  const [draft, setDraft] = useState("");
  const [diff, setDiff] = useState<Diff | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fsAllowedRoots()
      .then((r) => {
        setRoots(r);
        if (r[0]) openDir(r[0]);
      })
      .catch((e) => setError(String(e)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const openDir = async (dir: string) => {
    setListDir(dir);
    try {
      setEntries(await fsList(dir));
    } catch (e) {
      setError(String(e));
    }
  };

  const openFile = async (p: string) => {
    setBusy(true);
    setError(null);
    try {
      const f = await fsRead(p);
      setFile(f);
      setDraft(f.content);
      setDiff(null);
      setPath(f.path);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const apply = async () => {
    if (!file) return;
    setBusy(true);
    setError(null);
    try {
      await fsWrite(file.path, draft);
      const f = await fsRead(file.path);
      setFile(f);
      setDraft(f.content);
      setDiff(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const changed = file != null && draft !== file.content;

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">Files</h1>
          <p className="text-xs text-muted-foreground">
            Read and edit files inside allowed project folders (sandboxed)
          </p>
        </div>
        {file && (
          <div className="flex items-center gap-2">
            <Button variant="outline" size="sm" onClick={() => setDiff(computeDiff(file.content, draft))} disabled={!changed}>
              <Eye size={13} /> Preview diff
            </Button>
            <Button variant="outline" size="sm" onClick={() => { setDraft(file.content); setDiff(null); }} disabled={!changed}>
              <RotateCcw size={13} /> Discard
            </Button>
            <Button size="sm" onClick={apply} disabled={!changed || busy}>
              {busy ? <Loader2 size={13} className="animate-spin" /> : <Save size={13} />} Apply
            </Button>
          </div>
        )}
      </header>

      <div className="flex min-h-0 flex-1">
        {/* Browser */}
        <div className="w-72 shrink-0 overflow-y-auto border-r border-border p-3">
          {roots.length === 0 && (
            <p className="p-2 text-xs text-muted-foreground">
              No allowed folders. Add a project folder or set <span className="font-mono">files.roots</span> in Settings.
            </p>
          )}
          {roots.map((r) => (
            <button
              key={r}
              onClick={() => openDir(r)}
              className={cn(
                "mb-0.5 flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs hover:bg-surface-2 cursor-pointer",
                listDir === r ? "bg-surface-2 text-foreground" : "text-muted-foreground"
              )}
            >
              <FolderOpen size={13} className="shrink-0 text-primary" />
              <span className="truncate font-mono">{r}</span>
            </button>
          ))}
          <div className="my-2 h-px bg-border" />
          {entries.map((e) => (
            <button
              key={e.path}
              onClick={() => (e.isDir ? openDir(e.path) : openFile(e.path))}
              className="mb-0.5 flex w-full items-center gap-2 rounded px-2 py-1 text-left text-xs hover:bg-surface-2 cursor-pointer"
            >
              {e.isDir ? <FolderOpen size={13} className="shrink-0 text-warning" /> : <FileText size={13} className="shrink-0 text-muted-foreground" />}
              <span className="truncate">{e.name}</span>
            </button>
          ))}
        </div>

        {/* Editor */}
        <div className="flex min-w-0 flex-1 flex-col">
          <div className="flex items-center gap-2 border-b border-border px-4 py-2">
            <Input value={path} onChange={(e) => setPath(e.target.value)} onKeyDown={(e) => e.key === "Enter" && openFile(path)} placeholder="Absolute file path…" className="font-mono text-xs" />
            <Button variant="secondary" size="sm" className="shrink-0" onClick={() => openFile(path)} disabled={busy}>
              {busy ? <Loader2 size={13} className="animate-spin" /> : "Open"}
            </Button>
          </div>

          {error && (
            <div className="flex items-center gap-2 border-b border-border bg-destructive/10 px-4 py-2 text-xs text-destructive">
              <AlertTriangle size={13} /> {error}
            </div>
          )}

          {!file ? (
            <div className="flex flex-1 items-center justify-center text-sm text-muted-foreground">
              Select a file from the browser or enter a path above.
            </div>
          ) : (
            <div className="flex min-h-0 flex-1 flex-col">
              <div className="flex items-center justify-between border-b border-border px-4 py-1.5 text-[11px] text-muted-foreground">
                <span className="truncate font-mono">{file.path}</span>
                <span>{file.sizeBytes} bytes{file.truncated ? " (truncated)" : ""}</span>
              </div>
              <textarea
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
                spellCheck={false}
                className="min-h-0 flex-1 resize-none bg-background px-4 py-3 font-mono text-xs text-foreground outline-none"
              />
              {diff && (
                <div className="max-h-64 overflow-auto border-t border-border bg-surface p-3 font-mono text-[11px]">
                  <p className="mb-1 text-muted-foreground">
                    {diff.removed.length} removed · {diff.added.length} added
                  </p>
                  {diff.removed.map((l, i) => (
                    <pre key={`r${i}`} className="whitespace-pre-wrap text-destructive">- {l}</pre>
                  ))}
                  {diff.added.map((l, i) => (
                    <pre key={`a${i}`} className="whitespace-pre-wrap text-accent">+ {l}</pre>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      </div>
    </main>
  );
}