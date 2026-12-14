// Root application component: wires stores, layout, and view routing.
import { useEffect, useState } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import { Sidebar } from "./components/Sidebar";
import { ChatView } from "./components/ChatView";
import { ModelLibrary } from "./features/models/ModelLibrary";
import { SettingsPage } from "./features/settings/SettingsPage";
import { AgentsPage } from "./features/agents/AgentsPage";
import { VirtualOffice } from "./features/office/VirtualOffice";
import { ProvidersPage } from "./features/providers/ProvidersPage";
import { MonitorPage } from "./features/monitor/MonitorPage";
import { ProjectsPage } from "./features/projects/ProjectsPage";
import { McpPage } from "./features/mcp/McpPage";
import { FilesPage } from "./features/files/FilesPage";
import { useAppStore } from "./stores/appStore";
import { useSettingsStore, applyTheme } from "./stores/settingsStore";
import { useAgentStore } from "./stores/agentStore";
import { useDownloadStore } from "./stores/downloadStore";
import { useProviderStore } from "./stores/providerStore";
import { useModelStore } from "./stores/modelStore";
import { listAgents, listProviders, listModels } from "./lib/api";
import { listen } from "@tauri-apps/api/event";
import "./styles.css";

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      retry: 1,
      refetchOnWindowFocus: false,
    },
  },
});

export default function App() {
  const { view } = useAppStore();
  const [backendReady, setBackendReady] = useState(false);

  useEffect(() => {
    invoke<{ status: string; database: string }>("health_check")
      .then((res) => {
        console.debug("[nexus-ai] backend health:", res);
        setBackendReady(res.status === "ok");
      })
      .catch((e) => console.error("[nexus-ai] backend unreachable:", e));

    // Load settings (for theme) once the backend is available.
    useSettingsStore
      .getState()
      .load()
      .then(() => applyTheme(useSettingsStore.getState().values["app.theme"] ?? "dark"))
      .catch(() => {});

    // Load custom agents for the composer selector.
    listAgents()
      .then((agents) => useAgentStore.getState().setAgents(agents))
      .catch(() => {});

    // Load providers for the composer selector.
    listProviders()
      .then((providers) => useProviderStore.getState().setProviders(providers))
      .catch(() => {});

    // Load imported (downloaded) models for the chat model selector.
    listModels()
      .then((models) => useModelStore.getState().setImported(models))
      .catch(() => {});

    // Model download progress events → global download store (persist across views).
    const unsubs: Array<() => void> = [];
    listen<{ id: string; filename: string; downloaded: number; total: number; percent: number; part: number; parts: number }>(
      "download://progress",
      (e) => useDownloadStore.getState().applyProgress(e.payload)
    ).then((u) => unsubs.push(u)).catch(() => {});
    listen<{ id: string; filename: string; path: string; sizeBytes: number }>(
      "download://done",
      (e) => useDownloadStore.getState().applyDone(e.payload)
    ).then((u) => unsubs.push(u)).catch(() => {});
    listen<{ id: string; error: string }>("download://error", (e) =>
      useDownloadStore.getState().applyError(e.payload)
    ).then((u) => unsubs.push(u)).catch(() => {});

    return () => unsubs.forEach((u) => u());
  }, []);

  return (
    <QueryClientProvider client={queryClient}>
      <div className="flex h-full w-full bg-background text-foreground">
        {!backendReady && (
          <div className="pointer-events-none fixed inset-x-0 top-0 z-50 flex justify-center">
            <div className="mt-2 rounded-full border border-warning/40 bg-warning/10 px-3 py-1 text-[11px] text-warning">
              Connecting to backend…
            </div>
          </div>
        )}
        <Sidebar />
        <div className="flex min-w-0 flex-1 flex-col">
          {view === "chat" && <ChatView />}
          {view === "office" && <VirtualOffice />}
          {view === "settings" && <SettingsPage />}
          {view === "models" && <ModelLibrary />}
          {view === "providers" && <ProvidersPage />}
          {view === "monitor" && <MonitorPage />}
          {view === "mcp" && <McpPage />}
          {view === "projects" && <ProjectsPage />}
          {view === "files" && <FilesPage />}
          {view === "agents" && <AgentsPage />}
        </div>
      </div>
    </QueryClientProvider>
  );
}