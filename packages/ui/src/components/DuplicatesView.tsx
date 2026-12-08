import { useEffect, useMemo, useState } from "react";
import { Check, Folder, GitMerge, Globe, Layers, Loader2, Sparkles } from "lucide-react";
import type {
  Collection,
  DuplicateGroup,
  DuplicatesSummary,
  Item,
  NewItemInput,
} from "../types";
import { buildCollectionTree, flattenCollectionTree } from "../utils/collections";

interface DuplicatesViewProps {
  summary: DuplicatesSummary | null;
  collections: Collection[];
  loading: boolean;
  scope: string;
  globalDuplicateCount: number;
  duplicateCountsByCollection: Record<string, number>;
  onChangeScope: (scope: string) => void;
  onMergeGroup: (
    masterKey: string,
    duplicateKeys: string[],
    mergedInput: NewItemInput
  ) => Promise<void>;
  onBatchMerge: (
    mode: "all_high" | "all" | "selected",
    groupIds?: string[]
  ) => Promise<void>;
  onOpenLibrary: () => void;
}

const REASON_LABELS: Record<string, string> = {
  doi: "DOI",
  arxiv: "arXiv",
  title_author: "Title + Author",
  title_only: "Title",
};

function formatCreatorsShort(item: Item): string {
  if (!item.creators.length) return "—";
  return item.creators
    .map((c) => `${c.firstName} ${c.lastName}`.trim())
    .filter(Boolean)
    .join(", ");
}

