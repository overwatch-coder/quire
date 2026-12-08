import { useEffect, useMemo, useState } from "react";
import { Copy, Download, Plus, Trash2 } from "lucide-react";
import type { QuireClient } from "../api/client";
import type { Collection, ExportFormat, ExportProfile, ExportResult, Item } from "../types";
import {
  buildCollectionTree,
  flattenCollectionTree,
  getDescendantCollectionKeys,
} from "../utils/collections";

export type ExportScopeMode = "all" | "collection" | "selected";

interface ExportStudioViewProps {
  client: QuireClient;
  profiles: ExportProfile[];
  items: Item[];
  collections: Collection[];
  initialScopeMode?: ExportScopeMode;
  checkedKeys: Set<string>;
  onChangeCheckedKeys: (next: Set<string>) => void;
  onRefreshProfiles: () => Promise<void>;
  onNotify: (msg: string) => void;
}

const FORMAT_EXT: Record<ExportFormat, string> = {
  bibtex: "bib",
  biblatex: "bib",
  ris: "ris",
  csl_json: "json",
  obsidian_markdown: "md",
};

export function ExportStudioView({
  client,
  profiles,
  items,
  collections,
  initialScopeMode,
  checkedKeys,
  onChangeCheckedKeys,
  onRefreshProfiles,
  onNotify,
}: ExportStudioViewProps) {
  const [selectedId, setSelectedId] = useState<string>(profiles[0]?.id ?? "");
  const [draft, setDraft] = useState<ExportProfile | null>(profiles[0] ?? null);
  const [result, setResult] = useState<ExportResult | null>(null);

  const [scopeMode, setScopeMode] = useState<ExportScopeMode>(
    initialScopeMode ?? (checkedKeys.size > 0 ? "selected" : "all")
  );
  const [scopeCollectionKey, setScopeCollectionKey] = useState<string>(
    collections[0]?.key ?? ""
  );
  const [includeSubcollections, setIncludeSubcollections] = useState(true);
  const [paperFilter, setPaperFilter] = useState("");

  useEffect(() => {
    if (initialScopeMode) {
      setScopeMode(initialScopeMode);
    }
  }, [initialScopeMode]);

  useEffect(() => {
    if (!collections.length) return;
    if (!collections.some((c) => c.key === scopeCollectionKey)) {
      setScopeCollectionKey(collections[0].key);
    }
  }, [collections, scopeCollectionKey]);

  useEffect(() => {
    if (!profiles.length) return;
    const match = profiles.find((p) => p.id === selectedId) ?? profiles[0];
    setSelectedId(match.id);
    setDraft(match);
  }, [profiles, selectedId]);

  const orderedCollections = useMemo(
    () => flattenCollectionTree(buildCollectionTree(collections)),
    [collections]
  );

  const filteredPickList = useMemo(() => {
    const q = paperFilter.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (i) =>
        i.title.toLowerCase().includes(q) ||
        i.citekey.toLowerCase().includes(q) ||
        i.creators.some((c) =>
          `${c.firstName} ${c.lastName}`.toLowerCase().includes(q)
        )
    );
  }, [items, paperFilter]);

  const targetItemKeys = useMemo<string[] | undefined>(() => {
    if (scopeMode === "all") return undefined;
    if (scopeMode === "collection") {
      if (!scopeCollectionKey) return [];
      const colSet = includeSubcollections
        ? getDescendantCollectionKeys(collections, scopeCollectionKey)
        : new Set([scopeCollectionKey]);
      return items
        .filter((i) => i.collections.some((k) => colSet.has(k)))
        .map((i) => i.key);
    }
    return Array.from(checkedKeys);
  }, [scopeMode, scopeCollectionKey, includeSubcollections, collections, items, checkedKeys]);

  useEffect(() => {
    if (!draft) return;
    let cancelled = false;
    client
      .exportPreview(draft, targetItemKeys)
      .then((res) => {
        if (!cancelled) setResult(res);
      })
      .catch(() => {
        if (!cancelled) setResult(null);
      });
    return () => {
      cancelled = true;
    };
  }, [client, draft, targetItemKeys]);

  async function saveProfile() {
    if (!draft) return;
    await client.upsertExportProfile(draft);
    await onRefreshProfiles();
    onNotify(`Saved export profile "${draft.name}"`);
  }

  async function createNewProfile() {
    const id = `custom-${Date.now().toString(36)}`;
    const next: ExportProfile = {
      id,
      name: "Custom Export Profile",
      format: "bibtex",
      fieldFilterMode: "exclude_listed",
      fieldList: ["file"],
      excludedTags: ["_private"],
      skipItemsWithExcludedTags: true,
      includeNotes: false,
      includeAnnotations: false,
      includeFilePaths: false,
      includeUrls: true,
      includeAbstract: false,
    };
    await client.upsertExportProfile(next);
    await onRefreshProfiles();
    setSelectedId(id);
  }

  async function removeProfile() {
    if (!draft) return;
    await client.deleteExportProfile(draft.id);
    await onRefreshProfiles();
    onNotify(`Deleted profile "${draft.name}"`);
  }

  function downloadFile() {
    if (!draft || !result) return;
    const blob = new Blob([result.output], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `quire-export.${FORMAT_EXT[draft.format]}`;
    a.click();
    URL.revokeObjectURL(url);
  }

  function togglePaper(key: string) {
    const next = new Set(checkedKeys);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    onChangeCheckedKeys(next);
  }

  const strippedTotal = result
    ? Object.values(result.strippedFieldsSummary).reduce((a, b) => a + b, 0)
    : 0;

  return (
    <section className="q-center">
      <div className="q-pane-header">
        <h1 className="q-pane-title">Export Profiles</h1>
        <div className="q-pane-actions">
          <button type="button" className="q-btn" onClick={createNewProfile}>
            <Plus size={14} strokeWidth={1.7} />
            New profile
          </button>
        </div>
      </div>

      <div className="q-studio-scroll">
        {!draft ? (
          <div className="q-empty-state">
            <h2>No export profiles configured</h2>
            <p>Create a rule-based profile to control exactly what leaves your library.</p>
          </div>
        ) : (
          <div className="q-studio-grid">
            <div className="q-panel-box">
              <div className="q-field-row">
                <label className="q-field-label" htmlFor="exp-profile-sel">
                  Active profile
                </label>
                <select
                  id="exp-profile-sel"
                  className="q-select"
                  value={draft.id}
                  onChange={(e) => setSelectedId(e.target.value)}
                >
                  {profiles.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="exp-name">
                  Profile name
                </label>
                <input
                  id="exp-name"
                  className="q-input"
                  value={draft.name}
                  onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                />
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="exp-fmt">
                  Output format
                </label>
                <select
                  id="exp-fmt"
                  className="q-select"
                  value={draft.format}
                  onChange={(e) =>
                    setDraft({ ...draft, format: e.target.value as ExportFormat })
                  }
                >
                  <option value="bibtex">BibTeX (.bib)</option>
                  <option value="biblatex">BibLaTeX (.bib)</option>
                  <option value="obsidian_markdown">Obsidian Markdown (.md)</option>
                  <option value="csl_json">CSL JSON (.json)</option>
                  <option value="ris">RIS (.ris)</option>
                </select>
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="exp-fields">
                  Excluded fields (comma-separated)
                </label>
                <input
                  id="exp-fields"
                  className="q-input"
                  value={draft.fieldList.join(", ")}
                  onChange={(e) =>
                    setDraft({
                      ...draft,
                      fieldList: e.target.value
                        .split(",")
                        .map((s) => s.trim())
                        .filter(Boolean),
                    })
                  }
                />
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="exp-tags">
                  Excluded tags (comma-separated)
                </label>
                <input
                  id="exp-tags"
                  className="q-input"
                  value={draft.excludedTags.join(", ")}
                  onChange={(e) =>
                    setDraft({
                      ...draft,
                      excludedTags: e.target.value
                        .split(",")
                        .map((s) => s.trim())
                        .filter(Boolean),
                    })
                  }
                />
              </div>

              <div className="q-proof-checks">
                <label className="q-check">
                  <input
                    type="checkbox"
                    checked={draft.includeAbstract}
                    onChange={(e) => setDraft({ ...draft, includeAbstract: e.target.checked })}
                  />
                  Include abstract
                </label>
                <label className="q-check">
                  <input
                    type="checkbox"
                    checked={draft.includeUrls}
                    onChange={(e) => setDraft({ ...draft, includeUrls: e.target.checked })}
                  />
                  Include URLs
                </label>
                <label className="q-check">
                  <input
                    type="checkbox"
                    checked={draft.includeFilePaths}
                    onChange={(e) => setDraft({ ...draft, includeFilePaths: e.target.checked })}
                  />
                  Include file paths
                </label>
                <label className="q-check">
                  <input
                    type="checkbox"
                    checked={draft.includeNotes}
                    onChange={(e) => setDraft({ ...draft, includeNotes: e.target.checked })}
                  />
                  Include notes
                </label>
                <label className="q-check">
                  <input
                    type="checkbox"
                    checked={draft.includeAnnotations}
                    onChange={(e) =>
                      setDraft({ ...draft, includeAnnotations: e.target.checked })
                    }
                  />
                  Include annotations
                </label>
                <label className="q-check">
                  <input
                    type="checkbox"
                    checked={draft.skipItemsWithExcludedTags}
                    onChange={(e) =>
                      setDraft({ ...draft, skipItemsWithExcludedTags: e.target.checked })
                    }
                  />
                  Skip items with excluded tags
                </label>
              </div>

              <div style={{ display: "flex", gap: 8, justifyContent: "space-between" }}>
                <button type="button" className="q-btn" onClick={removeProfile}>
                  <Trash2 size={13} strokeWidth={1.7} />
                  Delete
                </button>
                <button type="button" className="q-btn q-btn-primary" onClick={saveProfile}>
                  Save profile
                </button>
              </div>
            </div>

            <div className="q-panel-box">
              <div className="q-section-head" style={{ marginBottom: 0 }}>
                <span>Export Scope &amp; Preview</span>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="q-btn"
                    onClick={() => {
                      if (!result?.output) return;
                      navigator.clipboard?.writeText(result.output).catch(() => {});
                      onNotify(`Copied ${result.includedCount} exported items`);
                    }}
                  >
                    <Copy size={13} strokeWidth={1.7} />
                    Copy
                  </button>
                  <button type="button" className="q-btn q-btn-primary" onClick={downloadFile}>
                    <Download size={13} strokeWidth={1.7} />
                    Download .{FORMAT_EXT[draft.format]}
                  </button>
                </div>
              </div>

              <div className="q-scope-bar">
                <div className="q-segmented" role="tablist" aria-label="Export scope">
                  <button
                    type="button"
                    role="tab"
                    aria-selected={scopeMode === "all"}
                    className={`q-seg-btn ${scopeMode === "all" ? "is-active" : ""}`}
                    onClick={() => setScopeMode("all")}
                  >
                    All Items ({items.length})
                  </button>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={scopeMode === "collection"}
                    className={`q-seg-btn ${scopeMode === "collection" ? "is-active" : ""}`}
                    onClick={() => setScopeMode("collection")}
                  >
                    Collection
                  </button>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={scopeMode === "selected"}
                    className={`q-seg-btn ${scopeMode === "selected" ? "is-active" : ""}`}
                    onClick={() => setScopeMode("selected")}
                  >
                    Select Papers ({checkedKeys.size})
                  </button>
                </div>

                {scopeMode === "collection" && (
                  <div className="q-scope-controls">
                    <select
                      className="q-select"
                      value={scopeCollectionKey}
                      onChange={(e) => setScopeCollectionKey(e.target.value)}
                      aria-label="Choose collection to export"
                    >
                      {orderedCollections.length === 0 ? (
                        <option value="">No collections available</option>
                      ) : (
                        orderedCollections.map(({ collection, depth }) => (
                          <option key={collection.key} value={collection.key}>
                            {"\u00A0".repeat(depth * 3)}
                            {depth > 0 ? "↳ " : ""}
                            {collection.name}
                          </option>
                        ))
                      )}
                    </select>
                    <label className="q-check" style={{ whiteSpace: "nowrap" }}>
                      <input
                        type="checkbox"
                        checked={includeSubcollections}
                        onChange={(e) => setIncludeSubcollections(e.target.checked)}
                      />
                      Include subcollections
                    </label>
                  </div>
                )}

                {scopeMode === "selected" && (
                  <div className="q-scope-picker">
                    <div className="q-scope-picker-head">
                      <input
                        className="q-input"
                        type="search"
                        placeholder="Filter papers by title or citekey…"
                        value={paperFilter}
                        onChange={(e) => setPaperFilter(e.target.value)}
                      />
                      <button
                        type="button"
                        className="q-btn"
                        onClick={() => {
                          const next = new Set(checkedKeys);
                          for (const it of filteredPickList) next.add(it.key);
                          onChangeCheckedKeys(next);
                        }}
                      >
                        Select visible
                      </button>
                      <button
                        type="button"
                        className="q-btn"
                        onClick={() => onChangeCheckedKeys(new Set())}
                      >
                        Clear
                      </button>
                    </div>
                    <div className="q-scope-checklist">
                      {filteredPickList.map((it) => (
                        <label key={it.key} className="q-scope-check-row">
                          <input
                            type="checkbox"
                            checked={checkedKeys.has(it.key)}
                            onChange={() => togglePaper(it.key)}
                          />
                          <span className="q-scope-check-title">{it.title}</span>
                          <span className="q-mono-sub">{it.citekey || it.key}</span>
                        </label>
                      ))}
                    </div>
                  </div>
                )}
              </div>

              <div className="q-ledger" style={{ marginBottom: 0 }}>
                <span>
                  <strong>{result?.includedCount ?? 0}</strong> included ·{" "}
                  <strong>{result?.excludedCount ?? 0}</strong> skipped ·{" "}
                  <strong>{strippedTotal}</strong> fields stripped
                </span>
              </div>

              <pre className="q-pre" style={{ maxHeight: 420 }}>
                {result?.output || "% Empty export (no papers matched your scope or filters)"}
              </pre>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}
