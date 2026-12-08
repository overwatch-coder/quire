import { useEffect, useMemo, useState } from "react";
import { FolderPlus } from "lucide-react";
import type { Collection } from "../types";
import { buildCollectionTree, flattenCollectionTree } from "../utils/collections";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "./ui/Dialog";

interface NewCollectionModalProps {
  open: boolean;
  collections: Collection[];
  defaultParentKey?: string | null;
  onOpenChange: (open: boolean) => void;
  onCreateCollection: (name: string, parentKey: string | null) => Promise<void>;
}

export function NewCollectionModal({
  open,
  collections,
  defaultParentKey = null,
  onOpenChange,
  onCreateCollection,
}: NewCollectionModalProps) {
  const [name, setName] = useState("");
  const [parentKey, setParentKey] = useState<string>(defaultParentKey ?? "");
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (open) {
      setName("");
      setParentKey(defaultParentKey ?? "");
    }
  }, [open, defaultParentKey]);

  const orderedCollections = useMemo(
    () => flattenCollectionTree(buildCollectionTree(collections)),
    [collections]
  );

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    const trimmed = name.trim();
    if (!trimmed) return;
    setSubmitting(true);
    try {
      await onCreateCollection(trimmed, parentKey || null);
      onOpenChange(false);
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
              <FolderPlus size={16} strokeWidth={1.7} />
              New Collection
            </span>
          </DialogTitle>
          <DialogDescription>
            Organize papers into a top-level folder or nest a subcollection beneath an existing one.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="q-dialog-body">
          <div className="q-field-row">
            <label className="q-field-label" htmlFor="new-col-name">
              Collection name
            </label>
            <input
              id="new-col-name"
              className="q-input"
              type="text"
              placeholder="e.g. Sensor Fusion, Chapter 2, Clinical Trials"
              value={name}
              onChange={(e) => setName(e.target.value)}
              autoFocus
              required
            />
          </div>

          <div className="q-field-row">
            <label className="q-field-label" htmlFor="new-col-parent">
              Parent collection
            </label>
            <select
              id="new-col-parent"
              className="q-select"
              value={parentKey}
              onChange={(e) => setParentKey(e.target.value)}
            >
              <option value="">None (top-level collection)</option>
              {orderedCollections.map(({ collection, depth }) => (
                <option key={collection.key} value={collection.key}>
                  {"\u00A0".repeat(depth * 3)}
                  {depth > 0 ? "↳ " : ""}
                  {collection.name}
                </option>
              ))}
            </select>
          </div>

          <DialogFooter>
            <button
              type="button"
              className="q-btn"
              onClick={() => onOpenChange(false)}
              disabled={submitting}
            >
              Cancel
            </button>
            <button
              type="submit"
              className="q-btn q-btn-primary"
              disabled={!name.trim() || submitting}
            >
              {submitting ? "Creating…" : "Create collection"}
            </button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
