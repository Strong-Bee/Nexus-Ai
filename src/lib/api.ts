// Type-safe bridge to the Rust backend via Tauri's `invoke`.
// Every exported function corresponds to a `#[tauri::command]` in src-tauri.

import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  Conversation,
  Message,
  Project,
  ProjectFile,
  SettingsMap,
} from "../types";

/**
 * Invoke a Tauri command with argument-name conversion (Rust uses snake_case
 * arguments; Tauri's default camelCase conversion applies on the JS side).
 * We pass args with camelCase keys and let Tauri map them.
 */
async function cmd<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (e) {
    throw new Error(errorMessage(e));
  }
}

/** Turn a Tauri rejection into a readable message.
 *  Rust serializes `AppError` as `{"code":"...","message":"..."}`. */
function errorMessage(e: unknown): string {
  if (typeof e === "string") {
    try {
      const parsed = JSON.parse(e) as { message?: unknown };
      if (parsed && typeof parsed.message === "string") return parsed.message;
    } catch {
      // Not JSON — use the raw string.
    }
    return e;
  }
  if (e && typeof e === "object" && "message" in e) {
    const msg = (e as { message?: unknown }).message;
    if (typeof msg === "string") return msg;
  }
  try {
    return JSON.stringify(e);
  } catch {
    return String(e);
  }
}

// ---- App ------------------------------------------------------------------

export const getAppInfo = () => cmd<AppInfo>("get_app_info");

export const healthCheck = () => cmd<{ status: string; database: string; version: string }>("health_check");

// ---- Conversations --------------------------------------------------------

export const createConversation = (opts: {
  title?: string;
  projectId?: string;
  agentMode?: string;
  providerId?: string;
  modelId?: string;
  systemPrompt?: string;
}) =>
  cmd<{ id: string; title: string }>("create_conversation", {
    title: opts.title,
    projectId: opts.projectId,
    agentMode: opts.agentMode,
    providerId: opts.providerId,
    modelId: opts.modelId,
    systemPrompt: opts.systemPrompt,
  });

export const listConversations = (projectId?: string) =>
  cmd<Conversation[]>("list_conversations", { projectId });

export const getConversation = (id: string) =>
  cmd<Conversation>("get_conversation", { id });

export const updateConversation = (payload: {
  id: string;
  title?: string;
  agentMode?: string;
  systemPrompt?: string;
  projectId?: string;
}) => cmd<void>("update_conversation", { payload });

export const deleteConversation = (id: string) =>
  cmd<void>("delete_conversation", { id });

export const searchConversations = (query: string) =>
  cmd<Conversation[]>("search_conversations", { query });

// ---- Messages -------------------------------------------------------------

export const createMessage = (payload: {
  conversationId: string;
  role: string;
  content: string;
  model?: string;
  provider?: string;
  toolCalls?: string;
  toolCallId?: string;
  usage?: string;
  error?: string;
}) => cmd<{ id: string }>("create_message", { payload });

export const listMessages = (conversationId: string) =>
  cmd<Message[]>("list_messages", { conversationId });

export const updateMessage = (id: string, content: string) =>
  cmd<void>("update_message", { id, content });

export const deleteMessage = (id: string) =>
  cmd<void>("delete_message", { id });

export const clearMessages = (conversationId: string) =>
  cmd<void>("clear_messages", { conversationId });

// ---- Projects -------------------------------------------------------------

export const createProject = (opts: {
  name: string;
  description?: string;
  instructions?: string;
  path?: string;
  modelId?: string;
  providerId?: string;
}) =>
  cmd<{ id: string }>("create_project", {
    name: opts.name,
    description: opts.description,
    instructions: opts.instructions,
    path: opts.path,
    modelId: opts.modelId,
    providerId: opts.providerId,
  });

export const listProjects = () => cmd<Project[]>("list_projects");

export const getProject = (id: string) => cmd<Project>("get_project", { id });

export const updateProject = (payload: {
  id: string;
  name?: string;
  description?: string;
  instructions?: string;
  path?: string;
}) => cmd<void>("update_project", { payload });

export const deleteProject = (id: string) => cmd<void>("delete_project", { id });

