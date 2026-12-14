// Projects: workspace CRUD with instructions and reference files.
import { useEffect, useState } from "react";
import {
  FolderKanban,
  Plus,
  Pencil,
  Trash2,
  X,
  ArrowLeft,
  Save,
  FolderOpen,
  FileText,
  Loader2,
} from "lucide-react";
import {
  createProject,
  deleteProject,
  listProjectFiles,
  listProjects,
  removeProjectFile,
  attachProjectFile,
  updateProject,
} from "../../lib/api";
import type { Project, ProjectFile } from "../../types";
import { pickDirectory, pickFiles } from "../../lib/dialog";
import { Button } from "../../components/ui/button";
import { Input } from "../../components/ui/input";

const EMPTY = { name: "", description: "", instructions: "", path: "" };
type Form = typeof EMPTY;

export function ProjectsPage() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editorOpen, setEditorOpen] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [form, setForm] = useState<Form>(EMPTY);
  const [saving, setSaving] = useState(false);
  const [files, setFiles] = useState<ProjectFile[]>([]);

  const refresh = async () => {
    setLoading(true);
    try {
      setProjects(await listProjects());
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

  const openNew = () => {
    setEditingId(null);
    setForm(EMPTY);
    setFiles([]);
    setEditorOpen(true);
  };

  const openEdit = async (p: Project) => {
    setEditingId(p.id);
    setForm({
      name: p.name,
      description: p.description ?? "",
      instructions: p.instructions ?? "",
      path: p.path ?? "",
    });
    setEditorOpen(true);
    try {
      setFiles(await listProjectFiles(p.id));
    } catch {
      setFiles([]);
    }
  };

  const save = async () => {
    if (!form.name.trim()) {
      setError("Project name is required.");
      return;
    }
    setSaving(true);
    try {
      if (editingId) {
        await updateProject({
          id: editingId,
          name: form.name.trim(),
          description: form.description,
          instructions: form.instructions,
          path: form.path,
        });
      } else {
        const { id } = await createProject({
          name: form.name.trim(),
          description: form.description || undefined,
          instructions: form.instructions || undefined,
          path: form.path || undefined,
        });
        setEditingId(id);
        setFiles([]);
      }
      await refresh();
      setEditorOpen(false);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const addFiles = async () => {
    if (!editingId) {
      setError("Save the project first before attaching files.");
      return;
    }
    const paths = await pickFiles("Attach reference files");
    for (const path of paths) {
      try {
        await attachProjectFile({ projectId: editingId, path });
      } catch (e) {
        setError(String(e));
      }
    }
    setFiles(await listProjectFiles(editingId));
  };

  const removeFile = async (id: string) => {
    try {
      await removeProjectFile(id);
      if (editingId) setFiles(await listProjectFiles(editingId));
    } catch (e) {
      setError(String(e));
    }
  };

  const browse = async () => {
    const dir = await pickDirectory("Select project folder");
    if (dir) setForm((f) => ({ ...f, path: dir }));
  };

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div>
          <h1 className="text-lg font-semibold">Projects</h1>
          <p className="text-xs text-muted-foreground">
            Project workspaces with instructions and reference files
          </p>
        </div>
        <Button size="sm" onClick={openNew}>
          <Plus size={14} /> New project
        </Button>
      </header>

      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto max-w-5xl space-y-4 px-6 py-5">
          {error && (
            <div className="rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">
              {error}
            </div>
          )}
          {loading && projects.length === 0 && (
            <div className="flex items-center justify-center py-10 text-sm text-muted-foreground">
              <Loader2 size={16} className="mr-2 animate-spin" /> Loading…
            </div>
          )}
          {!loading && projects.length === 0 && (
            <div className="rounded-xl border border-dashed border-border px-4 py-12 text-center text-sm text-muted-foreground">
              No projects yet. Create one to group conversations and reference files.
            </div>
          )}
          <div className="grid gap-2 sm:grid-cols-2">
            {projects.map((p) => (
              <div key={p.id} className="rounded-xl border border-border bg-surface p-4">
                <div className="flex items-start justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary/15 text-primary">
                      <FolderKanban size={16} />
                    </div>
                    <div className="min-w-0">
                      <p className="truncate text-sm font-semibold">{p.name}</p>
                      <p className="truncate text-[11px] text-muted-foreground">
                        {p.description || "No description"}
                      </p>
                    </div>
                  </div>
                  <div className="flex items-center gap-1">
                    <button onClick={() => openEdit(p)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 hover:text-foreground cursor-pointer" title="Edit">
                      <Pencil size={13} />
                    </button>
                    <button
                      onClick={async () => {
                        await deleteProject(p.id);
                        await refresh();
                      }}
                      className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 hover:text-destructive cursor-pointer"
                      title="Delete"
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                </div>
                {p.path && (
                  <p className="mt-2 truncate font-mono text-[11px] text-muted-foreground">{p.path}</p>
                )}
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
                <h2 className="text-sm font-semibold">{editingId ? "Edit project" : "New project"}</h2>
              </div>
              <button onClick={() => setEditorOpen(false)} className="flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground hover:bg-surface-2 cursor-pointer">
                <X size={16} />
              </button>
            </header>

            <div className="flex-1 space-y-4 overflow-y-auto px-5 py-4">
              <Field label="Name">
                <Input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="e.g. Website Redesign" />
              </Field>
              <Field label="Description">
                <Input value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} placeholder="Short summary" />
              </Field>
              <Field label="Project instructions" description="Included as context for project conversations">
                <textarea
                  value={form.instructions}
                  onChange={(e) => setForm({ ...form, instructions: e.target.value })}
                  rows={5}
                  placeholder="You are helping with…"
                  className="w-full resize-none rounded-md border border-border bg-background px-3 py-2 text-sm outline-none focus:border-primary/50"
                />
              </Field>
              <Field label="Folder">
                <div className="flex gap-2">
                  <Input value={form.path} onChange={(e) => setForm({ ...form, path: e.target.value })} placeholder="C:\\path\\to\\project" />
                  <Button variant="outline" size="sm" className="shrink-0" onClick={browse}>
                    <FolderOpen size={13} /> Browse
                  </Button>
                </div>
              </Field>

              <Field label="Reference files">
                <div className="space-y-1.5">
                  {files.length === 0 && (
                    <p className="text-xs text-muted-foreground">No files attached.</p>
                  )}
                  {files.map((f) => (
                    <div key={f.id} className="flex items-center justify-between gap-2 rounded-md border border-border bg-surface px-2.5 py-1.5">
                      <span className="flex min-w-0 items-center gap-1.5">
                        <FileText size={12} className="shrink-0 text-muted-foreground" />
                        <span className="truncate font-mono text-[11px]">{f.path}</span>
                      </span>
                      <button onClick={() => removeFile(f.id)} className="shrink-0 text-muted-foreground hover:text-destructive cursor-pointer">
                        <X size={12} />
                      </button>
                    </div>
                  ))}
                  <Button variant="outline" size="sm" onClick={addFiles}>
                    <Plus size={13} /> Attach files
                  </Button>
                </div>
              </Field>
            </div>

            <footer className="flex items-center justify-end gap-2 border-t border-border px-5 py-3">
              <Button variant="ghost" size="sm" onClick={() => setEditorOpen(false)}>Cancel</Button>
              <Button size="sm" onClick={save} disabled={saving}>
                {saving ? <Loader2 size={14} className="animate-spin" /> : <Save size={14} />}
                {saving ? "Saving…" : editingId ? "Save changes" : "Create project"}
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