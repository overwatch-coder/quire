export type SyncPolicy = "cloud" | "local_only";
export type AiPolicy = "cloud" | "local_ollama" | "disabled";
export type ExportFormat = "bibtex" | "biblatex" | "ris" | "csl_json" | "obsidian_markdown";
export type FieldFilterMode = "exclude_listed" | "include_only_listed";
export type ProviderKind = "gemini" | "openai" | "groq" | "ollama" | "openai_compatible";
export type WorkspaceTab = "library" | "duplicates" | "reader" | "export" | "settings";
export type ConnectionStatus = "connecting" | "loading" | "online" | "offline";

export interface Creator {
  firstName: string;
  lastName: string;
  creatorType: string;
  orderIndex?: number;
}

export interface Note {
  key: string;
  itemKey: string | null;
  title: string;
  content: string;
  dateModified: string;
}

export interface Attachment {
  key: string;
  itemKey: string;
  title: string;
  path: string;
  contentType: string;
  sha256: string | null;
  md5: string | null;
  fileSize: number;
  mtime: number;
  syncState: string;
  storageMode: string;
}

export interface Annotation {
  key: string;
  attachmentKey: string;
  annotationType: string;
  authorName: string;
  text: string;
  comment: string;
  color: string;
  pageLabel: string;
  sortIndex: string;
  positionJson: string;
}

export interface Item {
  key: string;
  libraryId: number;
  itemType: string;
  title: string;
  abstractNote: string;
  publicationTitle: string;
  date: string;
  year: number | null;
  doi: string;
  isbn: string;
  url: string;
  citekey: string;
  citekeyPinned: boolean;
  creators: Creator[];
  tags: string[];
  collections: string[];
  notes: Note[];
  attachments: Attachment[];
  annotations: Annotation[];
  fields: Record<string, string>;
  version: number;
  synced: boolean;
  deleted: boolean;
  dateAdded: string;
  dateModified: string;
}

export interface NewItemInput {
  key?: string | null;
  itemType: string;
  title: string;
  abstractNote?: string;
  publicationTitle?: string;
  date?: string;
  year?: number | null;
  doi?: string;
  isbn?: string;
  url?: string;
  citekey?: string | null;
  citekeyPinned?: boolean;
  creators?: Creator[];
  tags?: string[];
  collections?: string[];
  fields?: Record<string, string>;
}

export interface Collection {
  key: string;
  libraryId: number;
  name: string;
  parentKey: string | null;
  policySync: SyncPolicy;
  policyAi: AiPolicy;
  version: number;
}

export interface PolicyScope {
  syncPolicy: SyncPolicy;
  aiPolicy: AiPolicy;
}

export interface ExportProfile {
  id: string;
  name: string;
  format: ExportFormat;
  fieldFilterMode: FieldFilterMode;
  fieldList: string[];
  excludedTags: string[];
  skipItemsWithExcludedTags: boolean;
  includeNotes: boolean;
  includeAnnotations: boolean;
  includeFilePaths: boolean;
  includeUrls: boolean;
  includeAbstract: boolean;
}

export interface ExportResult {
  output: string;
  includedCount: number;
  excludedCount: number;
  strippedFieldsSummary: Record<string, number>;
}

export interface SearchHit {
  item: Item;
  keywordScore: number;
  semanticScore: number;
  combinedScore: number;
}

export interface ImportSummary {
  itemsImported: number;
  itemsSkipped: number;
  collectionsImported: number;
  notesImported: number;
  attachmentsImported: number;
  annotationsImported: number;
  filesCopied: number;
}

export interface ModelInfo {
  id: string;
  displayName: string;
  provider: ProviderKind;
  contextWindow: number | null;
  supportsVision: boolean;
  isLocal: boolean;
  isDefault: boolean;
}

export interface ProviderDescriptor {
  kind: ProviderKind;
  label: string;
  isLocal: boolean;
  fallbackModels: ModelInfo[];
}

export interface ProviderConfig {
  kind: ProviderKind;
  apiKey?: string | null;
  baseUrl?: string | null;
  treatAsLocal?: boolean;
}

export interface HealthInfo {
  status: string;
  app: string;
  port: number;
  zoteroCompat: boolean;
  libraryVersion: number;
  itemsCount: number;
  collectionsCount: number;
}

export interface ServerSettings {
  runningPort: number;
  preferredPort: number;
  zoteroCompat: boolean;
  restartRequired: boolean;
}

export type DuplicateConfidence = "high" | "medium";

export interface SmartMergePlan {
  masterKey: string;
  duplicateKeys: string[];
  mergedInput: NewItemInput;
  fieldSources: Record<string, string>;
  gains: string[];
  totalAttachments: number;
  totalNotes: number;
  totalAnnotations: number;
}

export interface DuplicateGroup {
  id: string;
  confidence: DuplicateConfidence;
  reasons: string[];
  items: Item[];
  recommended: SmartMergePlan;
}

export interface DuplicatesSummary {
  groups: DuplicateGroup[];
  totalGroups: number;
  highConfidenceGroups: number;
  totalRedundantItems: number;
}

export interface DuplicatesCount {
  totalGroups: number;
  highConfidenceGroups: number;
  totalRedundantItems: number;
  byCollection?: Record<string, number>;
}

export interface BatchMergeSummary {
  groupsMerged: number;
  itemsRemoved: number;
  mergedKeys: string[];
}

export type ZoteroSyncDirection = "pull" | "push" | "both";

export interface ZoteroSyncStatus {
  zoteroDbExists: boolean;
  zoteroRunning: boolean;
  zoteroItemsCount: number;
  quireItemsCount: number;
  quireDeletedCount: number;
  newInZotero: number;
  newInQuire: number;
  trashedInQuire: number;
}

export interface ZoteroSyncSummary {
  direction: ZoteroSyncDirection;
  mode: string;
  zoteroRunning: boolean;
  backupPath: string | null;
  pulledNew: number;
  pulledUpdated: number;
  pushedNew: number;
  pushedUpdated: number;
  pushedTrashed: number;
  collectionsSynced: number;
  attachmentsCopied: number;
  warning: string | null;
}