export const attachProjectFile = (opts: {
  projectId: string;
  path: string;
  mimeType?: string;
  sizeBytes?: number;
}) =>
  cmd<void>("attach_project_file", {
    projectId: opts.projectId,
    path: opts.path,
    mimeType: opts.mimeType,
    sizeBytes: opts.sizeBytes,
  });

export const listProjectFiles = (projectId: string) =>
  cmd<ProjectFile[]>("list_project_files", { projectId });

export const removeProjectFile = (id: string) =>
  cmd<void>("remove_project_file", { id });

// ---- Settings -------------------------------------------------------------

export const getSettings = () => cmd<SettingsMap>("get_settings");

export const getSetting = (key: string, defaultValue?: string) =>
  cmd<string>("get_setting", { key, default: defaultValue });

export const setSetting = (key: string, value: string) =>
  cmd<void>("set_setting", { key, value });

export const setSettings = (settings: SettingsMap) =>
  cmd<SettingsMap>("set_settings", { settings });

export const deleteSetting = (key: string) => cmd<void>("delete_setting", { key });

// ---- Providers ------------------------------------------------------------

export interface ProviderTestResult {
  ok: boolean;
  endpoint: string;
  status: number | null;
  latencyMs: number;
  modelCount: number | null;
  error: string | null;
}

export const testProviderConnection = (baseUrl: string, apiKey?: string) =>
  cmd<ProviderTestResult>("test_provider_connection", { baseUrl, apiKey });

export interface ProviderRow {
  id: string;
  name: string;
  kind: string;
  provider_type: string;
  base_url: string | null;
  api_key_ref: string | null;
  enabled: number;
  is_default: number;
  config: string | null;
  created_at: string;
  updated_at: string;
}

export const createProvider = (payload: {
  name: string;
  kind: string;
  providerType: string;
  baseUrl?: string;
  apiKey?: string;
  isDefault?: boolean;
}) => cmd<{ id: string }>("create_provider", { payload });

export const listProviders = () => cmd<ProviderRow[]>("list_providers");
export const getProvider = (id: string) => cmd<ProviderRow>("get_provider", { id });

export const updateProvider = (payload: {
  id: string;
  name?: string;
  kind?: string;
  providerType?: string;
  baseUrl?: string;
  apiKey?: string;
  enabled?: boolean;
}) => cmd<void>("update_provider", { payload });

export const deleteProvider = (id: string) => cmd<void>("delete_provider", { id });
export const setDefaultProvider = (id: string) => cmd<void>("set_default_provider", { id });
export const toggleProvider = (id: string, enabled: boolean) =>
  cmd<void>("toggle_provider", { id, enabled });
export const hasProviderKey = (id: string) => cmd<boolean>("has_provider_key", { id });
export const setProviderKey = (id: string, apiKey: string) =>
  cmd<void>("set_provider_key", { id, apiKey });
export const testSavedProvider = (id: string) =>
  cmd<ProviderTestResult>("test_saved_provider", { id });

// ---- Monitoring & local server -------------------------------------------

export interface SystemStatsResponse {
  system: {
    cpuPercent: number;
    memUsed: number;
    memTotal: number;
    cpus: number;
    processes: number;
  };
  server: unknown;
  generation: {
    running: boolean;
    tokens: number;
    startedAt: number;
    lastTokenAt: number;
  };
  http: { running: boolean; port: number };
}

export const systemStats = () => cmd<SystemStatsResponse>("system_stats");
export const startHttpServer = () => cmd<{ running: boolean; port: number }>("start_http_server");
export const stopHttpServer = () => cmd<void>("stop_http_server");
export const httpServerStatus = () => cmd<{ running: boolean; port: number }>("http_server_status");

// ---- MCP servers ----------------------------------------------------------

export interface McpServerRow {
  id: string;
  name: string;
  transport: string;
  command: string | null;
  args: string | null;
  url: string | null;
  env: string | null;
  working_dir: string | null;
  enabled: number;
  auto_connect: number;
  permission: string;
  config: string | null;
  created_at: string;
  updated_at: string;
}

export const createMcpServer = (payload: {
  name: string;
  transport: string;
  command?: string;
  args?: string;
  url?: string;
  env?: string;
  workingDir?: string;
  permission?: string;
  enabled?: boolean;
  autoConnect?: boolean;
}) => cmd<{ id: string }>("create_mcp_server", { payload });

