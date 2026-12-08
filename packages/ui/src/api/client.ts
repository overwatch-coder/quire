import type {
  Annotation,
  BatchMergeSummary,
  Collection,
  DuplicatesCount,
  DuplicatesSummary,
  ExportProfile,
  ExportResult,
  HealthInfo,
  ImportSummary,
  Item,
  ModelInfo,
  NewItemInput,
  Note,
  PolicyScope,
  ProviderConfig,
  ProviderDescriptor,
  ProviderKind,
  SearchHit,
  ServerSettings,
  ZoteroSyncDirection,
  ZoteroSyncStatus,
  ZoteroSyncSummary,
} from "../types";

export class QuireClient {
  constructor(public baseUrl: string = "http://127.0.0.1:23120") {}

  private async request<T>(path: string, init?: RequestInit): Promise<T> {
    const res = await fetch(`${this.baseUrl}${path}`, {
      headers: {
        "Content-Type": "application/json",
        ...(init?.headers ?? {}),
      },
      ...init,
    });
    if (!res.ok) {
      let message = `HTTP ${res.status}`;
      try {
        const err = (await res.json()) as { error?: string };
        if (err?.error) message = err.error;
      } catch {
        // Ignore parse failures on non-JSON error responses
      }
      throw new Error(message);
    }
    if (res.status === 204) {
      return undefined as T;
    }
    return (await res.json()) as T;
  }

  health(): Promise<HealthInfo> {
    return this.request<HealthInfo>("/quire/v1/health");
  }

  async listItems(): Promise<Item[]> {
    const data = await this.request<{ items: Item[] }>("/quire/v1/items");
    return data.items;
  }

  async createItem(input: NewItemInput): Promise<Item> {
    const data = await this.request<{ item: Item }>("/quire/v1/items", {
      method: "POST",
      body: JSON.stringify(input),
    });
    return data.item;
  }

  async updateItem(key: string, input: NewItemInput): Promise<Item> {
    const data = await this.request<{ item: Item }>(`/quire/v1/items/${encodeURIComponent(key)}`, {
      method: "PATCH",
      body: JSON.stringify(input),
    });
    return data.item;
  }

  deleteItem(key: string): Promise<void> {
    return this.request<void>(`/quire/v1/items/${encodeURIComponent(key)}`, {
      method: "DELETE",
    });
  }

  async listCollections(): Promise<Collection[]> {
    const data = await this.request<{ collections: Collection[] }>("/quire/v1/collections");
    return data.collections;
  }

  async upsertCollection(payload: {
    key?: string;
    name: string;
    parentKey?: string | null;
    policySync?: PolicyScope["syncPolicy"];
    policyAi?: PolicyScope["aiPolicy"];
  }): Promise<Collection> {
    const data = await this.request<{ collection: Collection }>("/quire/v1/collections", {
      method: "POST",
      body: JSON.stringify(payload),
    });
    return data.collection;
  }

  async listTags(): Promise<string[]> {
    const data = await this.request<{ tags: string[] }>("/quire/v1/tags");
    return data.tags;
  }

  async search(q: string, collection?: string | null, tag?: string | null): Promise<SearchHit[]> {
    const params = new URLSearchParams();
    if (q) params.set("q", q);
    if (collection && collection !== "all") params.set("collection", collection);
    if (tag) params.set("tag", tag);
    const data = await this.request<{ hits: SearchHit[] }>(`/quire/v1/search?${params.toString()}`);
    return data.hits;
  }

  async addNote(itemKey: string, title: string, content: string): Promise<Note> {
    const data = await this.request<{ note: Note }>(
      `/quire/v1/items/${encodeURIComponent(itemKey)}/notes`,
      {
        method: "POST",
        body: JSON.stringify({ title, content }),
      }
    );
    return data.note;
  }

  async addAnnotation(
    itemKey: string,
    payload: {
      attachmentKey?: string;
      annotationType?: string;
      authorName?: string;
      text: string;
      comment?: string;
      color?: string;
      pageLabel?: string;
      positionJson?: string;
    }
  ): Promise<Annotation> {
    const data = await this.request<{ annotation: Annotation }>(
      `/quire/v1/items/${encodeURIComponent(itemKey)}/annotations`,
      {
        method: "POST",
        body: JSON.stringify(payload),
      }
    );
    return data.annotation;
  }

  deleteAnnotation(annotationKey: string): Promise<{ deleted: boolean; key: string }> {
    return this.request(`/quire/v1/annotations/${encodeURIComponent(annotationKey)}`, {
      method: "DELETE",
    });
  }

  async resolveIdentifier(identifier: string): Promise<NewItemInput> {
    const data = await this.request<{ item: NewItemInput }>("/quire/v1/resolve", {
      method: "POST",
      body: JSON.stringify({ identifier }),
    });
    return data.item;
  }

  getServerSettings(): Promise<ServerSettings> {
    return this.request<ServerSettings>("/quire/v1/settings/server");
  }

  setServerSettings(preferredPort: number): Promise<ServerSettings> {
    return this.request<ServerSettings>("/quire/v1/settings/server", {
      method: "PUT",
      body: JSON.stringify({ preferredPort }),
    });
  }

  getPrivacySettings(): Promise<PolicyScope> {
    return this.request<PolicyScope>("/quire/v1/settings/privacy");
  }

  setPrivacySettings(scope: PolicyScope): Promise<PolicyScope> {
    return this.request<PolicyScope>("/quire/v1/settings/privacy", {
      method: "PUT",
      body: JSON.stringify(scope),
    });
  }

