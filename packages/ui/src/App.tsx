import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Toaster, toast } from "sonner";
import type { ImperativePanelHandle } from "react-resizable-panels";
import { QuireClient } from "./api/client";
import { AddPaperModal } from "./components/AddPaperModal";
import { AiDrawer } from "./components/AiDrawer";
import { CommandPalette } from "./components/CommandPalette";
import { DuplicatesView } from "./components/DuplicatesView";
import { ExportStudioView, type ExportScopeMode } from "./components/ExportStudioView";
import { ItemInspector } from "./components/ItemInspector";
import { LibraryTable } from "./components/LibraryTable";
import { NewCollectionModal } from "./components/NewCollectionModal";
import { ReaderView } from "./components/ReaderView";
import { SettingsView, type AiSettingsState } from "./components/SettingsView";
import { SidebarRail } from "./components/SidebarRail";
import { TagsSheet } from "./components/TagsSheet";
import { TopBar } from "./components/TopBar";
import { ZoteroSyncModal } from "./components/ZoteroSyncModal";
import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from "./components/ui/Resizable";
import type {
  Collection,
  ConnectionStatus,
  DuplicatesSummary,
  ExportProfile,
  HealthInfo,
  Item,
  ModelInfo,
  NewItemInput,
  PolicyScope,
  ProviderConfig,
  ProviderDescriptor,
  ProviderKind,
  WorkspaceTab,
} from "./types";
import type { QuireUIMessage } from "./api/chatTransport";
import { getDescendantCollectionKeys } from "./utils/collections";

import "./styles/theme.css";
import "./styles/workspace.css";

interface QuireAppProps {
  serverUrl?: string;
}

const DEFAULT_POLICY: PolicyScope = { syncPolicy: "cloud", aiPolicy: "cloud" };
const DEFAULT_SYNC_URL = "https://quire-sync-server.overwatchinc.workers.dev";
const AI_PREFS_STORAGE_KEY = "quire.ai.prefs.v1";
const AI_KEYS_SESSION_KEY = "quire.ai.keys.v1";
const AI_CHATS_STORAGE_KEY = "quire.ai.chats.v1";
const AI_UI_MESSAGES_STORAGE_KEY = "quire.ai.ui-messages.v2";
const AI_MODELS_STORAGE_KEY = "quire.ai.models.v1";

function loadStoredJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function loadInitialUiMessages(): Record<string, QuireUIMessage[]> {
  const existing = loadStoredJson<Record<string, QuireUIMessage[]>>(
    AI_UI_MESSAGES_STORAGE_KEY,
    {}
  );
  if (Object.keys(existing).length > 0) return existing;

  // Migrate any legacy v1 chats smoothly into AI SDK UIMessage[] shape
  const legacy = loadStoredJson<
    Record<string, Array<{ sender: string; modelId?: string; text: string }>>
  >(AI_CHATS_STORAGE_KEY, {});
  const migrated: Record<string, QuireUIMessage[]> = {};
  for (const [itemKey, list] of Object.entries(legacy)) {
    migrated[itemKey] = list
      .filter((m) => m.sender === "user" || m.sender === "assistant")
      .map((m, idx) => ({
        id: `migrated-${itemKey}-${idx}`,
        role: m.sender === "user" ? "user" : "assistant",
        parts: [{ type: "text", text: m.text }],
        metadata: m.modelId ? { modelId: m.modelId } : undefined,
      }));
  }
  return migrated;
}

