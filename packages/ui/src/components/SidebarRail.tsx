import { useMemo, useState } from "react";
import {
  ArrowLeftRight,
  ChevronDown,
  ChevronRight,
  Folder,
  FolderOpen,
  Layers,
  Lock,
  Plus,
  Tag,
  X,
} from "lucide-react";
import type {
  Collection,
  ConnectionStatus,
  HealthInfo,
  Item,
  WorkspaceTab,
} from "../types";
import {
  buildCollectionTree,
  getDescendantCollectionKeys,
  type CollectionNode,
} from "../utils/collections";

interface SidebarRailProps {
  items: Item[];
  collections: Collection[];
  tags: string[];
  activeTab: WorkspaceTab;
  activeCollection: string;
  activeTag: string | null;
  duplicateCount: number;
  duplicateScope: string;
  duplicateCountsByCollection: Record<string, number>;
  onSelectCollection: (key: string) => void;
  onSelectTag: (tag: string | null) => void;
  onOpenTags: () => void;
  onOpenDuplicates: (collectionKey?: string) => void;
  onOpenNewCollection: (parentKey: string | null) => void;
  onOpenZoteroSync: () => void;
  health: HealthInfo | null;
  serverOnline: boolean;
  connectionStatus: ConnectionStatus;
  initialLoading: boolean;
  onRetryConnection: () => void;
}

const RAIL_SKELETON_WIDTHS = ["64%", "78%", "52%", "70%", "58%"];

