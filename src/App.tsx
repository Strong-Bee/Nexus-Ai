// Root application component: wires stores, layout, and view routing.
import { useEffect, useState } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import { Sidebar } from "./components/Sidebar";
import { ChatView } from "./components/ChatView";
import { PlaceholderView } from "./components/PlaceholderView";
import { useAppStore } from "./stores/appStore";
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
          {view === "settings" && (
            <PlaceholderView
              title="Settings"
              description="General, appearance, providers, models, MCP, agents, hardware, security — coming in later phases."
            />
          )}
          {view === "models" && (
            <PlaceholderView
              title="Model Library"
              description="Import and manage GGUF models, configure context and hardware (Phase 2)."
            />
          )}
          {view === "mcp" && (
            <PlaceholderView
              title="MCP Servers"
              description="Add, configure and connect MCP servers over STDIO and Streamable HTTP (Phase 4)."
            />
          )}
          {view === "projects" && (
            <PlaceholderView
              title="Projects"
              description="Project workspaces, instructions and reference files (Phase 6)."
            />
          )}
          {view === "agents" && (
            <PlaceholderView
              title="Agents"
              description="Configure agent modes, tools and permissions (Phase 5)."
            />
          )}
        </div>
      </div>
    </QueryClientProvider>
  );
}