function loadInitialAiSettings(): AiSettingsState {
  const base: AiSettingsState = {
    activeProvider: "gemini",
    activeModelId: "gemini-3.8-flash",
    configs: {
      gemini: { kind: "gemini", apiKey: "", baseUrl: null, treatAsLocal: false },
      openai: { kind: "openai", apiKey: "", baseUrl: null, treatAsLocal: false },
      groq: { kind: "groq", apiKey: "", baseUrl: null, treatAsLocal: false },
      ollama: { kind: "ollama", apiKey: null, baseUrl: "http://localhost:11434", treatAsLocal: true },
      openai_compatible: {
        kind: "openai_compatible",
        apiKey: "",
        baseUrl: "http://127.0.0.1:8080/v1",
        treatAsLocal: true,
      },
    },
  };
  try {
    const rawPrefs = localStorage.getItem(AI_PREFS_STORAGE_KEY);
    if (rawPrefs) {
      const parsed = JSON.parse(rawPrefs) as Partial<AiSettingsState>;
      if (parsed.activeProvider && base.configs[parsed.activeProvider]) {
        base.activeProvider = parsed.activeProvider;
      }
      if (typeof parsed.activeModelId === "string" && parsed.activeModelId) {
        base.activeModelId = parsed.activeModelId;
      }
      if (parsed.configs) {
        for (const kind of Object.keys(base.configs) as ProviderKind[]) {
          const saved = parsed.configs[kind];
          if (saved) {
            base.configs[kind] = {
              ...base.configs[kind],
              baseUrl: saved.baseUrl ?? base.configs[kind].baseUrl,
              treatAsLocal: saved.treatAsLocal ?? base.configs[kind].treatAsLocal,
            };
          }
        }
      }
    }
    const rawKeys = sessionStorage.getItem(AI_KEYS_SESSION_KEY);
    if (rawKeys) {
      const keys = JSON.parse(rawKeys) as Partial<Record<ProviderKind, string>>;
      for (const kind of Object.keys(base.configs) as ProviderKind[]) {
        if (typeof keys[kind] === "string") {
          base.configs[kind].apiKey = keys[kind];
        }
      }
    }
  } catch {
    // Ignore storage access failures in sandboxed webviews
  }
  return base;
}