export function SidebarRail({
  items,
  collections,
  tags,
  activeTab,
  activeCollection,
  activeTag,
  duplicateCount,
  duplicateScope,
  duplicateCountsByCollection,
  onSelectCollection,
  onSelectTag,
  onOpenTags,
  onOpenDuplicates,
  onOpenNewCollection,
  onOpenZoteroSync,
  health,
  serverOnline,
  connectionStatus,
  initialLoading,
  onRetryConnection,
}: SidebarRailProps) {
  const [collectionsOpen, setCollectionsOpen] = useState(true);
  const [collapsedNodes, setCollapsedNodes] = useState<Set<string>>(() => new Set());

  const tree = useMemo(() => buildCollectionTree(collections), [collections]);

  const collectionCountsByKey = useMemo(() => {
    const map = new Map<string, number>();
    if (collections.length === 0 || items.length === 0) return map;
    const directSets = new Map<string, Set<string>>();
    for (const col of collections) {
      directSets.set(col.key, getDescendantCollectionKeys(collections, col.key));
      map.set(col.key, 0);
    }
    for (const item of items) {
      if (item.collections.length === 0) continue;
      for (const [colKey, descendants] of directSets.entries()) {
        if (item.collections.some((k) => descendants.has(k))) {
          map.set(colKey, (map.get(colKey) ?? 0) + 1);
        }
      }
    }
    return map;
  }, [collections, items]);

  function toggleNode(key: string) {
    setCollapsedNodes((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  }

  function renderCollectionNode(node: CollectionNode) {
    const { collection, depth, children } = node;
    const hasChildren = children.length > 0;
    const isExpanded = !collapsedNodes.has(collection.key);
    const isActive = activeTab !== "duplicates" && activeCollection === collection.key && !activeTag;
    const isDupScopeActive = activeTab === "duplicates" && duplicateScope === collection.key;
    const isPrivate =
      collection.policySync === "local_only" || collection.policyAi !== "cloud";
    const count = collectionCountsByKey.get(collection.key) ?? 0;
    const dupCount = duplicateCountsByCollection[collection.key] ?? 0;

    return (
      <div key={collection.key} className="q-tree-branch">
        <div
          className={`q-rail-item q-tree-row ${isActive ? "is-active" : ""}`}
          style={{ paddingLeft: `${8 + depth * 14}px` }}
        >
          {hasChildren ? (
            <button
              type="button"
              className="q-tree-toggle"
              onClick={(e) => {
                e.stopPropagation();
                toggleNode(collection.key);
              }}
              aria-label={isExpanded ? `Collapse ${collection.name}` : `Expand ${collection.name}`}
              title={isExpanded ? "Collapse subcollections" : "Expand subcollections"}
            >
              {isExpanded ? (
                <ChevronDown size={13} strokeWidth={1.7} />
              ) : (
                <ChevronRight size={13} strokeWidth={1.7} />
              )}
            </button>
          ) : (
            <span className="q-tree-spacer" aria-hidden="true" />
          )}

          <button
            type="button"
            className="q-tree-main-btn"
            onClick={() => {
              onSelectCollection(collection.key);
              onSelectTag(null);
            }}
            title={collection.name}
          >
            {isPrivate ? (
              <Lock size={13} strokeWidth={1.7} />
            ) : hasChildren && isExpanded ? (
              <FolderOpen size={14} strokeWidth={1.65} />
            ) : (
              <Folder size={14} strokeWidth={1.65} />
            )}
            <span className="q-rail-name">{collection.name}</span>
          </button>

          <button
            type="button"
            className="q-tree-subadd"
            onClick={(e) => {
              e.stopPropagation();
              onOpenNewCollection(collection.key);
            }}
            title={`New subcollection inside "${collection.name}"`}
            aria-label={`New subcollection inside ${collection.name}`}
          >
            <Plus size={12} strokeWidth={1.8} />
          </button>

          {dupCount > 0 && (
            <button
              type="button"
              className={`q-rail-dup-badge ${isDupScopeActive ? "is-active" : ""}`}
              onClick={(e) => {
                e.stopPropagation();
                onOpenDuplicates(collection.key);
              }}
              title={`View ${dupCount} duplicate group${dupCount === 1 ? "" : "s"} in "${collection.name}"`}
              aria-label={`View ${dupCount} duplicate groups in ${collection.name}`}
            >
              <Layers size={10} strokeWidth={1.8} />
              <span>{dupCount}</span>
            </button>
          )}

          <span className="q-rail-count">{count}</span>
        </div>

        {hasChildren && isExpanded && (
          <div className="q-tree-children">
            {children.map((child) => renderCollectionNode(child))}
          </div>
        )}
      </div>
    );
  }

  return (
    <aside className="q-rail">
      <div className="q-rail-scroll">
        <div className="q-rail-group">
          <div className="q-rail-head">
            <button
              type="button"
              className="q-rail-collapse-btn"
              onClick={() => setCollectionsOpen((v) => !v)}
              aria-expanded={collectionsOpen}
            >
              {collectionsOpen ? (
                <ChevronDown size={13} strokeWidth={1.7} />
              ) : (
                <ChevronRight size={13} strokeWidth={1.7} />
              )}
              <span className="q-rail-label">Collections</span>
            </button>
            <button
              type="button"
              className="q-rail-add"
              onClick={() => onOpenNewCollection(null)}
              title="New collection"
              aria-label="New collection"
            >
              <Plus size={14} strokeWidth={1.7} />
            </button>
          </div>

          {collectionsOpen && (
            <>
              <button
                type="button"
                className={`q-rail-item ${
                  activeTab !== "duplicates" && activeCollection === "all" && !activeTag
                    ? "is-active"
                    : ""
                }`}
                onClick={() => {
                  onSelectCollection("all");
                  onSelectTag(null);
                }}
              >
                <span className="q-rail-item-left">
                  <span className="q-tree-spacer" aria-hidden="true" />
                  <Folder size={14} strokeWidth={1.65} />
                  <span className="q-rail-name">All Items</span>
                </span>
                <span className="q-rail-count">
                  {initialLoading ? health?.itemsCount ?? "…" : items.length}
                </span>
              </button>

              <button
                type="button"
                className={`q-rail-item ${
                  activeTab === "duplicates" && duplicateScope === "all" ? "is-active" : ""
                }`}
                onClick={() => onOpenDuplicates("all")}
                title="View global duplicate papers across entire library"
              >
                <span className="q-rail-item-left">
                  <span className="q-tree-spacer" aria-hidden="true" />
                  <Layers size={14} strokeWidth={1.65} />
                  <span className="q-rail-name">Duplicate Items</span>
                </span>
                <span className="q-rail-count">
                  {initialLoading ? "…" : duplicateCount}
                </span>
              </button>

              {initialLoading && collections.length === 0
                ? RAIL_SKELETON_WIDTHS.map((width, idx) => (
                    <div key={idx} className="q-rail-skeleton" aria-hidden="true">
                      <span className="q-skeleton q-skeleton-line" style={{ width }} />
                    </div>
                  ))
                : tree.map((node) => renderCollectionNode(node))}
            </>
          )}
        </div>
      </div>

      <div className="q-rail-footer">
        <div className="q-rail-footer-tags">
          <button
            type="button"
            className={`q-btn q-rail-tags-btn ${activeTag ? "is-active" : ""}`}
            onClick={onOpenTags}
            title="Browse & filter all tags in a side sheet"
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6, minWidth: 0 }}>
              <Tag size={13} strokeWidth={1.7} />
              <span className="q-rail-name">
                {activeTag ? `Tag: ${activeTag}` : "Browse Tags"}
              </span>
            </span>
            <span className="q-rail-count">{tags.length}</span>
          </button>
          {activeTag && (
            <button
              type="button"
              className="q-btn q-icon-btn"
              onClick={() => onSelectTag(null)}
              title="Clear active tag filter"
              aria-label="Clear tag filter"
            >
              <X size={13} strokeWidth={1.7} />
            </button>
          )}
        </div>

        <button
          type="button"
          className="q-btn"
          onClick={onOpenZoteroSync}
          disabled={!serverOnline}
          title="Bi-directional sync between Zotero and Quire"
        >
          <ArrowLeftRight size={13} strokeWidth={1.7} />
          Sync with Zotero
        </button>

        <div className="q-status-line">
          <span
            className={`q-status-dot ${
              connectionStatus === "offline"
                ? "is-offline"
                : connectionStatus === "connecting" || connectionStatus === "loading"
                ? "is-loading"
                : ""
            }`}
          />
          <span>
            {connectionStatus === "connecting"
              ? "Connecting to Quire…"
              : connectionStatus === "loading"
              ? "Loading library…"
              : connectionStatus === "online"
              ? `Local :${health?.port ?? 23120} · v${health?.libraryVersion ?? 0}`
              : "Local server offline"}
          </span>
          {connectionStatus === "offline" && (
            <button
              type="button"
              className="q-status-retry"
              onClick={onRetryConnection}
            >
              Retry
            </button>
          )}
        </div>
        <div className="q-mono-sub">Non-destructive · backup before push</div>
      </div>
    </aside>
  );
}
