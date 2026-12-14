# Models: Storage, Downloads & Auto-Start

## Storage location

Models are stored wherever you point `models.directory` (Settings → Model
settings → **Models directory**, with a native folder picker). The default is
`<appDataDir>/models`. Nothing is downloaded without an explicit click.

## Downloading models

`Model Library → Download models` (`src/features/models/ModelDownloads.tsx`)
has two sources:

### Local AI Zone
- Catalog: `https://local-ai-zone.github.io/gguf_models.json` (cached 1 hour).
- Search by name / repo / quantization; results show size, min RAM, GPU flag,
  download count and shard count.
- Backend: `local_ai_zone_search` (`src-tauri/src/download/mod.rs`).

### Hugging Face
- Enter `owner/repo`; the backend lists `.gguf` files via the HF API
  (`https://huggingface.co/api/models/{repo}?blobs=true`).
- Download URLs: `https://huggingface.co/{repo}/resolve/main/{file}`.
- Backend: `huggingface_list_files`.

### Download engine
- `start_model_download(url, filename, parts)` streams to disk with
  `reqwest`, writing via `tokio::fs`, and emits:
  - `download://progress { id, filename, downloaded, total, percent, part, parts }`
  - `download://done { id, filename, path, sizeBytes }`
  - `download://error { id, error }`
- **Sharded GGUFs** (`…-00001-of-0000N.gguf`) are downloaded sequentially; parts
  that already exist are skipped so a retry resumes.
- **Cancel** via `cancel_model_download(id)` removes the partial file.
- Progress is tracked in the global `downloadStore`; finished files offer a
  one-click **Import** into the library.

## Auto-start engine

On launch, `startup.rs` (`auto_start_engine`) runs in the background when
`app.auto_start_server = true` (enabled by default via migration 0007):

1. Resolve the model, in priority order:
   1. `llama.model.default` setting (absolute path),
   2. default model in the DB (`is_default=1`, local, file exists),
   3. any local model with an existing file,
   4. scan `models.directory`, import the first `.gguf`, mark it default.
2. Build a `ServerConfig` from settings (host, port, executable, context size,
   GPU layers, CPU threads, batch size).
3. Auto-detect `llama-server` (setting → PATH → common dirs).
4. Start the managed server (health-polled). Failures are logged, never crash.

When you click **Load** on a model in the library, its path is saved to
`llama.model.default`, so the same model is loaded automatically next time.

Settings live in **Settings → General → Startup** (auto-start toggle) and
**Model settings** (default model path).