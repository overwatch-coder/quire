import type { Collection, Item } from "../types";

export interface CollectionNode {
  collection: Collection;
  depth: number;
  children: CollectionNode[];
}

/**
 * Builds a deterministic parent-child forest from flat collections.
 * Orphaned parentKeys safely promote to root so no collection ever disappears.
 */
export function buildCollectionTree(collections: Collection[]): CollectionNode[] {
  const byKey = new Map<string, CollectionNode>();
  for (const col of collections) {
    byKey.set(col.key, { collection: col, depth: 0, children: [] });
  }

  const roots: CollectionNode[] = [];
  for (const col of collections) {
    const node = byKey.get(col.key)!;
    const parent = col.parentKey ? byKey.get(col.parentKey) : undefined;
    if (parent && parent.collection.key !== col.key) {
      parent.children.push(node);
    } else {
      roots.push(node);
    }
  }

  const sortRec = (list: CollectionNode[], depth: number) => {
    list.sort((a, b) => a.collection.name.localeCompare(b.collection.name));
    for (const node of list) {
      node.depth = depth;
      sortRec(node.children, depth + 1);
    }
  };
  sortRec(roots, 0);
  return roots;
}

export function flattenCollectionTree(nodes: CollectionNode[]): CollectionNode[] {
  const out: CollectionNode[] = [];
  const walk = (list: CollectionNode[]) => {
    for (const n of list) {
      out.push(n);
      walk(n.children);
    }
  };
  walk(nodes);
  return out;
}

/**
 * Returns `rootKey` together with every recursive descendant collection key.
 */
export function getDescendantCollectionKeys(
  collections: Collection[],
  rootKey: string
): Set<string> {
  const childrenMap = new Map<string, string[]>();
  for (const col of collections) {
    if (col.parentKey) {
      const list = childrenMap.get(col.parentKey) ?? [];
      list.push(col.key);
      childrenMap.set(col.parentKey, list);
    }
  }
  const result = new Set<string>([rootKey]);
  const queue = [rootKey];
  while (queue.length > 0) {
    const cur = queue.shift()!;
    const kids = childrenMap.get(cur);
    if (!kids) continue;
    for (const kid of kids) {
      if (!result.has(kid)) {
        result.add(kid);
        queue.push(kid);
      }
    }
  }
  return result;
}

/**
 * Computes deduplicated item count in a collection, optionally including subcollections.
 */
export function countItemsInCollection(
  items: Item[],
  collections: Collection[],
  rootKey: string,
  includeDescendants = true
): number {
  const targetKeys = includeDescendants
    ? getDescendantCollectionKeys(collections, rootKey)
    : new Set([rootKey]);
  let count = 0;
  for (const item of items) {
    if (item.collections.some((k) => targetKeys.has(k))) {
      count += 1;
    }
  }
  return count;
}
