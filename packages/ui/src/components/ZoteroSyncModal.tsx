import { useCallback, useEffect, useState } from "react";
import { ArrowDownToLine, ArrowLeftRight, ArrowUpFromLine, RefreshCw } from "lucide-react";
import type { QuireClient } from "../api/client";
import type {
  ZoteroSyncDirection,
  ZoteroSyncStatus,
  ZoteroSyncSummary,
} from "../types";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "./ui/Dialog";

interface ZoteroSyncModalProps {
  open: boolean;
  client: QuireClient;
  defaultZoteroDir?: string;
  onOpenChange: (open: boolean) => void;
  onSyncComplete: (summary: ZoteroSyncSummary) => Promise<void>;
}

export function ZoteroSyncModal({
  open,
  client,
  defaultZoteroDir = "~/Zotero",
  onOpenChange,
  onSyncComplete,
}: ZoteroSyncModalProps) {
  const [zoteroDir, setZoteroDir] = useState(defaultZoteroDir);
  const [status, setStatus] = useState<ZoteroSyncStatus | null>(null);
  const [loadingStatus, setLoadingStatus] = useState(false);
  const [selectedDirection, setSelectedDirection] = useState<ZoteroSyncDirection>("both");
  const [syncingDir, setSyncingDir] = useState<ZoteroSyncDirection | null>(null);
  const [lastResult, setLastResult] = useState<ZoteroSyncSummary | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refreshStatus = useCallback(async () => {
    setLoadingStatus(true);
    setError(null);
    try {
      const s = await client.getZoteroSyncStatus(zoteroDir);
      setStatus(s);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to inspect Zotero status");
    } finally {
      setLoadingStatus(false);
    }
  }, [client, zoteroDir]);

  useEffect(() => {
    if (open) {
      setSelectedDirection("both");
      setLastResult(null);
      setError(null);
      void refreshStatus();
    }
  }, [open, refreshStatus]);

  async function runSync(direction: ZoteroSyncDirection) {
    setSyncingDir(direction);
    setError(null);
    try {
      const summary = await client.syncZotero(direction, zoteroDir, true);
      setLastResult(summary);
      await onSyncComplete(summary);
      await refreshStatus();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Sync failed");
    } finally {
      setSyncingDir(null);
    }
  }

  const hasPendingSync = status
    ? selectedDirection === "pull"
      ? status.newInZotero > 0
      : selectedDirection === "push"
      ? status.newInQuire > 0 || status.trashedInQuire > 0
      : status.newInZotero > 0 || status.newInQuire > 0 || status.trashedInQuire > 0
    : false;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="q-dialog-wide">
        <DialogHeader>
          <DialogTitle>
            <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
              <ArrowLeftRight size={16} strokeWidth={1.7} />
              Bi-Directional Zotero Sync
            </span>
          </DialogTitle>
          <DialogDescription>
            Keep Quire and Zotero in sync cleanly — pull new Zotero papers, push Quire merges &amp; additions back, or sync both ways.
          </DialogDescription>
        </DialogHeader>

        <div className="q-dialog-body">
          <div style={{ display: "flex", gap: 8, alignItems: "flex-end" }}>
            <div className="q-field-row" style={{ flex: 1 }}>
              <label className="q-field-label" htmlFor="sync-zotero-dir">
                Zotero data directory
              </label>
              <input
                id="sync-zotero-dir"
                className="q-input"
                value={zoteroDir}
                onChange={(e) => setZoteroDir(e.target.value)}
              />
            </div>
            <button
              type="button"
              className="q-btn"
              onClick={() => void refreshStatus()}
              disabled={loadingStatus}
            >
              <RefreshCw
                size={13}
                strokeWidth={1.7}
                className={loadingStatus ? "q-spin" : ""}
              />
              Refresh
            </button>
          </div>

          {status && (
            <>
              <div className="q-sync-stats">
                <div className="q-sync-stat">
                  <span className="q-sync-num">{status.zoteroItemsCount}</span>
                  <span className="q-sync-lbl">In Zotero</span>
                </div>
                <div className="q-sync-stat">
                  <span className="q-sync-num">{status.quireItemsCount}</span>
                  <span className="q-sync-lbl">In Quire</span>
                </div>
                <div className="q-sync-stat">
                  <span className="q-sync-num">{status.newInZotero}</span>
                  <span className="q-sync-lbl">New in Zotero</span>
                </div>
                <div className="q-sync-stat">
                  <span className="q-sync-num">{status.newInQuire}</span>
                  <span className="q-sync-lbl">New in Quire</span>
                </div>
                <div className="q-sync-stat">
                  <span className="q-sync-num">{status.trashedInQuire}</span>
                  <span className="q-sync-lbl">Merged / Trashed</span>
                </div>
              </div>

              {status.zoteroRunning ? (
                <div className="q-info-banner">
                  <strong>Zotero.app is currently running.</strong> Pull (Zotero → Quire) and pushing new items via
                  Connector work safely right now. To write edited metadata or move merged duplicates into Zotero’s
                  Trash, quit <strong>Zotero.app</strong> first so Quire can create a backup and write safely without SQLite locks.
                </div>
              ) : (
                <div className="q-info-banner">
                  <strong>Zotero.app is closed — Full Sync Ready.</strong> Before writing changes to{" "}
                  <code>zotero.sqlite</code>, Quire automatically creates a timestamped backup inside your Zotero folder.
                </div>
              )}
            </>
          )}

          {error && <div className="q-error-banner">{error}</div>}

          <div
            className="q-sync-actions-grid"
            role="radiogroup"
            aria-label="Zotero sync direction"
          >
            <button
              type="button"
              role="radio"
              aria-checked={selectedDirection === "pull"}
              className={
                selectedDirection === "pull" ? "q-radio-option is-selected" : "q-radio-option"
              }
              disabled={syncingDir !== null}
              onClick={() => setSelectedDirection("pull")}
            >
              <ArrowDownToLine size={16} strokeWidth={1.7} />
              <div>
                <div className="q-radio-title">
                  {syncingDir === "pull" ? "Pulling from Zotero…" : "Zotero → Quire (Pull)"}
                </div>
                <div className="q-radio-sub">
                  Import new papers, PDFs, collections &amp; fill missing fields from Zotero (read-only snapshot).
                </div>
              </div>
            </button>

            <button
              type="button"
              role="radio"
              aria-checked={selectedDirection === "push"}
              className={
                selectedDirection === "push" ? "q-radio-option is-selected" : "q-radio-option"
              }
              disabled={syncingDir !== null}
              onClick={() => setSelectedDirection("push")}
            >
              <ArrowUpFromLine size={16} strokeWidth={1.7} />
              <div>
                <div className="q-radio-title">
                  {syncingDir === "push" ? "Pushing to Zotero…" : "Quire → Zotero (Push)"}
                </div>
                <div className="q-radio-sub">
                  Push new papers, merged metadata &amp; move Quire-merged duplicates into Zotero Trash.
                </div>
              </div>
            </button>

            <button
              type="button"
              role="radio"
              aria-checked={selectedDirection === "both"}
              className={
                selectedDirection === "both" ? "q-radio-option is-selected" : "q-radio-option"
              }
              disabled={syncingDir !== null}
              onClick={() => setSelectedDirection("both")}
            >
              <ArrowLeftRight size={16} strokeWidth={1.7} />
              <div>
                <div className="q-radio-title">
                  {syncingDir === "both" ? "Syncing Both Ways…" : "Bi-Directional Sync (Zotero ⇄ Quire)"}
                </div>
                <div className="q-radio-sub">
                  Pull new Zotero items first, then push Quire’s additions, enrichments, and duplicate cleanup back.
                </div>
              </div>
            </button>
          </div>

          {lastResult && (
            <div className="q-panel-box">
              <div className="q-section-head" style={{ marginBottom: 4 }}>
                <span>Last Sync Result ({lastResult.mode})</span>
              </div>
              <div style={{ fontSize: 12.5, color: "var(--text)" }}>
                Pulled <strong>{lastResult.pulledNew}</strong> new ·{" "}
                Enriched <strong>{lastResult.pulledUpdated}</strong> ·{" "}
                Pushed <strong>{lastResult.pushedNew}</strong> new,{" "}
                <strong>{lastResult.pushedUpdated}</strong> updated ·{" "}
                Trashed in Zotero: <strong>{lastResult.pushedTrashed}</strong>
              </div>
              {lastResult.backupPath && (
                <div className="q-mono-sub">Backup saved: {lastResult.backupPath}</div>
              )}
              {lastResult.warning && (
                <div style={{ fontSize: 12, color: "var(--muted)" }}>
                  {lastResult.warning}
                </div>
              )}
            </div>
          )}

          <DialogFooter>
            {status && !loadingStatus && !hasPendingSync && (
              <span style={{ fontSize: 12, color: "var(--muted)", marginRight: "auto" }}>
                Up to date — no new changes to sync
              </span>
            )}
            <button
              type="button"
              className="q-btn"
              disabled={syncingDir !== null}
              onClick={() => onOpenChange(false)}
            >
              Done
            </button>
            <button
              type="button"
              className="q-btn q-btn-primary"
              disabled={
                !status?.zoteroDbExists ||
                !hasPendingSync ||
                loadingStatus ||
                syncingDir !== null
              }
              onClick={() => void runSync(selectedDirection)}
            >
              {syncingDir !== null ? "Syncing…" : "Apply"}
            </button>
          </DialogFooter>
        </div>
      </DialogContent>
    </Dialog>
  );
}