export function DuplicatesView({
  summary,
  collections,
  loading,
  scope,
  globalDuplicateCount,
  duplicateCountsByCollection,
  onChangeScope,
  onMergeGroup,
  onBatchMerge,
  onOpenLibrary,
}: DuplicatesViewProps) {
  const [filterText, setFilterText] = useState("");
  const [confFilter, setConfFilter] = useState<"all" | "high" | "medium">("all");
  const [selectedGroupIds, setSelectedGroupIds] = useState<Set<string>>(() => new Set());
  const [activeGroupId, setActiveGroupId] = useState<string | null>(null);
  const [draftInput, setDraftInput] = useState<NewItemInput | null>(null);
  const [draftSources, setDraftSources] = useState<Record<string, string>>({});
  const [merging, setMerging] = useState(false);

  const orderedCollections = useMemo(
    () => flattenCollectionTree(buildCollectionTree(collections)),
    [collections]
  );

  const activeCollectionName =
    scope === "all"
      ? "Entire Library"
      : collections.find((c) => c.key === scope)?.name ?? "Collection";

  useEffect(() => {
    setSelectedGroupIds(new Set());
    setActiveGroupId(null);
    setFilterText("");
  }, [scope]);

  const groups = summary?.groups ?? [];

  const filteredGroups = useMemo(() => {
    const q = filterText.trim().toLowerCase();
    return groups.filter((g) => {
      if (confFilter !== "all" && g.confidence !== confFilter) return false;
      if (!q) return true;
      return (
        g.recommended.mergedInput.title.toLowerCase().includes(q) ||
        (g.recommended.mergedInput.doi ?? "").toLowerCase().includes(q) ||
        g.items.some((it) =>
          formatCreatorsShort(it).toLowerCase().includes(q)
        )
      );
    });
  }, [groups, confFilter, filterText]);

  const activeGroup: DuplicateGroup | null = useMemo(() => {
    if (!filteredGroups.length) return null;
    return filteredGroups.find((g) => g.id === activeGroupId) ?? filteredGroups[0];
  }, [filteredGroups, activeGroupId]);

  useEffect(() => {
    if (!activeGroup) {
      setDraftInput(null);
      setDraftSources({});
      return;
    }
    setActiveGroupId(activeGroup.id);
    setDraftInput(activeGroup.recommended.mergedInput);
    setDraftSources(activeGroup.recommended.fieldSources);
  }, [activeGroup?.id]);

  function toggleChecked(id: string) {
    setSelectedGroupIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function pickFieldFromCopy(field: string, copy: Item) {
    if (!draftInput) return;
    setDraftSources((prev) => ({ ...prev, [field]: copy.key }));
    if (field === "title") {
      setDraftInput({ ...draftInput, title: copy.title });
    } else if (field === "abstractNote") {
      setDraftInput({ ...draftInput, abstractNote: copy.abstractNote });
    } else if (field === "publicationTitle") {
      setDraftInput({ ...draftInput, publicationTitle: copy.publicationTitle });
    } else if (field === "creators") {
      setDraftInput({ ...draftInput, creators: copy.creators });
    } else if (field === "doi") {
      setDraftInput({ ...draftInput, doi: copy.doi });
    } else if (field === "date") {
      setDraftInput({ ...draftInput, date: copy.date, year: copy.year });
    } else if (field === "url") {
      setDraftInput({ ...draftInput, url: copy.url });
    } else if (field === "itemType") {
      setDraftInput({ ...draftInput, itemType: copy.itemType });
    }
  }

  async function handleMergeSingle() {
    if (!activeGroup || !draftInput) return;
    setMerging(true);
    try {
      await onMergeGroup(
        activeGroup.recommended.masterKey,
        activeGroup.recommended.duplicateKeys,
        draftInput
      );
      setSelectedGroupIds((prev) => {
        const next = new Set(prev);
        next.delete(activeGroup.id);
        return next;
      });
    } finally {
      setMerging(false);
    }
  }

  async function handleBatch(mode: "all_high" | "all" | "selected") {
    setMerging(true);
    try {
      const ids = mode === "selected" ? Array.from(selectedGroupIds) : undefined;
      await onBatchMerge(mode, ids);
      setSelectedGroupIds(new Set());
    } finally {
      setMerging(false);
    }
  }

  const highCount = summary?.highConfidenceGroups ?? 0;
  const mediumCount = (summary?.totalGroups ?? 0) - highCount;

  return (
    <section className="q-center">
      <div className="q-pane-header">
        <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
          <h1
            className="q-pane-title"
            style={{ display: "inline-flex", alignItems: "center", gap: 7 }}
          >
            <Layers size={16} strokeWidth={1.7} />
            {scope === "all" ? "Duplicate Items" : `Duplicates in ${activeCollectionName}`}
          </h1>
          <span className="q-pane-meta">
            {loading
              ? scope === "all"
                ? "Scanning library…"
                : `Scanning ${activeCollectionName}…`
              : `${summary?.totalGroups ?? 0} groups · ${summary?.totalRedundantItems ?? 0} redundant copies`}
          </span>
        </div>

        <div className="q-pane-actions">
          <div className="q-dedupe-scope-bar">
            {scope !== "all" && (
              <button
                type="button"
                className="q-btn"
                onClick={() => onChangeScope("all")}
                title="Switch to global duplicates across entire library"
              >
                <Globe size={13} strokeWidth={1.7} />
                Global ({globalDuplicateCount})
              </button>
            )}
            <label className="q-sr-only" htmlFor="dedupe-scope-select">
              Duplicate scope
            </label>
            <select
              id="dedupe-scope-select"
              className="q-select q-dedupe-scope-select"
              value={scope}
              onChange={(e) => onChangeScope(e.target.value)}
              title="Scope duplicates globally or to a specific collection"
            >
              <option value="all">Global — Entire Library ({globalDuplicateCount})</option>
              {orderedCollections.map((node) => {
                const dupCount = duplicateCountsByCollection[node.collection.key] ?? 0;
                const indent = node.depth > 0 ? `${"  ".repeat(node.depth)}└─ ` : "";
                return (
                  <option key={node.collection.key} value={node.collection.key}>
                    {`${indent}${node.collection.name}${dupCount > 0 ? ` (${dupCount})` : ""}`}
                  </option>
                );
              })}
            </select>
          </div>

          {selectedGroupIds.size > 0 && (
            <button
              type="button"
              className="q-btn"
              disabled={merging}
              onClick={() => void handleBatch("selected")}
            >
              <GitMerge size={13} strokeWidth={1.7} />
              Merge Selected ({selectedGroupIds.size})
            </button>
          )}
          {highCount > 0 && (
            <button
              type="button"
              className="q-btn q-btn-primary"
              disabled={merging}
              onClick={() => void handleBatch("all_high")}
            >
              <Sparkles size={13} strokeWidth={1.7} />
              {merging
                ? "Merging…"
                : scope === "all"
                ? `Smart Merge All High-Confidence (${highCount})`
                : `Smart Merge High-Confidence (${highCount})`}
            </button>
          )}
        </div>
      </div>

      {loading && !summary ? (
        <div className="q-studio-scroll">
          <div className="q-empty-state">
            <div className="q-empty-icon" aria-hidden="true">
              <Loader2 size={18} strokeWidth={1.8} className="q-spin" />
            </div>
            <h2>
              {scope === "all"
                ? "Scanning entire library for duplicates…"
                : `Scanning "${activeCollectionName}" for duplicates…`}
            </h2>
            <p>Comparing DOIs, arXiv IDs, titles, and author metadata.</p>
          </div>
        </div>
      ) : groups.length === 0 ? (
        <div className="q-studio-scroll">
          <div className="q-empty-state">
            <h2>
              {scope === "all"
                ? "No duplicate papers detected"
                : `No duplicates in "${activeCollectionName}"`}
            </h2>
            <p>
              {scope === "all"
                ? "All active items in your library have unique DOIs, arXiv IDs, and titles."
                : "All papers in this collection (and its subcollections) have unique DOIs, arXiv IDs, and titles."}
            </p>
            <div className="q-empty-actions">
              {scope !== "all" && globalDuplicateCount > 0 && (
                <button
                  type="button"
                  className="q-btn"
                  onClick={() => onChangeScope("all")}
                >
                  <Globe size={14} strokeWidth={1.7} />
                  View Global Duplicates ({globalDuplicateCount})
                </button>
              )}
              <button type="button" className="q-btn q-btn-primary" onClick={onOpenLibrary}>
                <Folder size={14} strokeWidth={1.7} />
                {scope === "all" ? "Return to Library" : `Back to ${activeCollectionName}`}
              </button>
            </div>
          </div>
        </div>
      ) : (
        <div className="q-dedupe-shell">
          <div className="q-dedupe-list-col">
            <div className="q-dedupe-toolbar">
              <input
                className="q-input"
                type="search"
                placeholder="Filter duplicates by title, author, DOI…"
                value={filterText}
                onChange={(e) => setFilterText(e.target.value)}
              />
              <div className="q-dedupe-subbar">
                <div className="q-segmented" role="tablist" aria-label="Confidence filter">
                  <button
                    type="button"
                    role="tab"
                    aria-selected={confFilter === "all"}
                    className={`q-seg-btn ${confFilter === "all" ? "is-active" : ""}`}
                    onClick={() => setConfFilter("all")}
                  >
                    All ({summary?.totalGroups ?? 0})
                  </button>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={confFilter === "high"}
                    className={`q-seg-btn ${confFilter === "high" ? "is-active" : ""}`}
                    onClick={() => setConfFilter("high")}
                  >
                    High ({highCount})
                  </button>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={confFilter === "medium"}
                    className={`q-seg-btn ${confFilter === "medium" ? "is-active" : ""}`}
                    onClick={() => setConfFilter("medium")}
                  >
                    Review ({mediumCount})
                  </button>
                </div>

                <div style={{ display: "flex", gap: 6 }}>
                  <button
                    type="button"
                    className="q-link-btn"
                    onClick={() => {
                      const next = new Set(selectedGroupIds);
                      for (const g of filteredGroups) next.add(g.id);
                      setSelectedGroupIds(next);
                    }}
                  >
                    Select visible
                  </button>
                  {selectedGroupIds.size > 0 && (
                    <button
                      type="button"
                      className="q-link-btn"
                      onClick={() => setSelectedGroupIds(new Set())}
                    >
                      Clear
                    </button>
                  )}
                </div>
              </div>
            </div>

            <div className="q-dedupe-list">
              {filteredGroups.map((g) => {
                const isActive = activeGroup?.id === g.id;
                const isChecked = selectedGroupIds.has(g.id);
                return (
                  <div
                    key={g.id}
                    className={`q-dedupe-row ${isActive ? "is-active" : ""}`}
                    onClick={() => setActiveGroupId(g.id)}
                  >
                    <input
                      type="checkbox"
                      checked={isChecked}
                      onClick={(e) => e.stopPropagation()}
                      onChange={() => toggleChecked(g.id)}
                      aria-label={`Select ${g.recommended.mergedInput.title}`}
                    />
                    <div className="q-dedupe-row-body">
                      <div className="q-dedupe-row-title">
                        {g.recommended.mergedInput.title}
                      </div>
                      <div className="q-dedupe-row-meta">
                        <span className="q-dedupe-pill">×{g.items.length}</span>
                        {g.reasons.map((r) => (
                          <span
                            key={r}
                            className={`q-dedupe-badge ${
                              g.confidence === "high" ? "is-high" : "is-med"
                            }`}
                          >
                            {REASON_LABELS[r] ?? r}
                          </span>
                        ))}
                        {g.recommended.gains.slice(0, 3).map((gain) => (
                          <span key={gain} className="q-dedupe-gain">
                            {gain}
                          </span>
                        ))}
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="q-dedupe-detail-col">
            {activeGroup && draftInput ? (
              <div className="q-dedupe-detail-inner">
                <div className="q-panel-box">
                  <div className="q-section-head" style={{ marginBottom: 4 }}>
                    <span>Smart Merge Preview ({activeGroup.items.length} versions → 1)</span>
                    <button
                      type="button"
                      className="q-btn q-btn-primary"
                      disabled={merging}
                      onClick={() => void handleMergeSingle()}
                    >
                      <GitMerge size={14} strokeWidth={1.7} />
                      {merging ? "Merging…" : "Merge This Group"}
                    </button>
                  </div>

                  <p style={{ margin: 0, fontSize: 12.5, color: "var(--muted)" }}>
                    Quire automatically selected the cleanest, richest field across all copies. Click any
                    copy chip below a field to override it before merging.
                  </p>

                  {activeGroup.confidence === "medium" && (
                    <div className="q-dedupe-review-note">
                      Review before merging — these copies matched on partial metadata or differ in
                      year or identifiers. Verify they are the same paper before merging.
                    </div>
                  )}

                  <div className="q-dedupe-preserved">
                    <span>
                      Preserved:{" "}
                      <strong>{draftInput.collections?.length ?? 0}</strong> collections ·{" "}
                      <strong>{draftInput.tags?.length ?? 0}</strong> tags ·{" "}
                      <strong>{activeGroup.recommended.totalAttachments}</strong> files ·{" "}
                      <strong>{activeGroup.recommended.totalNotes}</strong> notes ·{" "}
                      <strong>{activeGroup.recommended.totalAnnotations}</strong> highlights
                    </span>
                  </div>

                  {(draftInput.collections?.length ?? 0) > 0 && (
                    <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
                      {draftInput.collections!.map((ckey) => {
                        const cname =
                          collections.find((c) => c.key === ckey)?.name ?? ckey;
                        return (
                          <span key={ckey} className="q-inline-col-badge">
                            {cname}
                          </span>
                        );
                      })}
                    </div>
                  )}
                </div>

                {(
                  [
                    {
                      field: "title",
                      label: "Title",
                      value: draftInput.title,
                      extract: (it: Item) => it.title,
                    },
                    {
                      field: "creators",
                      label: "Authors",
                      value: (draftInput.creators ?? [])
                        .map((c) => `${c.firstName} ${c.lastName}`.trim())
                        .filter(Boolean)
                        .join(", "),
                      extract: formatCreatorsShort,
                    },
                    {
                      field: "publicationTitle",
                      label: "Venue / Journal",
                      value: draftInput.publicationTitle || "—",
                      extract: (it: Item) => it.publicationTitle || "—",
                    },
                    {
                      field: "date",
                      label: "Year / Date",
                      value:
                        draftInput.date ||
                        (draftInput.year ? String(draftInput.year) : "—"),
                      extract: (it: Item) =>
                        it.date || (it.year ? String(it.year) : "—"),
                    },
                    {
                      field: "doi",
                      label: "DOI",
                      value: draftInput.doi || "—",
                      extract: (it: Item) => it.doi || "—",
                    },
                    {
                      field: "abstractNote",
                      label: "Abstract",
                      value: draftInput.abstractNote || "No abstract",
                      extract: (it: Item) => it.abstractNote || "No abstract",
                    },
                  ] as const
                ).map((row) => (
                  <div key={row.field} className="q-panel-box">
                    <div className="q-field-label">{row.label}</div>
                    {row.field === "title" ? (
                      <input
                        type="text"
                        className="q-input q-dedupe-title-input"
                        value={draftInput.title}
                        onChange={(e) =>
                          setDraftInput({ ...draftInput, title: e.target.value })
                        }
                        aria-label="Merged paper title"
                      />
                    ) : (
                      <div
                        className={
                          row.field === "abstractNote"
                            ? "q-abstract-body"
                            : "q-dedupe-field-val"
                        }
                      >
                        {row.value}
                      </div>
                    )}
                    <div className="q-dedupe-choices">
                      {activeGroup.items.map((copy, idx) => {
                        const copyVal = row.extract(copy);
                        const isPicked = draftSources[row.field] === copy.key;
                        const colNames = copy.collections
                          .map(
                            (ck) => collections.find((c) => c.key === ck)?.name ?? ck
                          )
                          .join(", ");
                        return (
                          <button
                            key={copy.key}
                            type="button"
                            className={`q-choice-chip ${isPicked ? "is-picked" : ""}`}
                            onClick={() => pickFieldFromCopy(row.field, copy)}
                            title={copyVal}
                          >
                            {isPicked && <Check size={11} strokeWidth={2} />}
                            <span>
                              Copy {idx + 1}
                              {colNames ? ` (${colNames})` : ""}:
                            </span>{" "}
                            <span className="q-choice-preview">
                              {copyVal.slice(0, 64)}
                              {copyVal.length > 64 ? "…" : ""}
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="q-empty-state">
                <h2>Select a duplicate group</h2>
                <p>Click any group on the left to inspect and merge versions.</p>
              </div>
            )}
          </div>
        </div>
      )}
    </section>
  );
}
