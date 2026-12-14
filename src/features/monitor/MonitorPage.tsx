// Monitoring panel: live CPU/RAM, inference server and local API server status.
import { useEffect, useState } from "react";
import {
  Activity,
  Cpu,
  MemoryStick,
  Server,
  Radio,
  Play,
  Square,
  Loader2,
  Network,
} from "lucide-react";
import {
  systemStats,
  startHttpServer,
  stopHttpServer,
  type SystemStatsResponse,
} from "../../lib/api";
import { Button } from "../../components/ui/button";
import { cn, formatBytes } from "../../lib/utils";

function serverRunning(server: unknown): { running: boolean; port?: number } {
  if (typeof server === "string") return { running: server === "running" || server === "Running" };
  if (server && typeof server === "object") {
    if ("running" in server) {
      const r = server as { running: { port?: number } };
      return { running: true, port: r.running?.port };
    }
    if ("status" in server) {
      const s = (server as { status: unknown }).status;
      return serverRunning(s);
    }
  }
  return { running: false };
}

export function MonitorPage() {
  const [stats, setStats] = useState<SystemStatsResponse | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = async () => {
    try {
      setStats(await systemStats());
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  };

  useEffect(() => {
    refresh();
    const t = setInterval(refresh, 2000);
    return () => clearInterval(t);
  }, []);

  const toggleHttp = async (start: boolean) => {
    setBusy(true);
    try {
      if (start) await startHttpServer();
      else await stopHttpServer();
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const sys = stats?.system;
  const memPct = sys && sys.memTotal > 0 ? (sys.memUsed / sys.memTotal) * 100 : 0;
  const infer = serverRunning(stats?.server);
  const http = stats?.http;

  return (
    <main className="flex h-full flex-1 flex-col overflow-hidden">
      <header className="flex items-center justify-between border-b border-border px-6 py-4">
        <div className="flex items-center gap-2">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/15 text-primary">
            <Activity size={16} />
          </div>
          <div>
            <h1 className="text-lg font-semibold">Monitor</h1>
            <p className="text-xs text-muted-foreground">System and server status (live)</p>
          </div>
        </div>
        <span className="text-[11px] text-muted-foreground">updates every 2s</span>
      </header>

      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto max-w-5xl space-y-4 px-6 py-5">
          {error && (
            <div className="rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">
              {error}
            </div>
          )}

          {/* Gauges */}
          <div className="grid gap-3 sm:grid-cols-2">
            <GaugeCard
              icon={<Cpu size={16} />}
              label="CPU"
              value={`${(sys?.cpuPercent ?? 0).toFixed(0)}%`}
              percent={sys?.cpuPercent ?? 0}
              sub={`${sys?.cpus ?? 0} cores · ${sys?.processes ?? 0} processes`}
            />
            <GaugeCard
              icon={<MemoryStick size={16} />}
              label="Memory"
              value={`${memPct.toFixed(0)}%`}
              percent={memPct}
              sub={`${formatBytes(sys?.memUsed ?? 0)} / ${formatBytes(sys?.memTotal ?? 0)}`}
            />
          </div>

          {/* Servers */}
          <div className="grid gap-3 sm:grid-cols-2">
            <StatusCard
              icon={<Server size={16} />}
              title="Inference server"
              running={infer.running}
              detail={
                infer.running
                  ? `Running${infer.port ? ` on port ${infer.port}` : ""}`
                  : "Stopped"
              }
            />
            <div className="rounded-xl border border-border bg-surface p-4">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/15 text-primary">
                    <Network size={16} />
                  </div>
                  <div>
                    <p className="text-sm font-semibold">Local API server</p>
                    <p className="text-[11px] text-muted-foreground">
                      {http?.running ? `Listening on 127.0.0.1:${http.port}` : "Disabled"}
                    </p>
                  </div>
                </div>
                {http?.running ? (
                  <Button variant="destructive" size="sm" onClick={() => toggleHttp(false)} disabled={busy}>
                    <Square size={12} /> Stop
                  </Button>
                ) : (
                  <Button variant="secondary" size="sm" onClick={() => toggleHttp(true)} disabled={busy}>
                    {busy ? <Loader2 size={13} className="animate-spin" /> : <Play size={13} />} Start
                  </Button>
                )}
              </div>
              {http?.running && (
                <div className="mt-3 space-y-1 rounded-md bg-background px-3 py-2 font-mono text-[11px] text-muted-foreground">
                  <div>GET&nbsp;&nbsp;http://127.0.0.1:{http.port}/health</div>
                  <div>GET&nbsp;&nbsp;http://127.0.0.1:{http.port}/v1/models</div>
                  <div>POST http://127.0.0.1:{http.port}/v1/chat/completions</div>
                </div>
              )}
            </div>
          </div>

          {/* Generation */}
          <div className="rounded-xl border border-border bg-surface p-4">
            <div className="flex items-center gap-2">
              <Radio size={16} className={stats?.generation?.running ? "text-accent" : "text-muted-foreground"} />
              <h2 className="text-sm font-semibold">Inference activity</h2>
            </div>
            <div className="mt-3 grid grid-cols-3 gap-3 text-center">
              <Stat label="Status" value={stats?.generation?.running ? "Generating" : "Idle"} accent={stats?.generation?.running} />
              <Stat label="Tokens" value={String(stats?.generation?.tokens ?? 0)} />
              <Stat label="Model" value={infer.running ? "Loaded" : "—"} />
            </div>
          </div>

          <p className="text-center text-[11px] text-muted-foreground">
            Monitoring is lightweight (2s polling). GPU/VRAM metrics arrive in a later update.
          </p>
        </div>
      </div>
    </main>
  );
}

function GaugeCard({
  icon,
  label,
  value,
  percent,
  sub,
}: {
  icon: React.ReactNode;
  label: string;
  value: string;
  percent: number;
  sub: string;
}) {
  const p = Math.max(0, Math.min(100, percent));
  return (
    <div className="rounded-xl border border-border bg-surface p-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2 text-sm font-semibold">
          <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/15 text-primary">{icon}</span>
          {label}
        </div>
        <span className="text-lg font-semibold tabular-nums">{value}</span>
      </div>
      <div className="mt-3 h-2 w-full overflow-hidden rounded-full bg-surface-3">
        <div
          className={cn("h-full rounded-full transition-all", p > 85 ? "bg-destructive" : p > 65 ? "bg-warning" : "bg-accent")}
          style={{ width: `${p}%` }}
        />
      </div>
      <p className="mt-1.5 text-[11px] text-muted-foreground">{sub}</p>
    </div>
  );
}

function StatusCard({
  icon,
  title,
  running,
  detail,
}: {
  icon: React.ReactNode;
  title: string;
  running: boolean;
  detail: string;
}) {
  return (
    <div className="rounded-xl border border-border bg-surface p-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/15 text-primary">{icon}</div>
          <div>
            <p className="text-sm font-semibold">{title}</p>
            <p className="text-[11px] text-muted-foreground">{detail}</p>
          </div>
        </div>
        <span className={cn("flex items-center gap-1.5 text-[11px]", running ? "text-accent" : "text-muted-foreground")}>
          <span className={cn("h-2 w-2 rounded-full", running ? "bg-accent" : "bg-surface-3")} />
          {running ? "Running" : "Stopped"}
        </span>
      </div>
    </div>
  );
}

function Stat({ label, value, accent }: { label: string; value: string; accent?: boolean }) {
  return (
    <div className="rounded-lg border border-border bg-background px-3 py-2">
      <p className="text-[10px] uppercase tracking-wide text-muted-foreground">{label}</p>
      <p className={cn("mt-0.5 text-sm font-semibold", accent ? "text-accent" : "text-foreground")}>{value}</p>
    </div>
  );
}