  getSyncSettings(): Promise<{ syncUrl: string }> {
    return this.request<{ syncUrl: string }>("/quire/v1/settings/sync");
  }

  setSyncSettings(syncUrl: string): Promise<{ syncUrl: string }> {
    return this.request<{ syncUrl: string }>("/quire/v1/settings/sync", {
      method: "PUT",
      body: JSON.stringify({ syncUrl }),
    });
  }

  async pingConnector(targetBaseUrl?: string): Promise<string> {
    const base = targetBaseUrl ?? this.baseUrl;
    const res = await fetch(`${base}/connector/ping`);
    const text = await res.text();
    if (!res.ok) {
      throw new Error(text || `HTTP ${res.status}`);
    }
    return text;
  }

  attachmentFileUrl(attachmentKey: string): string {
    return `${this.baseUrl}/quire/v1/attachments/${encodeURIComponent(attachmentKey)}/file`;
  }

  async listExportProfiles(): Promise<ExportProfile[]> {
    const data = await this.request<{ profiles: ExportProfile[] }>("/quire/v1/export-profiles");
    return data.profiles;
  }

  async upsertExportProfile(profile: ExportProfile): Promise<ExportProfile> {
    const data = await this.request<{ profile: ExportProfile }>("/quire/v1/export-profiles", {
      method: "POST",
      body: JSON.stringify(profile),
    });
    return data.profile;
  }

  deleteExportProfile(id: string): Promise<void> {
    return this.request<void>(`/quire/v1/export-profiles/${encodeURIComponent(id)}`, {
      method: "DELETE",
    });
  }

  exportPreview(profile: ExportProfile, itemKeys?: string[]): Promise<ExportResult> {
    return this.request<ExportResult>("/quire/v1/export/preview", {
      method: "POST",
      body: JSON.stringify({ profile, itemKeys: itemKeys ?? null }),
    });
  }

  getItemPolicy(key: string): Promise<PolicyScope> {
    return this.request<PolicyScope>(`/quire/v1/policies/item/${encodeURIComponent(key)}`);
  }

  setItemPolicy(key: string, scope: PolicyScope): Promise<PolicyScope> {
    return this.request<PolicyScope>(`/quire/v1/policies/item/${encodeURIComponent(key)}`, {
      method: "PUT",
      body: JSON.stringify(scope),
    });
  }

  importFromZotero(zoteroDir: string, copyAttachments = true): Promise<ImportSummary> {
    return this.request<ImportSummary>("/quire/v1/import/zotero", {
      method: "POST",
      body: JSON.stringify({ zoteroDir, copyAttachments }),
    });
  }

  listDuplicates(collection?: string | null): Promise<DuplicatesSummary> {
    const qs =
      collection && collection !== "all"
        ? `?collection=${encodeURIComponent(collection)}`
        : "";
    return this.request<DuplicatesSummary>(`/quire/v1/duplicates${qs}`);
  }

  getDuplicatesCount(collection?: string | null): Promise<DuplicatesCount> {
    const qs =
      collection && collection !== "all"
        ? `?collection=${encodeURIComponent(collection)}`
        : "";
    return this.request<DuplicatesCount>(`/quire/v1/duplicates/count${qs}`);
  }

  mergeDuplicateGroup(
    masterKey: string,
    duplicateKeys: string[],
    mergedInput: NewItemInput
  ): Promise<{ item: Item; removedCount: number }> {
    return this.request("/quire/v1/duplicates/merge", {
      method: "POST",
      body: JSON.stringify({ masterKey, duplicateKeys, mergedInput }),
    });
  }

  mergeDuplicatesBatch(
    mode: "all_high" | "all" | "selected",
    groupIds?: string[],
    collectionKey?: string | null
  ): Promise<BatchMergeSummary> {
    return this.request<BatchMergeSummary>("/quire/v1/duplicates/merge-batch", {
      method: "POST",
      body: JSON.stringify({
        mode,
        groupIds: groupIds ?? null,
        collectionKey: collectionKey ?? null,
      }),
    });
  }

  getZoteroSyncStatus(zoteroDir = "~/Zotero"): Promise<ZoteroSyncStatus> {
    return this.request<ZoteroSyncStatus>(
      `/quire/v1/sync/zotero/status?zoteroDir=${encodeURIComponent(zoteroDir)}`
    );
  }

  syncZotero(
    direction: ZoteroSyncDirection,
    zoteroDir = "~/Zotero",
    copyAttachments = true
  ): Promise<ZoteroSyncSummary> {
    return this.request<ZoteroSyncSummary>("/quire/v1/sync/zotero", {
      method: "POST",
      body: JSON.stringify({ direction, zoteroDir, copyAttachments }),
    });
  }

  async listAiProviders(): Promise<ProviderDescriptor[]> {
    const data = await this.request<{ providers: ProviderDescriptor[] }>("/quire/v1/ai/providers");
    return data.providers;
  }

  discoverAiModels(
    cfg: ProviderConfig
  ): Promise<{ models: ModelInfo[]; source: "live" | "fallback"; warning?: string }> {
    return this.request("/quire/v1/ai/models/discover", {
      method: "POST",
      body: JSON.stringify(cfg),
    });
  }

  askAi(
    itemKeys: string[],
    question: string,
    modelId: string,
    provider: ProviderConfig,
    signal?: AbortSignal
  ): Promise<{ answer: string; modelId: string; provider: ProviderKind; citedKeys: string[] }> {
    return this.request("/quire/v1/ai/ask", {
      method: "POST",
      signal,
      body: JSON.stringify({
        itemKeys,
        ask: { question, modelId, provider },
      }),
    });
  }
}
