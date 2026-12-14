# File Assistant (Phase 6)

Sandboxed read/edit of files inside allowed project folders, with diff preview.

## Security (sandbox)

Allowed roots = `projects.path` entries that exist + the `files.roots` setting
(semicolon/newline separated). Paths are canonicalized and must resolve inside a
root — otherwise the request is rejected. Writes to new files are validated
against their parent directory.

## Commands (`commands/files.rs`)

- `fs_allowed_roots` — list allowed folders.
- `fs_read(path, max_bytes)` — read text (default cap 2 MB, `truncated` flag).
- `fs_write(path, content)` — write (creates parent dirs), within sandbox.
- `fs_list(dir)` — list entries (dirs first).

Unit tests cover the sandbox (`ensure_allowed`): inside allowed, outside blocked,
empty roots rejected.

## UI (`features/files/FilesPage.tsx`)

- Left: allowed roots + directory browser (`fs_list`).
- Right: editable editor (monospace textarea) with:
  - **Preview diff** — line diff (common prefix/suffix trimming; removed lines
    red, added lines green).
  - **Apply** — writes the file (`fs_write`).
  - **Discard** — reverts to the original content.
  - **Open** — load any path (validated by the sandbox).

## Notes

- Text-only editing (no binary). A Monaco-based editor and unified diff view are
  a future enhancement.
- The same file tools can be exposed to the agent engine as local tools.