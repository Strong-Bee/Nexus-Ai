// Native folder picker via the Tauri dialog plugin.
// Falls back gracefully (returns null) when unavailable (e.g. plain browser).

import { open } from "@tauri-apps/plugin-dialog";

/**
 * Prompt the user to choose a directory anywhere on the filesystem.
 * @param title Optional dialog title.
 * @returns The selected absolute path, or null if cancelled/unavailable.
 */
export async function pickDirectory(title = "Select a folder"): Promise<string | null> {
  try {
    const result = await open({
      directory: true,
      multiple: false,
      title,
    });
    if (typeof result === "string") return result;
    return null;
  } catch (e) {
    console.error("[nexus-ai] folder picker unavailable:", e);
    return null;
  }
}

/** Pick one or more files anywhere on disk. */
export async function pickFiles(title = "Select files"): Promise<string[]> {
  try {
    const result = await open({ directory: false, multiple: true, title });
    if (Array.isArray(result)) return result as string[];
    if (typeof result === "string") return [result];
    return [];
  } catch (e) {
    console.error("[nexus-ai] file picker unavailable:", e);
    return [];
  }
}