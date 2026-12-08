import { useEffect, useState } from "react";
import { Check, Cloud, Lock, Plug, RefreshCw, Shield } from "lucide-react";
import type { QuireClient } from "../api/client";
import type {
  HealthInfo,
  ModelInfo,
  PolicyScope,
  ProviderConfig,
  ProviderDescriptor,
  ProviderKind,
  ServerSettings,
} from "../types";

export interface AiSettingsState {
  activeProvider: ProviderKind;
  activeModelId: string;
  configs: Record<ProviderKind, ProviderConfig>;
}

interface SettingsViewProps {
  client: QuireClient;
  health: HealthInfo | null;
  providers: ProviderDescriptor[];
  aiSettings: AiSettingsState;
  discoveredModelsByProvider: Partial<Record<ProviderKind, ModelInfo[]>>;
  discoveringModels: boolean;
  discoveryNote: string;
  onUpdateAiSettings: (next: AiSettingsState) => void;
  onDiscoverModels: (cfg: ProviderConfig) => Promise<void>;
  globalPolicy: PolicyScope;
  onGlobalPolicyChange: (next: PolicyScope) => Promise<void>;
  syncUrl: string;
  onSyncUrlChange: (next: string) => void;
  onSaveSyncUrl: (next: string) => Promise<void>;
  onImportPath: (zoteroDir: string) => Promise<void>;
  onOpenZoteroSync?: () => void;
  onNotify: (msg: string) => void;
}

type PrivacyPreset = "standard" | "local_ollama" | "strict";

function presetFromPolicy(p: PolicyScope): PrivacyPreset {
  if (p.aiPolicy === "disabled") return "strict";
  if (p.syncPolicy === "local_only" || p.aiPolicy === "local_ollama") return "local_ollama";
  return "standard";
}

function policyFromPreset(preset: PrivacyPreset): PolicyScope {
  if (preset === "strict") return { syncPolicy: "local_only", aiPolicy: "disabled" };
  if (preset === "local_ollama") return { syncPolicy: "local_only", aiPolicy: "local_ollama" };
  return { syncPolicy: "cloud", aiPolicy: "cloud" };
}

