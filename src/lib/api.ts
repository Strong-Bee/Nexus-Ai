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
    throw new Error(typeof e === "string" ? e : JSON.stringify(e));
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