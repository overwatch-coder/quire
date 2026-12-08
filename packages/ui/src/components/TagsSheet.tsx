import { useEffect, useMemo, useState } from "react";
import { Search, Tag, X } from "lucide-react";
import type { Item } from "../types";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "./ui/Sheet";

interface TagsSheetProps {
  open: boolean;
  items: Item[];
  tags: string[];
  activeTag: string | null;
  onOpenChange: (open: boolean) => void;
  onSelectTag: (tag: string | null) => void;
}

const PAGE_STEP = 150;

export function TagsSheet({
  open,
  items,
  tags,
  activeTag,
  onOpenChange,
  onSelectTag,
}: TagsSheetProps) {
  const [query, setQuery] = useState("");
  const [sortBy, setSortBy] = useState<"count" | "alpha">("count");
  const [limit, setLimit] = useState(PAGE_STEP);

  useEffect(() => {
    if (open) {
      setLimit(PAGE_STEP);
    }
  }, [open]);

  // Single O(N) pass over items instead of O(tags * items)
  const tagCounts = useMemo(() => {
    const counts = new Map<string, number>();
    for (const item of items) {
      for (const t of item.tags) {
        counts.set(t, (counts.get(t) ?? 0) + 1);
      }
    }
    return counts;
  }, [items]);

  const sortedTags = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = q
      ? tags.filter((t) => t.toLowerCase().includes(q))
      : [...tags];
    if (sortBy === "count") {
      list.sort(
        (a, b) =>
          (tagCounts.get(b) ?? 0) - (tagCounts.get(a) ?? 0) ||
          a.localeCompare(b)
      );
    } else {
      list.sort((a, b) => a.localeCompare(b));
    }
    return list;
  }, [tags, query, sortBy, tagCounts]);

  const visibleTags = sortedTags.slice(0, limit);
  const remaining = Math.max(0, sortedTags.length - visibleTags.length);

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent side="right">
        <SheetHeader>
          <SheetTitle>
            <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
              <Tag size={16} strokeWidth={1.7} />
              Tags ({tags.length})
            </span>
          </SheetTitle>
          <SheetDescription>
            Filter papers across your library without cluttering the collection sidebar.
          </SheetDescription>
        </SheetHeader>

        <div className="q-sheet-body">
          <div className="q-search-wrap" style={{ width: "100%" }}>
            <span className="q-search-icon" aria-hidden="true">
              <Search size={14} strokeWidth={1.7} />
            </span>
            <input
              className="q-search-input"
              type="search"
              placeholder={`Filter ${tags.length} tags…`}
              value={query}
              onChange={(e) => {
                setQuery(e.target.value);
                setLimit(PAGE_STEP);
              }}
              autoFocus
            />
          </div>

          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
            <div className="q-segmented" role="tablist" aria-label="Sort tags">
              <button
                type="button"
                role="tab"
                aria-selected={sortBy === "count"}
                className={`q-seg-btn ${sortBy === "count" ? "is-active" : ""}`}
                onClick={() => setSortBy("count")}
              >
                Most used
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={sortBy === "alpha"}
                className={`q-seg-btn ${sortBy === "alpha" ? "is-active" : ""}`}
                onClick={() => setSortBy("alpha")}
              >
                A–Z
              </button>
            </div>
            <span className="q-mono-sub">{sortedTags.length} shown</span>
          </div>

          {activeTag && (
            <div className="q-tag-active-bar">
              <span style={{ fontSize: 12.5 }}>
                Active filter: <strong>{activeTag}</strong>
              </span>
              <button
                type="button"
                className="q-btn"
                style={{ height: 24, padding: "0 8px", fontSize: 12 }}
                onClick={() => {
                  onSelectTag(null);
                  onOpenChange(false);
                }}
              >
                <X size={12} strokeWidth={1.7} />
                Clear
              </button>
            </div>
          )}

          <div className="q-tag-sheet-list">
            {sortedTags.length === 0 ? (
              <div style={{ padding: 12, fontSize: 12.5, color: "var(--muted)" }}>
                No tags matched "{query}".
              </div>
            ) : (
              visibleTags.map((tag) => {
                const count = tagCounts.get(tag) ?? 0;
                const isActive = activeTag === tag;
                return (
                  <button
                    key={tag}
                    type="button"
                    className={`q-rail-item q-tag-sheet-row ${isActive ? "is-active" : ""}`}
                    onClick={() => {
                      onSelectTag(isActive ? null : tag);
                      onOpenChange(false);
                    }}
                  >
                    <span className="q-rail-item-left">
                      <Tag size={13} strokeWidth={1.6} />
                      <span className="q-rail-name">{tag}</span>
                    </span>
                    <span className="q-rail-count">{count}</span>
                  </button>
                );
              })
            )}
          </div>

          {remaining > 0 && (
            <button
              type="button"
              className="q-btn"
              onClick={() => setLimit((prev) => prev + PAGE_STEP)}
            >
              Show next {Math.min(PAGE_STEP, remaining)} tags ({remaining} more)
            </button>
          )}
        </div>
      </SheetContent>
    </Sheet>
  );
}