export const listMcpServers = () => cmd<McpServerRow[]>("list_mcp_servers");
export const updateMcpServer = (payload: {
  id: string;
  name?: string;
  transport?: string;
  command?: string;
  args?: string;
  url?: string;
  env?: string;
  workingDir?: string;
  permission?: string;
  enabled?: boolean;
  autoConnect?: boolean;
}) => cmd<void>("update_mcp_server", { payload });
export const toggleMcpServer = (id: string, enabled: boolean) =>
  cmd<void>("toggle_mcp_server", { id, enabled });
export const deleteMcpServer = (id: string) => cmd<void>("delete_mcp_server", { id });

export interface McpConnectionInfo {
  connected: boolean;
  serverInfo?: unknown;
  tools?: { name: string; description?: string; inputSchema?: unknown }[];
  resources?: unknown[];
  prompts?: unknown[];
}

export const mcpConnect = (id: string) => cmd<McpConnectionInfo>("mcp_connect", { id });
export const mcpDisconnect = (id: string) => cmd<void>("mcp_disconnect", { id });
export const mcpConnectionInfo = (id: string) => cmd<McpConnectionInfo>("mcp_connection_info", { id });
export const mcpListTools = (id: string) =>
  cmd<{ name: string; description?: string }[]>("mcp_list_tools", { id });
export const mcpCallTool = (id: string, toolName: string, args: unknown, confirmed?: boolean) =>
  cmd<unknown>("mcp_call_tool", { id, toolName, arguments: args, confirmed });

// ---- Agent engine ---------------------------------------------------------

export const runAgent = (payload: {
  conversationId: string;
  message: string;
  agentId?: string;
  providerId?: string;
  model?: string;
  autoApprove?: boolean;
}) => cmd<{ started: boolean; conversationId: string }>("run_agent", { payload });

// ---- File assistant -------------------------------------------------------

export interface FileContent {
  path: string;
  content: string;
  sizeBytes: number;
  truncated: boolean;
}

export const fsAllowedRoots = () => cmd<string[]>("fs_allowed_roots");
export const fsRead = (path: string, maxBytes?: number) =>
  cmd<FileContent>("fs_read", { path, maxBytes });
export const fsWrite = (path: string, content: string) =>
  cmd<{ path: string; sizeBytes: number }>("fs_write", { path, content });
export const fsList = (dir: string) =>
  cmd<{ name: string; path: string; isDir: boolean; sizeBytes: number }[]>("fs_list", { dir });

// ---- Agents ---------------------------------------------------------------

