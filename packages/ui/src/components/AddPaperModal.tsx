import { useEffect, useMemo, useState } from "react";
import { Loader2, Plus, Search } from "lucide-react";
import type { QuireClient } from "../api/client";
import type { Collection, NewItemInput } from "../types";
import { buildCollectionTree, flattenCollectionTree } from "../utils/collections";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "./ui/Dialog";

interface AddPaperModalProps {
  open: boolean;
  client: QuireClient;
  collections: Collection[];
  activeCollection: string;
  onOpenChange: (open: boolean) => void;
  onCreateItem: (input: NewItemInput) => Promise<void>;
}

export function AddPaperModal({
  open,
  client,
  collections,
  activeCollection,
  onOpenChange,
  onCreateItem,
}: AddPaperModalProps) {
  const [mode, setMode] = useState<"lookup" | "manual">("lookup");
  const [identifier, setIdentifier] = useState("");
  const [resolving, setResolving] = useState(false);
  const [resolveError, setResolveError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const [itemType, setItemType] = useState("journalArticle");
  const [title, setTitle] = useState("");
  const [authorsText, setAuthorsText] = useState("");
  const [year, setYear] = useState("");
  const [venue, setVenue] = useState("");
  const [doi, setDoi] = useState("");
  const [url, setUrl] = useState("");
  const [abstractNote, setAbstractNote] = useState("");
  const [tagsRaw, setTagsRaw] = useState("");
  const [targetCollection, setTargetCollection] = useState<string>(
    activeCollection !== "all" ? activeCollection : ""
  );
  const [hasPreview, setHasPreview] = useState(false);

  const orderedCollections = useMemo(
    () => flattenCollectionTree(buildCollectionTree(collections)),
    [collections]
  );

  useEffect(() => {
    if (open) {
      setMode("lookup");
      setIdentifier("");
      setResolveError(null);
      setHasPreview(false);
      setItemType("journalArticle");
      setTitle("");
      setAuthorsText("");
      setYear("");
      setVenue("");
      setDoi("");
      setUrl("");
      setAbstractNote("");
      setTagsRaw("");
      setTargetCollection(activeCollection !== "all" ? activeCollection : "");
    }
  }, [open, activeCollection]);

  async function handleLookup(e: React.FormEvent) {
    e.preventDefault();
    const q = identifier.trim();
    if (!q) return;
    setResolving(true);
    setResolveError(null);
    try {
      const resolved = await client.resolveIdentifier(q);
      setItemType(resolved.itemType || "journalArticle");
      setTitle(resolved.title || "");
      setAuthorsText(
        (resolved.creators ?? [])
          .map((c) => `${c.firstName} ${c.lastName}`.trim())
          .filter(Boolean)
          .join("; ")
      );
      setYear(resolved.year ? String(resolved.year) : resolved.date || "");
      setVenue(resolved.publicationTitle || "");
      setDoi(resolved.doi || "");
      setUrl(resolved.url || "");
      setAbstractNote(resolved.abstractNote || "");
      setHasPreview(true);
    } catch (err) {
      setResolveError(
        err instanceof Error ? err.message : "Could not resolve DOI or arXiv identifier"
      );
    } finally {
      setResolving(false);
    }
  }

  async function handleSave(e: React.FormEvent) {
    e.preventDefault();
    if (!title.trim()) return;
    setSaving(true);
    try {
      const creators = authorsText
        .split(/[;,]/)
        .map((s) => s.trim())
        .filter(Boolean)
        .map((full, index) => {
          const parts = full.split(/\s+/);
          return {
            firstName: parts.length > 1 ? parts.slice(0, -1).join(" ") : "",
            lastName: parts[parts.length - 1] ?? "",
            creatorType: "author",
            orderIndex: index,
          };
        });
      const parsedYear = Number.parseInt(year.trim(), 10);
      await onCreateItem({
        itemType,
        title: title.trim(),
        abstractNote: abstractNote.trim(),
        publicationTitle: venue.trim(),
        date: year.trim(),
        year: Number.isFinite(parsedYear) ? parsedYear : null,
        doi: doi.trim(),
        url: url.trim(),
        creators,
        tags: tagsRaw
          .split(",")
          .map((t) => t.trim())
          .filter(Boolean),
        collections: targetCollection ? [targetCollection] : [],
      });
      onOpenChange(false);
    } finally {
      setSaving(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="q-dialog-wide">
        <DialogHeader>
          <DialogTitle>
            <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
              <Plus size={16} strokeWidth={1.7} />
              Add Paper
            </span>
          </DialogTitle>
          <DialogDescription>
            Fetch verified citation metadata directly by DOI or arXiv ID, or enter fields manually.
          </DialogDescription>
        </DialogHeader>

        <div className="q-dialog-body">
          <div className="q-segmented" role="tablist" aria-label="Add paper mode">
            <button
              type="button"
              role="tab"
              aria-selected={mode === "lookup"}
              className={`q-seg-btn ${mode === "lookup" ? "is-active" : ""}`}
              onClick={() => setMode("lookup")}
            >
              Lookup by DOI / arXiv ID
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={mode === "manual"}
              className={`q-seg-btn ${mode === "manual" ? "is-active" : ""}`}
              onClick={() => setMode("manual")}
            >
              Manual Entry
            </button>
          </div>

          {mode === "lookup" && (
            <form onSubmit={handleLookup} className="q-lookup-bar">
              <input
                className="q-input"
                type="text"
                placeholder="Paste DOI (e.g. 10.1038/s41586-021-03819-2) or arXiv ID (e.g. 2401.12345)"
                value={identifier}
                onChange={(e) => setIdentifier(e.target.value)}
                autoFocus
              />
              <button
                type="submit"
                className="q-btn q-btn-primary"
                disabled={!identifier.trim() || resolving}
              >
                {resolving ? (
                  <Loader2 size={14} className="q-spin" />
                ) : (
                  <Search size={14} strokeWidth={1.7} />
                )}
                {resolving ? "Looking up…" : "Lookup"}
              </button>
            </form>
          )}

          {resolveError && <div className="q-error-banner">{resolveError}</div>}

          {(mode === "manual" || hasPreview) && (
            <form onSubmit={handleSave} className="q-dialog-form-grid">
              <div className="q-field-row q-grid-span-2">
                <label className="q-field-label" htmlFor="add-paper-title">
                  Title
                </label>
                <input
                  id="add-paper-title"
                  className="q-input"
                  value={title}
                  onChange={(e) => setTitle(e.target.value)}
                  placeholder="Full paper title"
                  required
                  autoFocus={mode === "manual"}
                />
              </div>

              <div className="q-field-row q-grid-span-2">
                <label className="q-field-label" htmlFor="add-paper-authors">
                  Authors (semicolon-separated)
                </label>
                <input
                  id="add-paper-authors"
                  className="q-input"
                  value={authorsText}
                  onChange={(e) => setAuthorsText(e.target.value)}
                  placeholder="Ada Lovelace; Grace Hopper"
                />
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="add-paper-venue">
                  Journal / Venue
                </label>
                <input
                  id="add-paper-venue"
                  className="q-input"
                  value={venue}
                  onChange={(e) => setVenue(e.target.value)}
                  placeholder="Nature, NeurIPS, arXiv…"
                />
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="add-paper-year">
                  Year
                </label>
                <input
                  id="add-paper-year"
                  className="q-input"
                  value={year}
                  onChange={(e) => setYear(e.target.value)}
                  placeholder="2026"
                />
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="add-paper-doi">
                  DOI
                </label>
                <input
                  id="add-paper-doi"
                  className="q-input"
                  value={doi}
                  onChange={(e) => setDoi(e.target.value)}
                  placeholder="10.xxxx/..."
                />
              </div>

              <div className="q-field-row">
                <label className="q-field-label" htmlFor="add-paper-collection">
                  Collection
                </label>
                <select
                  id="add-paper-collection"
                  className="q-select"
                  value={targetCollection}
                  onChange={(e) => setTargetCollection(e.target.value)}
                >
                  <option value="">Library root (no collection)</option>
                  {orderedCollections.map(({ collection, depth }) => (
                    <option key={collection.key} value={collection.key}>
                      {"\u00A0".repeat(depth * 3)}
                      {depth > 0 ? "↳ " : ""}
                      {collection.name}
                    </option>
                  ))}
                </select>
              </div>

              <div className="q-field-row q-grid-span-2">
                <label className="q-field-label" htmlFor="add-paper-tags">
                  Tags (comma-separated)
                </label>
                <input
                  id="add-paper-tags"
                  className="q-input"
                  value={tagsRaw}
                  onChange={(e) => setTagsRaw(e.target.value)}
                  placeholder="sensor-fusion, autonomy"
                />
              </div>

              <div className="q-field-row q-grid-span-2">
                <label className="q-field-label" htmlFor="add-paper-abstract">
                  Abstract
                </label>
                <textarea
                  id="add-paper-abstract"
                  className="q-textarea"
                  rows={3}
                  value={abstractNote}
                  onChange={(e) => setAbstractNote(e.target.value)}
                  placeholder="Optional paper abstract…"
                />
              </div>

              <DialogFooter>
                <button
                  type="button"
                  className="q-btn"
                  onClick={() => onOpenChange(false)}
                  disabled={saving}
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="q-btn q-btn-primary"
                  disabled={!title.trim() || saving}
                >
                  {saving ? "Saving…" : "Save to Quire"}
                </button>
              </DialogFooter>
            </form>
          )}
        </div>
      </DialogContent>
    </Dialog>
  );
}
