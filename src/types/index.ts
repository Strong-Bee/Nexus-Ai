// Shared type definitions mirroring the Rust model structs.
// Keep field names in camelCase; Tauri serializes Rust snake_case to camelCase
// by default via serde rename_all in the structs on the Rust side where needed.
// For raw rows that reflect DB columns directly, fields stay as-is.

export type MessageRole = "system" | "user" | "assistant" | "tool";

export interface AppInfo {
  name: string;
  version: string;
  tauriVersion: string;
  dataDir: string;
  databaseReady: boolean;
}

export interface Conversation {
  id: string;
  title: string;
  project_id: string | null;
  agent_mode: string;
  provider_id: string | null;
  model_id: string | null;
  system_prompt: string | null;
  created_at: string;
  updated_at: string;
}

export interface Message {
  id: string;
  conversation_id: string;
  role: MessageRole;
  content: string;
  model: string | null;
  provider: string | null;
  tool_calls: string | null;
  tool_call_id: string | null;
  usage: string | null;
  error: string | null;
  created_at: string;
}

export interface Project {
  id: string;
  name: string;
  description: string | null;
  instructions: string | null;
  path: string | null;
  model_id: string | null;
  provider_id: string | null;
  created_at: string;
  updated_at: string;
}

export interface ProjectFile {
  id: string;
  project_id: string;
  path: string;
  mime_type: string | null;
  size_bytes: number | null;
  created_at: string;
}

export interface SettingsMap {
  [key: string]: string;
}

export type AgentMode =
  | "chat"
  | "code"
  | "research"
  | "mcp"
  | "file"
  | "autonomous";

export const AGENT_MODES: { value: AgentMode; label: string }[] = [
  { value: "chat", label: "Chat" },
  { value: "code", label: "Code" },
  { value: "research", label: "Research" },
  { value: "mcp", label: "MCP" },
  { value: "file", label: "File" },
  { value: "autonomous", label: "Autonomous" },
];