export interface Agent {
  id: string;
  name: string;
  mode: string;
  description: string | null;
  system_prompt: string | null;
  max_iterations: number;
  max_tokens: number | null;
  temperature: number | null;
  model_id: string | null;
  provider_id: string | null;
  permission: string;
  tools: string | null;
  enabled: number;
  config: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateAgentInput {
  name: string;
  mode: string;
  description?: string;
  systemPrompt?: string;
  maxIterations?: number;
  maxTokens?: number;
  temperature?: number;
  permission?: string;
  tools?: string;
  enabled?: boolean;
}

export const createAgent = (payload: CreateAgentInput) =>
  cmd<{ id: string }>("create_agent", { payload });

export const listAgents = () => cmd<Agent[]>("list_agents");

export const getAgent = (id: string) => cmd<Agent>("get_agent", { id });

export const updateAgent = (payload: {
  id: string;
  name?: string;
  mode?: string;
  description?: string;
  systemPrompt?: string;
  maxIterations?: number;
  maxTokens?: number;
  temperature?: number;
  permission?: string;
  tools?: string;
  enabled?: boolean;
}) => cmd<void>("update_agent", { payload });

export const toggleAgent = (id: string, enabled: boolean) =>
  cmd<void>("toggle_agent", { id, enabled });

export const deleteAgent = (id: string) => cmd<void>("delete_agent", { id });

export const setAgentAvatar = (id: string, avatar: string | null) =>
  cmd<void>("set_agent_avatar", { id, avatar });

// ---- Models ---------------------------------------------------------------

export interface GgufEntry {
  path: string;
  fileName: string;
  sizeBytes: number;
  name: string | null;
  architecture: string | null;
  quantization: string | null;
  contextLength: number | null;
  params: string | null;
}

export interface GgufScanResult {
  models: GgufEntry[];
  errors: string[];
}

export interface ImportedModel {
  id: string;
  name: string;
  displayName: string;
  path: string;
  sizeBytes: number;
  quantization?: string | null;
  contextSize?: number | null;
  architecture?: string | null;
  params?: string | null;
}

export const scanModelDirectories = (directories: string[]) =>
  cmd<GgufScanResult>("scan_model_directories", { directories });

export const inspectGgufFile = (path: string) =>
  cmd<GgufEntry>("inspect_gguf_file", { path });

export const importModel = (opts: { path: string; displayName?: string }) =>
  cmd<ImportedModel>("import_model", {
    path: opts.path,
    displayName: opts.displayName,
  });

export const listModels = () =>
  cmd<ImportedModel[]>("list_models");

export const deleteModel = (id: string) => cmd<void>("delete_model", { id });

export const loadModel = (opts: {
  modelId: string;
  ctxSize?: number;
  gpuLayers?: number;
  cpuThreads?: number;
}) =>
  cmd<{ loaded: boolean; modelId: string; path: string; server: { host: string; port: number } }>(
    "load_model",
    {
      modelId: opts.modelId,
      ctxSize: opts.ctxSize,
      gpuLayers: opts.gpuLayers,
      cpuThreads: opts.cpuThreads,
    }
  );

export const unloadModel = () => cmd<void>("unload_model");

export const modelStatus = () => cmd<{ server: unknown; generation: unknown }>("model_status");

export const defaultModelsDirectory = () => cmd<string>("default_models_directory");

// ---- Model downloads (Hugging Face + Local AI Zone) -----------------------

export interface DownloadListing {
  source: "huggingface" | "localaizone";
  name: string;
  repo: string | null;
  filename: string;
  quant: string | null;
  sizeBytes: number | null;
  ramGb: number | null;
  gpuRequired: boolean | null;
  downloads: number | null;
  downloadUrl: string;
  shards: number;
}

export interface HfFile {
  filename: string;
  sizeBytes: number | null;
  downloadUrl: string;
}

export const localAiZoneSearch = (query: string, limit?: number) =>
  cmd<DownloadListing[]>("local_ai_zone_search", { query, limit });

export const huggingfaceListFiles = (repo: string) =>
  cmd<HfFile[]>("huggingface_list_files", { repo });

export const startModelDownload = (opts: {
  url: string;
  filename: string;
  parts?: number;
  overwrite?: boolean;
}) =>
  cmd<{ id: string; directory: string }>("start_model_download", {
    url: opts.url,
    filename: opts.filename,
    parts: opts.parts,
    overwrite: opts.overwrite,
  });

export const cancelModelDownload = (id: string) =>
  cmd<void>("cancel_model_download", { id });

// ---- Inference ------------------------------------------------------------

export interface ServerStatusInfo {
  status: "stopped" | "starting" | "running" | { error: string };
  port?: number;
  pid?: number;
}

export const inferenceServerStart = (opts?: { modelPath?: string; port?: number }) =>
  cmd<{ started: boolean; port: number }>("inference_server_start", {
    modelPath: opts?.modelPath,
    port: opts?.port,
  });

export const inferenceServerStop = () => cmd<void>("inference_server_stop");

export const inferenceStatus = () =>
  cmd<{ server: ServerStatusInfo; generation: GenerationSnapshot }>("inference_status");

export interface GenerationSnapshot {
  running: boolean;
  tokens: number;
  lastTokenAt: number;
  startedAt: number;
  finished: boolean;
  error?: string | null;
}

export const chatSend = (payload: {
  conversationId: string;
  message: string;
  history?: { role: string; content: string }[];
  model?: string;
  temperature?: number;
  topP?: number;
  systemPrompt?: string;
  providerId?: string;
}) =>
  cmd<{ started: boolean; conversationId: string; userMessage: string }>("chat_send", {
    payload,
  });

export const chatStop = () => cmd<void>("chat_stop");