export function QuireApp({ serverUrl = "http://127.0.0.1:23120" }: QuireAppProps) {
  const client = useMemo(() => new QuireClient(serverUrl), [serverUrl]);

  const leftPanelRef = useRef<ImperativePanelHandle | null>(null);
  const rightPanelRef = useRef<ImperativePanelHandle | null>(null);

  const [theme, setTheme] = useState<"light" | "dark">("light");
  const [activeTab, setActiveTab] = useState<WorkspaceTab>("library");
  const [leftCollapsed, setLeftCollapsed] = useState(false);
  const [rightCollapsed, setRightCollapsed] = useState(false);
  const [aiOpen, setAiOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);

  const [newColModalOpen, setNewColModalOpen] = useState(false);
  const [newColParentKey, setNewColParentKey] = useState<string | null>(null);
  const [addPaperModalOpen, setAddPaperModalOpen] = useState(false);
  const [zoteroSyncModalOpen, setZoteroSyncModalOpen] = useState(false);
  const [tagsSheetOpen, setTagsSheetOpen] = useState(false);

  const [duplicatesSummary, setDuplicatesSummary] = useState<DuplicatesSummary | null>(null);
  const [duplicateScope, setDuplicateScope] = useState<string>("all");
  const [duplicateCountHint, setDuplicateCountHint] = useState<number>(0);
  const [duplicateCountsByCollection, setDuplicateCountsByCollection] = useState<
    Record<string, number>
  >({});
  const [loadingDuplicates, setLoadingDuplicates] = useState(false);

  const [health, setHealth] = useState<HealthInfo | null>(null);
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>("connecting");
  const [loadingStage, setLoadingStage] = useState<string>("Connecting to local Quire server…");
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [connectionError, setConnectionError] = useState<string | null>(null);
  const hasLoadedOnceRef = useRef(false);

  const [items, setItems] = useState<Item[]>([]);
  const serverOnline = connectionStatus === "online" || connectionStatus === "loading";
  const initialLoading =
    (connectionStatus === "connecting" || connectionStatus === "loading") && items.length === 0;
  const [collections, setCollections] = useState<Collection[]>([]);
  const [tags, setTags] = useState<string[]>([]);
  const [exportProfiles, setExportProfiles] = useState<ExportProfile[]>([]);
  const [policiesByKey, setPoliciesByKey] = useState<Record<string, PolicyScope>>({});
  const [globalPolicy, setGlobalPolicy] = useState<PolicyScope>(DEFAULT_POLICY);
  const [syncUrl, setSyncUrl] = useState<string>(DEFAULT_SYNC_URL);
  const [providers, setProviders] = useState<ProviderDescriptor[]>([]);
  const [discoveredModelsByProvider, setDiscoveredModelsByProvider] = useState<
    Partial<Record<ProviderKind, ModelInfo[]>>
  >(() => loadStoredJson<Partial<Record<ProviderKind, ModelInfo[]>>>(AI_MODELS_STORAGE_KEY, {}));
  const [uiMessagesByItemKey, setUiMessagesByItemKey] = useState<
    Record<string, QuireUIMessage[]>
  >(() => loadInitialUiMessages());
  const [discoveringModels, setDiscoveringModels] = useState(false);
  const [discoveryNote, setDiscoveryNote] = useState<string>("");

  const [activeCollection, setActiveCollection] = useState<string>("all");
  const [activeTag, setActiveTag] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [searchResults, setSearchResults] = useState<Item[] | null>(null);
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [checkedKeys, setCheckedKeys] = useState<Set<string>>(() => new Set());
  const [exportInitialScope, setExportInitialScope] = useState<ExportScopeMode | undefined>(undefined);
  const [importing, setImporting] = useState(false);

  const [aiSettings, setAiSettingsState] = useState<AiSettingsState>(() =>
    loadInitialAiSettings()
  );

  const setAiSettings = useCallback((next: AiSettingsState) => {
    setAiSettingsState(next);
    try {
      const strippedConfigs = Object.fromEntries(
        (Object.keys(next.configs) as ProviderKind[]).map((kind) => [
          kind,
          {
            kind,
            baseUrl: next.configs[kind].baseUrl ?? null,
            treatAsLocal: next.configs[kind].treatAsLocal,
          },
        ])
      );
      localStorage.setItem(
        AI_PREFS_STORAGE_KEY,
        JSON.stringify({
          activeProvider: next.activeProvider,
          activeModelId: next.activeModelId,
          configs: strippedConfigs,
        })
      );
      const keysOnly = Object.fromEntries(
        (Object.keys(next.configs) as ProviderKind[]).map((kind) => [
          kind,
          next.configs[kind].apiKey ?? "",
        ])
      );
      sessionStorage.setItem(AI_KEYS_SESSION_KEY, JSON.stringify(keysOnly));
    } catch {
      // Ignore storage persistence errors
    }
  }, []);

  useEffect(() => {
    if (theme === "dark") {
      document.documentElement.setAttribute("data-theme", "dark");
    } else {
      document.documentElement.removeAttribute("data-theme");
    }
  }, [theme]);

  const refreshDuplicatesCount = useCallback(async () => {
    try {
      const counts = await client.getDuplicatesCount();
      setDuplicateCountHint(counts.totalGroups);
      setDuplicateCountsByCollection(counts.byCollection ?? {});
    } catch {
      // Ignore background duplicate count failures
    }
  }, [client]);

  const refreshDuplicates = useCallback(
    async (scopeOverride?: string) => {
      const targetScope = scopeOverride ?? duplicateScope;
      setLoadingDuplicates(true);
      try {
        const dup = await client.listDuplicates(targetScope === "all" ? null : targetScope);
        setDuplicatesSummary(dup);
        if (targetScope === "all") {
          setDuplicateCountHint(dup.totalGroups);
        }
      } catch {
        // Ignore transient duplicate scan failures
      } finally {
        setLoadingDuplicates(false);
      }
    },
    [client, duplicateScope]
  );

  const openDuplicatesForScope = useCallback(
    (scope = "all") => {
      setDuplicateScope(scope);
      setDuplicatesSummary(null);
      setActiveTab("duplicates");
      void refreshDuplicates(scope);
    },
    [refreshDuplicates]
  );

  const refreshLibrary = useCallback(
    async (opts?: { silent?: boolean }) => {
      const firstBoot = !hasLoadedOnceRef.current;
      if (firstBoot) {
        setConnectionStatus((prev) => (prev === "offline" ? "connecting" : prev));
        setLoadingStage("Connecting to local Quire server…");
        setConnectionError(null);
      } else if (!opts?.silent) {
        setIsRefreshing(true);
      }

      try {
        const healthPromise = client.health().then((h) => {
          setHealth(h);
          if (firstBoot) {
            setConnectionStatus("loading");
            setLoadingStage(
              h.itemsCount > 0
                ? `Loading ${h.itemsCount.toLocaleString()} papers & collections…`
                : "Opening your Quire library…"
            );
          }
          return h;
        });

        const metaPromise = Promise.all([
          client.listCollections(),
          client.listTags(),
          client.listExportProfiles(),
          client.listAiProviders(),
          client.getPrivacySettings().catch(() => DEFAULT_POLICY),
          client.getSyncSettings().catch(() => ({ syncUrl: DEFAULT_SYNC_URL })),
        ]).then(([cols, tgs, profs, provs, priv, syncCfg]) => {
          setCollections(cols);
          setTags(tgs);
          setExportProfiles(profs);
          setProviders(provs);
          setGlobalPolicy(priv);
          setSyncUrl(syncCfg.syncUrl || DEFAULT_SYNC_URL);
          return { cols, tgs, profs, provs, priv, syncCfg };
        });

        const itemsPromise = client.listItems();

        const [, , its] = await Promise.all([healthPromise, metaPromise, itemsPromise]);
        setItems(its);
        setSelectedKey((prev) => {
          if (prev && its.some((i) => i.key === prev)) return prev;
          const newest = [...its].sort((a, b) => (b.year ?? 0) - (a.year ?? 0))[0];
          return newest?.key ?? null;
        });
        setConnectionStatus("online");
        setLoadingStage("");
        setConnectionError(null);
        hasLoadedOnceRef.current = true;
        if (!firstBoot) {
          setDuplicatesSummary(null);
        }
        void refreshDuplicatesCount();
      } catch (err) {
        setConnectionStatus("offline");
        setLoadingStage("");
        setConnectionError(
          err instanceof Error ? err.message : "Could not reach local Quire server"
        );
      } finally {
        setIsRefreshing(false);
      }
    },
    [client, refreshDuplicatesCount]
  );

  useEffect(() => {
    void refreshLibrary();
  }, [refreshLibrary]);

  useEffect(() => {
    if (connectionStatus !== "offline") return;
    const id = window.setInterval(() => {
      void refreshLibrary({ silent: true });
    }, 5000);
    return () => window.clearInterval(id);
  }, [connectionStatus, refreshLibrary]);

  useEffect(() => {
    if (
      activeTab === "duplicates" &&
      connectionStatus === "online" &&
      !duplicatesSummary &&
      !loadingDuplicates
    ) {
      void refreshDuplicates();
    }
  }, [activeTab, connectionStatus, duplicatesSummary, loadingDuplicates, refreshDuplicates]);

  useEffect(() => {
    const q = search.trim();
    if (!q || !serverOnline) {
      setSearchResults(null);
      return;
    }
    let cancelled = false;
    client
      .search(q, activeCollection, activeTag)
      .then((hits) => {
        if (!cancelled) setSearchResults(hits.map((h) => h.item));
      })
      .catch(() => {
        if (!cancelled) setSearchResults(null);
      });
    return () => {
      cancelled = true;
    };
  }, [client, search, activeCollection, activeTag, serverOnline]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      } else if (e.key === "Escape" && paletteOpen) {
        setPaletteOpen(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [paletteOpen]);

  const activeCollectionKeys = useMemo(() => {
    if (activeCollection === "all") return null;
    return getDescendantCollectionKeys(collections, activeCollection);
  }, [collections, activeCollection]);

  const visibleItems = useMemo(() => {
    if (searchResults !== null) return searchResults;
    return items.filter((item) => {
      if (
        activeCollectionKeys &&
        !item.collections.some((c) => activeCollectionKeys.has(c))
      ) {
        return false;
      }
      if (activeTag && !item.tags.includes(activeTag)) return false;
      return true;
    });
  }, [items, searchResults, activeCollectionKeys, activeTag]);

  const selectedItem = useMemo(
    () => items.find((i) => i.key === selectedKey) ?? visibleItems[0] ?? null,
    [items, visibleItems, selectedKey]
  );

  function toggleLeftSidebar() {
    const panel = leftPanelRef.current;
    if (!panel) return;
    if (leftCollapsed) panel.expand();
    else panel.collapse();
  }

  function toggleRightSidebar() {
    const panel = rightPanelRef.current;
    if (!panel) return;
    if (rightCollapsed) panel.expand();
    else panel.collapse();
  }

  async function handleCreateItem(input: NewItemInput) {
    try {
      const created = await client.createItem(input);
      await refreshLibrary();
      setSelectedKey(created.key);
      toast.success(`Added "${created.title}" (${created.citekey})`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to create item");
    }
  }

  async function handleDeleteItem(key: string) {
    try {
      await client.deleteItem(key);
      await refreshLibrary();
      toast.success("Item moved to deleted log");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to delete item");
    }
  }

  async function handleCreateCollection(name: string, parentKey: string | null) {
    try {
      const col = await client.upsertCollection({
        name,
        parentKey,
        policySync: globalPolicy.syncPolicy,
        policyAi: globalPolicy.aiPolicy,
      });
      await refreshLibrary();
      setActiveCollection(col.key);
      setActiveTag(null);
      toast.success(`Created collection "${col.name}"`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to create collection");
    }
  }

  async function handleGlobalPolicyChange(next: PolicyScope) {
    try {
      const saved = await client.setPrivacySettings(next);
      setGlobalPolicy(saved);
      await refreshLibrary();
      toast.success("Updated global Privacy & AI Access setting");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to update privacy setting");
    }
  }

  async function handleSaveSyncUrl(nextUrl: string) {
    try {
      const saved = await client.setSyncSettings(nextUrl);
      setSyncUrl(saved.syncUrl);
      toast.success("Saved Cloudflare Sync URL");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to save sync URL");
    }
  }

  async function handleDiscoverModels(cfg: ProviderConfig) {
    setDiscoveringModels(true);
    setDiscoveryNote("");
    try {
      const res = await client.discoverAiModels(cfg);
      setDiscoveredModelsByProvider((prev) => {
        const next = { ...prev, [cfg.kind]: res.models };
        try {
          localStorage.setItem(AI_MODELS_STORAGE_KEY, JSON.stringify(next));
        } catch {
          // Ignore storage quota errors
        }
        return next;
      });
      if (res.models.length > 0) {
        const preferred = res.models.find((m) => m.isDefault) ?? res.models[0];
        setAiSettings({
          ...aiSettings,
          activeProvider: cfg.kind,
          activeModelId: preferred.id,
        });
      }
      setDiscoveryNote(
        res.source === "live"
          ? `Discovered ${res.models.length} live non-legacy models.`
          : `Using curated non-legacy defaults (${res.warning ?? "offline"}).`
      );
    } catch (err) {
      setDiscoveryNote(err instanceof Error ? err.message : "Model discovery failed");
    } finally {
      setDiscoveringModels(false);
    }
  }

  const handleMessagesChange = useCallback(
    (itemKey: string, messages: QuireUIMessage[]) => {
      setUiMessagesByItemKey((prev) => {
        const capped = messages.slice(-60);
        const existing = prev[itemKey];
        if (
          existing &&
          existing.length === capped.length &&
          existing[existing.length - 1]?.id === capped[capped.length - 1]?.id &&
          JSON.stringify(existing[existing.length - 1]?.parts) ===
            JSON.stringify(capped[capped.length - 1]?.parts)
        ) {
          return prev;
        }
        const next = { ...prev };
        if (capped.length === 0) {
          delete next[itemKey];
        } else {
          next[itemKey] = capped;
        }
        try {
          localStorage.setItem(AI_UI_MESSAGES_STORAGE_KEY, JSON.stringify(next));
        } catch {
          // Ignore storage quota errors
        }
        return next;
      });
    },
    []
  );

  async function handleAddAnnotation(
    itemKey: string,
    payload: {
      attachmentKey?: string;
      text: string;
      comment?: string;
      color?: string;
      pageLabel?: string;
      positionJson?: string;
    }
  ) {
    try {
      await client.addAnnotation(itemKey, payload);
      await refreshLibrary();
      toast.success("Highlight saved");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to save highlight");
    }
  }

  async function handleDeleteAnnotation(annotationKey: string) {
    try {
      await client.deleteAnnotation(annotationKey);
      await refreshLibrary();
      toast.success("Highlight removed");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to delete highlight");
    }
  }

  async function handleAddNote(itemKey: string, title: string, content: string) {
    try {
      await client.addNote(itemKey, title, content);
      await refreshLibrary();
      toast.success("Note saved & indexed");
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to save note");
    }
  }

  async function handleImportZotero(zoteroDir = "~/Zotero") {
    setImporting(true);
    const toastId = toast.loading("Importing read-only snapshot from Zotero…");
    try {
      const summary = await client.importFromZotero(zoteroDir, true);
      await refreshLibrary();
      toast.success(
        `Imported ${summary.itemsImported} items, ${summary.collectionsImported} collections, ${summary.filesCopied} PDFs (Zotero untouched)`,
        { id: toastId }
      );
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Zotero import failed", { id: toastId });
    }
  }

  async function handleMergeDuplicateGroup(
    masterKey: string,
    duplicateKeys: string[],
    mergedInput: NewItemInput
  ) {
    try {
      const res = await client.mergeDuplicateGroup(masterKey, duplicateKeys, mergedInput);
      await Promise.all([
        refreshLibrary(),
        refreshDuplicates(duplicateScope),
        refreshDuplicatesCount(),
      ]);
      setSelectedKey(res.item.key);
      toast.success(`Merged ${res.removedCount + 1} copies into "${res.item.title}"`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Merge failed");
    }
  }

  async function handleBatchMergeDuplicates(
    mode: "all_high" | "all" | "selected",
    groupIds?: string[]
  ) {
    const toastId = toast.loading("Smart merging duplicate groups…");
    try {
      const scopeCol = duplicateScope === "all" ? null : duplicateScope;
      const res = await client.mergeDuplicatesBatch(mode, groupIds, scopeCol);
      await Promise.all([
        refreshLibrary(),
        refreshDuplicates(duplicateScope),
        refreshDuplicatesCount(),
      ]);
      toast.success(
        `Smart merged ${res.groupsMerged} groups (${res.itemsRemoved} redundant copies removed)`,
        { id: toastId }
      );
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Batch merge failed", { id: toastId });
    }
  }

  const isFullCenter =
    activeTab === "duplicates" || activeTab === "export" || activeTab === "settings";

  return (
    <div className="q-shell">
      {(initialLoading || isRefreshing) && (
        <div
          className="q-top-progress"
          role="progressbar"
          aria-label={loadingStage || "Loading Quire library"}
        />
      )}
      <TopBar
        search={search}
        onSearchChange={setSearch}
        activeTab={activeTab}
        onTabChange={(tab) => {
          setActiveTab(tab);
          if (tab !== "export") setExportInitialScope(undefined);
        }}
        leftCollapsed={leftCollapsed}
        onToggleLeft={toggleLeftSidebar}
        rightCollapsed={rightCollapsed}
        onToggleRight={toggleRightSidebar}
        showRightToggle={!isFullCenter}
        aiOpen={aiOpen}
        onToggleAi={() => setAiOpen((v) => !v)}
        theme={theme}
        onToggleTheme={() => setTheme((t) => (t === "light" ? "dark" : "light"))}
        onOpenPalette={() => setPaletteOpen(true)}
      />

      <main className="q-workspace-shell">
        <ResizablePanelGroup
          direction="horizontal"
          autoSaveId="quire-workspace-panels"
        >
          <ResizablePanel
            ref={leftPanelRef}
            id="quire-left-rail"
            order={1}
            defaultSize={17}
            minSize={12}
            maxSize={28}
            collapsible
            collapsedSize={0}
            onCollapse={() => setLeftCollapsed(true)}
            onExpand={() => setLeftCollapsed(false)}
          >
            <SidebarRail
              items={items}
              collections={collections}
              tags={tags}
              activeTab={activeTab}
              activeCollection={activeCollection}
              activeTag={activeTag}
              duplicateCount={duplicateCountHint}
              duplicateScope={duplicateScope}
              duplicateCountsByCollection={duplicateCountsByCollection}
              onSelectCollection={(k) => {
                setActiveCollection(k);
                if (activeTab !== "library") setActiveTab("library");
              }}
              onSelectTag={(t) => {
                setActiveTag(t);
                if (activeTab !== "library") setActiveTab("library");
              }}
              onOpenTags={() => setTagsSheetOpen(true)}
              onOpenDuplicates={(scope = "all") => openDuplicatesForScope(scope)}
              onOpenNewCollection={(parentKey) => {
                setNewColParentKey(parentKey);
                setNewColModalOpen(true);
              }}
              onOpenZoteroSync={() => setZoteroSyncModalOpen(true)}
              health={health}
              serverOnline={serverOnline}
              connectionStatus={connectionStatus}
              initialLoading={initialLoading}
              onRetryConnection={() => void refreshLibrary()}
            />
          </ResizablePanel>

          <ResizableHandle withHandle />

          <ResizablePanel id="quire-center-pane" order={2} minSize={30}>
            {activeTab === "library" && (
              <LibraryTable
                items={visibleItems}
                allItemsCount={items.length}
                collections={collections}
                activeCollection={activeCollection}
                activeTag={activeTag}
                selectedKey={selectedItem?.key ?? null}
                checkedKeys={checkedKeys}
                policiesByKey={policiesByKey}
                globalPolicy={globalPolicy}
                onSelectItem={setSelectedKey}
                onToggleChecked={(key) => {
                  setCheckedKeys((prev) => {
                    const next = new Set(prev);
                    if (next.has(key)) next.delete(key);
                    else next.add(key);
                    return next;
                  });
                }}
                onSetCheckedKeys={setCheckedKeys}
                onExportChecked={() => {
                  setExportInitialScope("selected");
                  setActiveTab("export");
                }}
                onOpenAddPaper={() => setAddPaperModalOpen(true)}
                onImportZotero={() => handleImportZotero("~/Zotero")}
                serverOnline={serverOnline}
                connectionStatus={connectionStatus}
                loadingStage={loadingStage}
                initialLoading={initialLoading}
                connectionError={connectionError}
                onRetryConnection={() => void refreshLibrary()}
                activeCollectionDuplicateCount={
                  activeCollection !== "all"
                    ? duplicateCountsByCollection[activeCollection] ?? 0
                    : 0
                }
                onOpenCollectionDuplicates={() => openDuplicatesForScope(activeCollection)}
              />
            )}

            {activeTab === "duplicates" && (
              <DuplicatesView
                summary={duplicatesSummary}
                collections={collections}
                loading={loadingDuplicates}
                scope={duplicateScope}
                globalDuplicateCount={duplicateCountHint}
                duplicateCountsByCollection={duplicateCountsByCollection}
                onChangeScope={(nextScope) => openDuplicatesForScope(nextScope)}
                onMergeGroup={handleMergeDuplicateGroup}
                onBatchMerge={handleBatchMergeDuplicates}
                onOpenLibrary={() => {
                  if (duplicateScope !== "all") {
                    setActiveCollection(duplicateScope);
                  }
                  setActiveTab("library");
                }}
              />
            )}

            {activeTab === "reader" && (
              <ReaderView
                client={client}
                item={selectedItem}
                onAddAnnotation={handleAddAnnotation}
                onDeleteAnnotation={handleDeleteAnnotation}
                onAddNote={handleAddNote}
              />
            )}

            {activeTab === "export" && (
              <ExportStudioView
                client={client}
                profiles={exportProfiles}
                items={items}
                collections={collections}
                initialScopeMode={exportInitialScope}
                checkedKeys={checkedKeys}
                onChangeCheckedKeys={setCheckedKeys}
                onRefreshProfiles={refreshLibrary}
                onNotify={(msg) => toast.success(msg)}
              />
            )}

            {activeTab === "settings" && (
              <SettingsView
                client={client}
                health={health}
                providers={providers}
                aiSettings={aiSettings}
                discoveredModelsByProvider={discoveredModelsByProvider}
                discoveringModels={discoveringModels}
                discoveryNote={discoveryNote}
                onUpdateAiSettings={setAiSettings}
                onDiscoverModels={handleDiscoverModels}
                globalPolicy={globalPolicy}
                onGlobalPolicyChange={handleGlobalPolicyChange}
                syncUrl={syncUrl}
                onSyncUrlChange={setSyncUrl}
                onSaveSyncUrl={handleSaveSyncUrl}
                onImportPath={handleImportZotero}
                onOpenZoteroSync={() => setZoteroSyncModalOpen(true)}
                onNotify={(msg) => toast.success(msg)}
              />
            )}
          </ResizablePanel>

          {!isFullCenter && (
            <>
              <ResizableHandle withHandle />
              <ResizablePanel
                ref={rightPanelRef}
                id="quire-right-inspector"
                order={3}
                defaultSize={24}
                minSize={17}
                maxSize={38}
                collapsible
                collapsedSize={0}
                onCollapse={() => setRightCollapsed(true)}
                onExpand={() => setRightCollapsed(false)}
              >
                <ItemInspector
                  item={selectedItem}
                  collections={collections}
                  policy={globalPolicy}
                  loading={initialLoading}
                  onAddNote={handleAddNote}
                  onDeleteItem={handleDeleteItem}
                  onOpenReader={() => setActiveTab("reader")}
                  onOpenSettings={() => setActiveTab("settings")}
                  onNotify={(msg) => toast.success(msg)}
                />
              </ResizablePanel>
            </>
          )}

          {aiOpen && (
            <>
              <ResizableHandle withHandle />
              <ResizablePanel
                id="quire-ai-drawer"
                order={4}
                defaultSize={22}
                minSize={16}
                maxSize={36}
              >
                <AiDrawer
                  client={client}
                  item={selectedItem}
                  policy={globalPolicy}
                  providers={providers}
                  discoveredModelsByProvider={discoveredModelsByProvider}
                  discoveringModels={discoveringModels}
                  aiSettings={aiSettings}
                  initialMessages={
                    selectedItem ? uiMessagesByItemKey[selectedItem.key] ?? [] : []
                  }
                  onMessagesChange={handleMessagesChange}
                  onUpdateAiSettings={setAiSettings}
                  onDiscoverModels={handleDiscoverModels}
                  onOpenSettings={() => setActiveTab("settings")}
                />
              </ResizablePanel>
            </>
          )}
        </ResizablePanelGroup>
      </main>

      <NewCollectionModal
        open={newColModalOpen}
        collections={collections}
        defaultParentKey={newColParentKey}
        onOpenChange={setNewColModalOpen}
        onCreateCollection={handleCreateCollection}
      />

      <AddPaperModal
        open={addPaperModalOpen}
        client={client}
        collections={collections}
        activeCollection={activeCollection}
        onOpenChange={setAddPaperModalOpen}
        onCreateItem={handleCreateItem}
      />

      <ZoteroSyncModal
        open={zoteroSyncModalOpen}
        client={client}
        onOpenChange={setZoteroSyncModalOpen}
        onSyncComplete={async (summary) => {
          await Promise.all([
            refreshLibrary(),
            refreshDuplicates(duplicateScope),
            refreshDuplicatesCount(),
          ]);
          toast.success(
            `Sync done: pulled ${summary.pulledNew} new / ${summary.pulledUpdated} enriched; pushed ${summary.pushedNew} new / ${summary.pushedUpdated} updated / ${summary.pushedTrashed} trashed`
          );
        }}
      />

      <TagsSheet
        open={tagsSheetOpen}
        items={items}
        tags={tags}
        activeTag={activeTag}
        onOpenChange={setTagsSheetOpen}
        onSelectTag={(tag) => {
          setActiveTag(tag);
          setActiveCollection("all");
          if (activeTab !== "library") setActiveTab("library");
        }}
      />

      <CommandPalette
        open={paletteOpen}
        items={items}
        selectedItem={selectedItem}
        theme={theme}
        onClose={() => setPaletteOpen(false)}
        onSelectItem={setSelectedKey}
        onTabChange={setActiveTab}
        onToggleAi={() => setAiOpen((v) => !v)}
        onToggleTheme={() => setTheme((t) => (t === "light" ? "dark" : "light"))}
        onImportZotero={() => void handleImportZotero("~/Zotero")}
      />

      <Toaster position="bottom-right" theme={theme} />
    </div>
  );
}