export function SettingsView({
  client,
  health,
  providers,
  aiSettings,
  discoveredModelsByProvider,
  discoveringModels,
  discoveryNote,
  onUpdateAiSettings,
  onDiscoverModels,
  globalPolicy,
  onGlobalPolicyChange,
  syncUrl,
  onSyncUrlChange,
  onSaveSyncUrl,
  onImportPath,
  onOpenZoteroSync,
  onNotify,
}: SettingsViewProps) {
  const [zoteroPath, setZoteroPath] = useState("~/Zotero");
  const [serverSettings, setServerSettings] = useState<ServerSettings | null>(null);
  const [portChoice, setPortChoice] = useState<number>(health?.port ?? 23120);
  const [savingPort, setSavingPort] = useState(false);
  const [connectorStatus, setConnectorStatus] = useState<string>("");
  const [savingPrivacy, setSavingPrivacy] = useState(false);
  const [syncStatus, setSyncStatus] = useState<string>("");

  useEffect(() => {
    let cancelled = false;
    client
      .getServerSettings()
      .then((res) => {
        if (!cancelled) {
          setServerSettings(res);
          setPortChoice(res.preferredPort);
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [client]);

  const activeCfg = aiSettings.configs[aiSettings.activeProvider];
  const activeDescriptor = providers.find((p) => p.kind === aiSettings.activeProvider);
  const discovered = discoveredModelsByProvider[aiSettings.activeProvider];
  const modelsToShow =
    discovered && discovered.length > 0
      ? discovered
      : activeDescriptor?.fallbackModels ?? [];

  function setProvider(kind: ProviderKind) {
    const desc = providers.find((p) => p.kind === kind);
    const cached = discoveredModelsByProvider[kind];
    const pool = cached && cached.length > 0 ? cached : desc?.fallbackModels ?? [];
    const defaultModel = pool.find((m) => m.isDefault)?.id ?? pool[0]?.id ?? "";
    onUpdateAiSettings({
      ...aiSettings,
      activeProvider: kind,
      activeModelId: defaultModel,
    });
  }

  function updateCurrentConfig(patch: Partial<ProviderConfig>) {
    onUpdateAiSettings({
      ...aiSettings,
      configs: {
        ...aiSettings.configs,
        [aiSettings.activeProvider]: {
          ...activeCfg,
          ...patch,
        },
      },
    });
  }

  async function handleSavePort(nextPort: number) {
    setPortChoice(nextPort);
    setSavingPort(true);
    try {
      const saved = await client.setServerSettings(nextPort);
      setServerSettings(saved);
      onNotify(
        saved.restartRequired
          ? `Saved port ${saved.preferredPort}. Restart the Quire local server or app to switch.`
          : `Saved port ${saved.preferredPort} (active).`
      );
    } catch (err) {
      setConnectorStatus(err instanceof Error ? err.message : "Failed to save port");
    } finally {
      setSavingPort(false);
    }
  }

  async function handleTestConnector() {
    setConnectorStatus("Testing /connector/ping…");
    try {
      const text = await client.pingConnector();
      const preview = text.replace(/\s+/g, " ").trim().slice(0, 80);
      setConnectorStatus(`Connected on :${health?.port ?? 23120} — ${preview}`);
    } catch (err) {
      setConnectorStatus(err instanceof Error ? err.message : "Connector ping failed");
    }
  }

  async function selectGlobalPrivacy(preset: PrivacyPreset) {
    setSavingPrivacy(true);
    try {
      await onGlobalPolicyChange(policyFromPreset(preset));
    } finally {
      setSavingPrivacy(false);
    }
  }

  async function testSyncServer() {
    setSyncStatus("Checking…");
    try {
      const cleanUrl = syncUrl.trim().replace(/\/$/, "");
      await onSaveSyncUrl(cleanUrl);
      const res = await fetch(`${cleanUrl}/sync/v1/health`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const json = (await res.json()) as { status?: string; service?: string };
      const msg = `Connected (${json.service ?? "quire-sync-server"}: ${json.status ?? "ok"})`;
      setSyncStatus(msg);
      onNotify(msg);
    } catch (err) {
      setSyncStatus(err instanceof Error ? err.message : "Unreachable");
    }
  }

  const runningPort = serverSettings?.runningPort ?? health?.port ?? 23120;
  const restartNeeded = serverSettings ? serverSettings.preferredPort !== serverSettings.runningPort : false;
  const currentPreset = presetFromPolicy(globalPolicy);

  return (
    <section className="q-center">
      <div className="q-pane-header">
        <h1 className="q-pane-title">Settings &amp; Integrations</h1>
        <span className="q-pane-meta">Local-first configuration</span>
      </div>

      <div className="q-studio-scroll">
        <div className="q-settings-stack">
          <div className="q-panel-box">
            <div className="q-section-head" style={{ marginBottom: 0 }}>
              <span>Privacy &amp; AI Access</span>
              <span className="q-mono-sub">Applies to entire library</span>
            </div>
            <p style={{ margin: 0, fontSize: 13, color: "var(--muted)" }}>
              Choose one workspace-wide policy for cloud sync and AI model access across all collections and papers.
            </p>

            <div className="q-radio-stack" role="radiogroup" aria-label="Global privacy and AI access">
              <button
                type="button"
                role="radio"
                aria-checked={currentPreset === "standard"}
                className={`q-radio-option ${currentPreset === "standard" ? "is-selected" : ""}`}
                disabled={savingPrivacy}
                onClick={() => void selectGlobalPrivacy("standard")}
              >
                <Cloud size={15} strokeWidth={1.7} />
                <div>
                  <div className="q-radio-title">Standard</div>
                  <div className="q-radio-sub">
                    Syncs across devices via Cloudflare and allows your chosen cloud or local AI models.
                  </div>
                </div>
              </button>

              <button
                type="button"
                role="radio"
                aria-checked={currentPreset === "local_ollama"}
                className={`q-radio-option ${currentPreset === "local_ollama" ? "is-selected" : ""}`}
                disabled={savingPrivacy}
                onClick={() => void selectGlobalPrivacy("local_ollama")}
              >
                <Lock size={15} strokeWidth={1.7} />
                <div>
                  <div className="q-radio-title">Private (This device + Local AI only)</div>
                  <div className="q-radio-sub">
                    Stays off cloud sync; only local Ollama or Apple MLX models can read your papers.
                  </div>
                </div>
              </button>

              <button
                type="button"
                role="radio"
                aria-checked={currentPreset === "strict"}
                className={`q-radio-option ${currentPreset === "strict" ? "is-selected" : ""}`}
                disabled={savingPrivacy}
                onClick={() => void selectGlobalPrivacy("strict")}
              >
                <Shield size={15} strokeWidth={1.7} />
                <div>
                  <div className="q-radio-title">Strict (This device only, No AI)</div>
                  <div className="q-radio-sub">
                    Never syncs outside this machine and disables all AI queries completely.
                  </div>
                </div>
              </button>
            </div>
          </div>

          <div className="q-panel-box">
            <div className="q-section-head" style={{ marginBottom: 0 }}>
              <span>Local Server &amp; Zotero Drop-In</span>
              <span className="q-mono-sub">Running on :{runningPort}</span>
            </div>

            <div className="q-radio-stack" role="radiogroup" aria-label="Local server port mode">
              <button
                type="button"
                role="radio"
                aria-checked={portChoice === 23120}
                className={`q-radio-option ${portChoice === 23120 ? "is-selected" : ""}`}
                disabled={savingPort}
                onClick={() => void handleSavePort(23120)}
              >
                <Check size={15} strokeWidth={1.8} style={{ opacity: portChoice === 23120 ? 1 : 0.15 }} />
                <div>
                  <div className="q-radio-title">23120 — Side-by-Side Mode (Default)</div>
                  <div className="q-radio-sub">
                    Run Quire alongside Zotero.app without port conflict. Zotero stays on 23119 and untouched.
                  </div>
                </div>
              </button>

              <button
                type="button"
                role="radio"
                aria-checked={portChoice === 23119}
                className={`q-radio-option ${portChoice === 23119 ? "is-selected" : ""}`}
                disabled={savingPort}
                onClick={() => void handleSavePort(23119)}
              >
                <Check size={15} strokeWidth={1.8} style={{ opacity: portChoice === 23119 ? 1 : 0.15 }} />
                <div>
                  <div className="q-radio-title">23119 — Drop-In Zotero Connector Takeover</div>
                  <div className="q-radio-sub">
                    Quit Zotero.app first, then restart Quire. The Zotero Browser Connector &amp; Local API v3 clients automatically save directly into Quire.
                  </div>
                </div>
              </button>
            </div>

            {restartNeeded && (
              <div className="q-info-banner">
                <strong>Saved port {serverSettings?.preferredPort}</strong> — Restart Quire Desktop (or run{" "}
                <code>cargo run -p quire-local-server</code> without overriding <code>QUIRE_PORT</code>) for the listener to bind to :{serverSettings?.preferredPort}.
              </div>
            )}

            <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap" }}>
              <button type="button" className="q-btn" onClick={() => void handleTestConnector()}>
                <Plug size={13} strokeWidth={1.7} />
                Test Connector (/connector/ping)
              </button>
              {connectorStatus && (
                <span style={{ fontSize: 12, color: "var(--muted)" }}>{connectorStatus}</span>
              )}
            </div>

            <div style={{ display: "flex", gap: 8, alignItems: "flex-end", paddingTop: 6 }}>
              <div className="q-field-row" style={{ flex: 1 }}>
                <label className="q-field-label" htmlFor="zotero-dir-input">
                  Zotero data directory (strictly read-only snapshot)
                </label>
                <input
                  id="zotero-dir-input"
                  className="q-input"
                  value={zoteroPath}
                  onChange={(e) => setZoteroPath(e.target.value)}
                />
              </div>
              <button
                type="button"
                className="q-btn"
                onClick={() => void onImportPath(zoteroPath)}
              >
                Import Read-Only
              </button>
              {onOpenZoteroSync && (
                <button
                  type="button"
                  className="q-btn q-btn-primary"
                  onClick={onOpenZoteroSync}
                >
                  Bi-Directional Sync…
                </button>
              )}
            </div>
          </div>

          <div className="q-panel-box">
            <div className="q-section-head" style={{ marginBottom: 0 }}>
              <span>AI Providers &amp; Live Non-Legacy Models</span>
            </div>

            <div className="q-field-row">
              <label className="q-field-label" htmlFor="ai-provider-select">
                Active provider
              </label>
              <select
                id="ai-provider-select"
                className="q-select"
                value={aiSettings.activeProvider}
                onChange={(e) => setProvider(e.target.value as ProviderKind)}
              >
                {providers.map((p) => (
                  <option key={p.kind} value={p.kind}>
                    {p.label}
                  </option>
                ))}
              </select>
            </div>

            {aiSettings.activeProvider !== "ollama" && (
              <div className="q-field-row">
                <label className="q-field-label" htmlFor="ai-key-input">
                  API key (stored only for this browser session)
                </label>
                <input
                  id="ai-key-input"
                  className="q-input"
                  type="password"
                  placeholder="Enter provider API key…"
                  value={activeCfg.apiKey ?? ""}
                  onChange={(e) => updateCurrentConfig({ apiKey: e.target.value })}
                />
              </div>
            )}

            {(aiSettings.activeProvider === "ollama" ||
              aiSettings.activeProvider === "openai_compatible") && (
              <div className="q-field-row">
                <label className="q-field-label" htmlFor="ai-url-input">
                  Base URL (Ollama, Apple MLX, LM Studio)
                </label>
                <input
                  id="ai-url-input"
                  className="q-input"
                  placeholder={
                    aiSettings.activeProvider === "ollama"
                      ? "http://localhost:11434"
                      : "http://127.0.0.1:8080/v1"
                  }
                  value={activeCfg.baseUrl ?? ""}
                  onChange={(e) => updateCurrentConfig({ baseUrl: e.target.value })}
                />
              </div>
            )}

            <div style={{ display: "flex", gap: 8, alignItems: "flex-end" }}>
              <div className="q-field-row" style={{ flex: 1 }}>
                <label className="q-field-label" htmlFor="ai-model-select">
                  Active model (legacy models automatically excluded)
                </label>
                <select
                  id="ai-model-select"
                  className="q-select"
                  value={aiSettings.activeModelId}
                  onChange={(e) =>
                    onUpdateAiSettings({ ...aiSettings, activeModelId: e.target.value })
                  }
                >
                  {modelsToShow.length === 0 ? (
                    <option value="">Click Discover to load local models</option>
                  ) : (
                    modelsToShow.map((m) => (
                      <option key={m.id} value={m.id}>
                        {m.displayName} ({m.id})
                      </option>
                    ))
                  )}
                </select>
              </div>
              <button
                type="button"
                className="q-btn"
                onClick={() => void onDiscoverModels(activeCfg)}
                disabled={discoveringModels}
              >
                <RefreshCw size={13} strokeWidth={1.7} />
                {discoveringModels ? "Checking…" : "Discover Live Models"}
              </button>
            </div>
            {discoveryNote && (
              <div style={{ fontSize: 12, color: "var(--muted)" }}>{discoveryNote}</div>
            )}
          </div>

          <div className="q-panel-box">
            <div className="q-section-head" style={{ marginBottom: 0 }}>
              <span>Cloudflare Sync Backend (Durable Objects + R2)</span>
              <span className="q-mono-sub">quire-sync-server</span>
            </div>
            <div style={{ display: "flex", gap: 8, alignItems: "flex-end" }}>
              <div className="q-field-row" style={{ flex: 1 }}>
                <label className="q-field-label" htmlFor="sync-url-input">
                  Sync Worker URL
                </label>
                <input
                  id="sync-url-input"
                  className="q-input"
                  value={syncUrl}
                  onChange={(e) => onSyncUrlChange(e.target.value)}
                />
              </div>
              <button
                type="button"
                className="q-btn"
                onClick={() => void onSaveSyncUrl(syncUrl)}
              >
                Save URL
              </button>
              <button
                type="button"
                className="q-btn q-btn-primary"
                onClick={() => void testSyncServer()}
              >
                Test Connection
              </button>
            </div>
            {syncStatus && <div style={{ fontSize: 12, color: "var(--muted)" }}>{syncStatus}</div>}
          </div>
        </div>
      </div>
    </section>
  );
}
