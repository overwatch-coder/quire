import { useEffect, useMemo, useRef, useState } from "react";
import { Download, Layers, Loader2, Plus, RefreshCw, WifiOff } from "lucide-react";
import type { Collection, ConnectionStatus, Item, PolicyScope } from "../types";

interface LibraryTableProps {
  items: Item[];
  allItemsCount: number;
  collections: Collection[];
  activeCollection: string;
  activeTag: string | null;
  selectedKey: string | null;
  checkedKeys: Set<string>;
  policiesByKey: Record<string, PolicyScope>;
  globalPolicy?: PolicyScope;
  onSelectItem: (key: string) => void;
  onToggleChecked: (key: string) => void;
  onSetCheckedKeys: (keys: Set<string>) => void;
  onExportChecked: () => void;
  onOpenAddPaper: () => void;
  onImportZotero: () => Promise<void>;
  serverOnline: boolean;
  connectionStatus: ConnectionStatus;
  loadingStage?: string;
  initialLoading: boolean;
  connectionError?: string | null;
  onRetryConnection: () => void;
  activeCollectionDuplicateCount?: number;
  onOpenCollectionDuplicates?: () => void;
}

const ROW_HEIGHT = 38;
const OVERSCAN_ROWS = 18;
const SKELETON_ROWS = [
  { title: "68%", authors: "54%", venue: "62%", cite: "78%" },
  { title: "82%", authors: "44%", venue: "48%", cite: "70%" },
  { title: "58%", authors: "60%", venue: "55%", cite: "84%" },
  { title: "74%", authors: "48%", venue: "66%", cite: "72%" },
  { title: "64%", authors: "52%", venue: "42%", cite: "76%" },
  { title: "86%", authors: "40%", venue: "58%", cite: "68%" },
  { title: "61%", authors: "56%", venue: "50%", cite: "80%" },
  { title: "77%", authors: "46%", venue: "64%", cite: "74%" },
  { title: "54%", authors: "62%", venue: "45%", cite: "82%" },
  { title: "71%", authors: "50%", venue: "60%", cite: "70%" },
  { title: "79%", authors: "42%", venue: "52%", cite: "75%" },
  { title: "66%", authors: "58%", venue: "46%", cite: "79%" },
];

type SortField = "title" | "authors" | "year" | "venue" | "citekey";

function formatAuthors(item: Item): string {
  if (!item.creators.length) return "—";
  const first = item.creators[0];
  const base = first.lastName || first.firstName || "Unknown";
  return item.creators.length > 1 ? `${base} et al.` : base;
}

export function LibraryTable({
  items,
  allItemsCount,
  collections,
  activeCollection,
  activeTag,
  selectedKey,
  checkedKeys,
  policiesByKey,
  globalPolicy,
  onSelectItem,
  onToggleChecked,
  onSetCheckedKeys,
  onExportChecked,
  onOpenAddPaper,
  onImportZotero,
  serverOnline,
  connectionStatus,
  loadingStage,
  initialLoading,
  connectionError,
  onRetryConnection,
  activeCollectionDuplicateCount = 0,
  onOpenCollectionDuplicates,
}: LibraryTableProps) {
  const [sortField, setSortField] = useState<SortField>("year");
  const [sortAsc, setSortAsc] = useState(false);
  const tableWrapRef = useRef<HTMLDivElement | null>(null);
  const rafScrollRef = useRef<number | null>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewportHeight, setViewportHeight] = useState(640);

  const heading = activeTag
    ? `Tag: ${activeTag}`
    : activeCollection === "all"
    ? "All Items"
    : collections.find((c) => c.key === activeCollection)?.name ?? "Collection";

  const sorted = useMemo(() => {
    const copy = [...items];
    copy.sort((a, b) => {
      let cmp = 0;
      if (sortField === "year") {
        cmp = (a.year ?? 0) - (b.year ?? 0);
      } else if (sortField === "authors") {
        cmp = formatAuthors(a).localeCompare(formatAuthors(b));
      } else if (sortField === "venue") {
        cmp = a.publicationTitle.localeCompare(b.publicationTitle);
      } else if (sortField === "citekey") {
        cmp = a.citekey.localeCompare(b.citekey);
      } else {
        cmp = a.title.localeCompare(b.title);
      }
      return sortAsc ? cmp : -cmp;
    });
    return copy;
  }, [items, sortField, sortAsc]);

  function toggleSort(field: SortField) {
    if (sortField === field) {
      setSortAsc((v) => !v);
    } else {
      setSortField(field);
      setSortAsc(field !== "year");
    }
  }

  const allVisibleChecked =
    sorted.length > 0 && sorted.every((it) => checkedKeys.has(it.key));

  function toggleAllVisible() {
    const next = new Set(checkedKeys);
    if (allVisibleChecked) {
      for (const it of sorted) next.delete(it.key);
    } else {
      for (const it of sorted) next.add(it.key);
    }
    onSetCheckedKeys(next);
  }

  useEffect(() => {
    const el = tableWrapRef.current;
    if (!el) return;
    setViewportHeight(el.clientHeight || 640);
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver((entries) => {
      const h = entries[0]?.contentRect.height;
      if (h && h > 0) setViewportHeight(h);
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    const el = tableWrapRef.current;
    if (el) el.scrollTop = 0;
    setScrollTop(0);
  }, [activeCollection, activeTag, sortField, sortAsc]);

  useEffect(() => {
    return () => {
      if (rafScrollRef.current !== null) {
        cancelAnimationFrame(rafScrollRef.current);
      }
    };
  }, []);

  const visibleCount = Math.max(12, Math.ceil(viewportHeight / ROW_HEIGHT));
  const startIndex = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN_ROWS);
  const endIndex = Math.min(sorted.length, startIndex + visibleCount + OVERSCAN_ROWS * 2);
  const visibleRows = sorted.slice(startIndex, endIndex);
  const topSpacerHeight = startIndex * ROW_HEIGHT;
  const bottomSpacerHeight = Math.max(0, (sorted.length - endIndex) * ROW_HEIGHT);

  function handleTableScroll() {
    if (rafScrollRef.current !== null) return;
    rafScrollRef.current = requestAnimationFrame(() => {
      rafScrollRef.current = null;
      if (tableWrapRef.current) {
        setScrollTop(tableWrapRef.current.scrollTop);
      }
    });
  }

  return (
    <section className="q-center">
      <div className="q-pane-header">
        <h1 className="q-pane-title">{heading}</h1>
        <div className="q-pane-actions">
          {initialLoading ? (
            <span className="q-loading-pill">
              <Loader2 size={13} strokeWidth={2} className="q-spin" />
              <span>{loadingStage || "Loading library…"}</span>
            </span>
          ) : (
            <span className="q-pane-meta">{sorted.length} items</span>
          )}
          {activeCollection !== "all" &&
            !activeTag &&
            activeCollectionDuplicateCount > 0 &&
            onOpenCollectionDuplicates && (
              <button
                type="button"
                className="q-btn q-btn-dup-pill"
                onClick={onOpenCollectionDuplicates}
                title={`Review and merge ${activeCollectionDuplicateCount} duplicate group${
                  activeCollectionDuplicateCount === 1 ? "" : "s"
                } inside ${heading}`}
              >
                <Layers size={13} strokeWidth={1.7} />
                Duplicates ({activeCollectionDuplicateCount})
              </button>
            )}
          <button
            type="button"
            className="q-btn q-btn-primary"
            onClick={onOpenAddPaper}
            disabled={!serverOnline || initialLoading}
          >
            <Plus size={14} strokeWidth={1.7} />
            Add paper
          </button>
        </div>
      </div>

      {checkedKeys.size > 0 && (
        <div className="q-bulk-bar">
          <span>
            <strong>{checkedKeys.size}</strong> selected
          </span>
          <div style={{ display: "flex", gap: 8 }}>
            <button type="button" className="q-btn" onClick={onExportChecked}>
              Export selected →
            </button>
            <button
              type="button"
              className="q-btn q-btn-ghost"
              onClick={() => onSetCheckedKeys(new Set())}
            >
              Clear
            </button>
          </div>
        </div>
      )}

      <div className="q-table-wrap" ref={tableWrapRef} onScroll={handleTableScroll}>
        {initialLoading ? (
          <table className="q-table" aria-busy="true" aria-label="Loading papers">
            <thead>
              <tr>
                <th className="col-check" aria-label="Select papers">
                  <input type="checkbox" disabled aria-label="Loading" />
                </th>
                <th className="col-title">Title</th>
                <th className="col-authors">Authors</th>
                <th className="col-year">Year</th>
                <th className="col-venue">Venue</th>
                <th className="col-citekey">Citekey</th>
              </tr>
            </thead>
            <tbody>
              {SKELETON_ROWS.map((row, idx) => (
                <tr key={idx} className="q-skeleton-row" aria-hidden="true">
                  <td className="col-check">
                    <span className="q-skeleton q-skeleton-box" />
                  </td>
                  <td className="col-title">
                    <div className="q-title-cell">
                      <span className="q-skeleton q-skeleton-dot" />
                      <span className="q-skeleton q-skeleton-line" style={{ width: row.title }} />
                    </div>
                  </td>
                  <td className="col-authors">
                    <span className="q-skeleton q-skeleton-line" style={{ width: row.authors }} />
                  </td>
                  <td className="col-year">
                    <span className="q-skeleton q-skeleton-line" style={{ width: "36px" }} />
                  </td>
                  <td className="col-venue">
                    <span className="q-skeleton q-skeleton-line" style={{ width: row.venue }} />
                  </td>
                  <td className="col-citekey">
                    <span className="q-skeleton q-skeleton-line" style={{ width: row.cite }} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : connectionStatus === "offline" && allItemsCount === 0 ? (
          <div className="q-empty-state">
            <div className="q-empty-icon" aria-hidden="true">
              <WifiOff size={20} strokeWidth={1.7} />
            </div>
            <h2>Connecting to Quire server failed</h2>
            <p>
              Quire could not reach its local backend on port 23120. Start the local server or
              retry the connection.
            </p>
            {connectionError && <div className="q-mono-sub">{connectionError}</div>}
            <div className="q-empty-actions">
              <button
                type="button"
                className="q-btn q-btn-primary"
                onClick={onRetryConnection}
              >
                <RefreshCw size={14} strokeWidth={1.7} />
                Retry connection
              </button>
            </div>
          </div>
        ) : allItemsCount === 0 ? (
          <div className="q-empty-state">
            <h2>Your Quire library is ready</h2>
            <p>
              Import your existing Zotero library non-destructively (Zotero.app and ~/Zotero stay
              untouched), add your first paper by DOI / arXiv ID, or save directly from the Zotero
              Browser Connector.
            </p>
            <div className="q-empty-actions">
              <button
                type="button"
                className="q-btn q-btn-primary"
                onClick={onImportZotero}
                disabled={!serverOnline}
              >
                <Download size={14} strokeWidth={1.7} />
                Import from ~/Zotero (Read-Only)
              </button>
              <button
                type="button"
                className="q-btn"
                onClick={onOpenAddPaper}
                disabled={!serverOnline}
              >
                <Plus size={14} strokeWidth={1.7} />
                Add first paper
              </button>
            </div>
          </div>
        ) : sorted.length === 0 ? (
          <div className="q-empty-state">
            <h2>No matching papers</h2>
            <p>Adjust your search query or switch collections in the sidebar.</p>
          </div>
        ) : (
          <table className="q-table">
            <thead>
              <tr>
                <th className="col-check" aria-label="Select papers">
                  <input
                    type="checkbox"
                    checked={allVisibleChecked}
                    onChange={toggleAllVisible}
                    aria-label="Select all visible papers"
                  />
                </th>
                <th className="col-title" onClick={() => toggleSort("title")}>
                  Title
                </th>
                <th className="col-authors" onClick={() => toggleSort("authors")}>
                  Authors
                </th>
                <th className="col-year" onClick={() => toggleSort("year")}>
                  Year
                </th>
                <th className="col-venue" onClick={() => toggleSort("venue")}>
                  Venue
                </th>
                <th className="col-citekey" onClick={() => toggleSort("citekey")}>
                  Citekey
                </th>
              </tr>
            </thead>
            <tbody>
              {topSpacerHeight > 0 && (
                <tr
                  className="q-table-spacer"
                  style={{ height: topSpacerHeight }}
                  aria-hidden="true"
                >
                  <td colSpan={6} />
                </tr>
              )}
              {visibleRows.map((item) => {
                const policy = policiesByKey[item.key] ?? globalPolicy;
                const pipClass =
                  policy?.aiPolicy === "disabled"
                    ? "blocked"
                    : policy?.syncPolicy === "local_only"
                    ? "local"
                    : "cloud";
                const isChecked = checkedKeys.has(item.key);
                return (
                  <tr
                    key={item.key}
                    className={selectedKey === item.key ? "is-selected" : ""}
                    onClick={() => onSelectItem(item.key)}
                  >
                    <td
                      className="col-check"
                      onClick={(e) => {
                        e.stopPropagation();
                      }}
                    >
                      <input
                        type="checkbox"
                        checked={isChecked}
                        onChange={() => onToggleChecked(item.key)}
                        aria-label={`Select ${item.title}`}
                      />
                    </td>
                    <td className="col-title">
                      <div className="q-title-cell">
                        <span
                          className={`q-pip ${pipClass}`}
                          title={
                            policy
                              ? `Sync: ${policy.syncPolicy}, AI: ${policy.aiPolicy}`
                              : "Sync: cloud, AI: cloud"
                          }
                        />
                        <span className="q-title-text">{item.title}</span>
                      </div>
                    </td>
                    <td className="col-authors">{formatAuthors(item)}</td>
                    <td className="col-year">{item.year ?? "—"}</td>
                    <td className="col-venue">{item.publicationTitle || "—"}</td>
                    <td className="col-citekey">{item.citekey || item.key}</td>
                  </tr>
                );
              })}
              {bottomSpacerHeight > 0 && (
                <tr
                  className="q-table-spacer"
                  style={{ height: bottomSpacerHeight }}
                  aria-hidden="true"
                >
                  <td colSpan={6} />
                </tr>
              )}
            </tbody>
          </table>
        )}
      </div>
    </section>
  );
}
