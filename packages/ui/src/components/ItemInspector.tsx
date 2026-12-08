import { useState } from "react";
import { BookOpen, Copy, FileText, Folder, Plus, Trash2 } from "lucide-react";
import type { Collection, Item, PolicyScope } from "../types";

interface ItemInspectorProps {
  item: Item | null;
  collections: Collection[];
  policy: PolicyScope;
  loading?: boolean;
  onAddNote: (itemKey: string, title: string, content: string) => Promise<void>;
  onDeleteItem: (itemKey: string) => Promise<void>;
  onOpenReader: () => void;
  onOpenSettings: () => void;
  onNotify: (msg: string) => void;
}

type InspectorTab = "info" | "notes" | "attachments";

function formatItemTypeLabel(raw: string): string {
  return raw
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .replace(/^./, (c) => c.toUpperCase());
}

function formatBytes(bytes: number): string {
  if (!bytes) return "";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function ItemInspector({
  item,
  collections,
  policy,
  loading = false,
  onAddNote,
  onDeleteItem,
  onOpenReader,
  onOpenSettings,
  onNotify,
}: ItemInspectorProps) {
  const [tab, setTab] = useState<InspectorTab>("info");
  const [noteTitle, setNoteTitle] = useState("");
  const [noteBody, setNoteBody] = useState("");
  const [savingNote, setSavingNote] = useState(false);

  if (!item && loading) {
    return (
      <aside className="q-inspector" aria-busy="true" aria-label="Loading inspector">
        <div className="q-inspector-skeleton">
          <div className="q-inspector-skeleton-tabs">
            <span className="q-skeleton q-skeleton-line" style={{ height: 28 }} />
          </div>
          <div className="q-section">
            <span className="q-skeleton q-skeleton-line" style={{ width: "88%", height: 16 }} />
            <span
              className="q-skeleton q-skeleton-line"
              style={{ width: "68%", height: 16, marginTop: 8 }}
            />
            <span
              className="q-skeleton q-skeleton-line"
              style={{ width: "52%", height: 12, marginTop: 12 }}
            />
            <div className="q-inspector-skeleton-meta">
              <span className="q-skeleton q-skeleton-line" style={{ width: "42%" }} />
              <span className="q-skeleton q-skeleton-line" style={{ width: "74%" }} />
              <span className="q-skeleton q-skeleton-line" style={{ width: "36%" }} />
              <span className="q-skeleton q-skeleton-line" style={{ width: "66%" }} />
              <span className="q-skeleton q-skeleton-line" style={{ width: "46%" }} />
              <span className="q-skeleton q-skeleton-line" style={{ width: "80%" }} />
            </div>
          </div>
          <div className="q-section">
            <span className="q-skeleton q-skeleton-line" style={{ width: "32%", marginBottom: 10 }} />
            <span className="q-skeleton q-skeleton-line" style={{ width: "96%", marginTop: 8 }} />
            <span className="q-skeleton q-skeleton-line" style={{ width: "92%", marginTop: 8 }} />
            <span className="q-skeleton q-skeleton-line" style={{ width: "88%", marginTop: 8 }} />
            <span className="q-skeleton q-skeleton-line" style={{ width: "64%", marginTop: 8 }} />
          </div>
        </div>
      </aside>
    );
  }

  if (!item) {
    return (
      <aside className="q-inspector">
        <div className="q-section">
          <h2 className="q-inspector-title">Inspector</h2>
          <p className="q-inspector-sub">
            Select any paper to view citation info, abstract, notes, and attached PDFs.
          </p>
        </div>
      </aside>
    );
  }

  const authors = item.creators
    .map((c) => `${c.firstName} ${c.lastName}`.trim())
    .filter(Boolean)
    .join(", ");

  const itemCollectionNames = item.collections
    .map((key) => collections.find((c) => c.key === key)?.name)
    .filter((name): name is string => Boolean(name));

  const policySummary = `${
    policy.syncPolicy === "local_only" ? "Local Only" : "Cloud Sync"
  } · ${
    policy.aiPolicy === "disabled"
      ? "No AI"
      : policy.aiPolicy === "local_ollama"
      ? "Local AI Only"
      : "Cloud AI"
  }`;

  async function handleSaveNote(e: React.FormEvent) {
    e.preventDefault();
    if (!item || !noteBody.trim()) return;
    setSavingNote(true);
    try {
      await onAddNote(
        item.key,
        noteTitle.trim() || "Research Note",
        noteBody.trim()
      );
      setNoteTitle("");
      setNoteBody("");
    } finally {
      setSavingNote(false);
    }
  }

  return (
    <aside className="q-inspector">
      <div className="q-inspector-tabs">
        <div className="q-segmented" role="tablist" aria-label="Paper inspector tabs" style={{ width: "100%" }}>
          {(
            [
              ["info", "Info"],
              ["notes", `Notes (${item.notes.length})`],
              ["attachments", `Files (${item.attachments.length})`],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={tab === id}
              className={`q-seg-btn ${tab === id ? "is-active" : ""}`}
              style={{ flex: 1 }}
              onClick={() => setTab(id)}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      {tab === "info" && (
        <>
          <div className="q-section">
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 8 }}>
              <h2 className="q-inspector-title">{item.title}</h2>
              <button
                type="button"
                className="q-btn q-btn-ghost q-icon-btn"
                onClick={() => onDeleteItem(item.key)}
                title="Move item to deleted log"
                aria-label="Delete item"
              >
                <Trash2 size={14} strokeWidth={1.65} />
              </button>
            </div>
            <div className="q-inspector-sub">
              {authors || "Unknown author"}
              {item.year ? ` · ${item.year}` : ""}
            </div>

            <div className="q-meta-grid">
              <span className="q-meta-key">Type</span>
              <span className="q-meta-val">{formatItemTypeLabel(item.itemType)}</span>

              <span className="q-meta-key">Citekey</span>
              <span className="q-meta-val mono" style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <span>{item.citekey || item.key}</span>
                <button
                  type="button"
                  className="q-inline-icon-btn"
                  title="Copy citekey"
                  aria-label="Copy citekey"
                  onClick={() => {
                    navigator.clipboard?.writeText(item.citekey || item.key).catch(() => {});
                    onNotify(`Copied @${item.citekey || item.key}`);
                  }}
                >
                  <Copy size={12} strokeWidth={1.7} />
                </button>
              </span>

              <span className="q-meta-key">Venue</span>
              <span className="q-meta-val">{item.publicationTitle || "—"}</span>

              <span className="q-meta-key">DOI</span>
              <span className="q-meta-val mono">{item.doi || "—"}</span>

              {item.url && (
                <>
                  <span className="q-meta-key">URL</span>
                  <span className="q-meta-val mono" style={{ wordBreak: "break-all" }}>
                    {item.url}
                  </span>
                </>
              )}

              {itemCollectionNames.length > 0 && (
                <>
                  <span className="q-meta-key">Collections</span>
                  <span className="q-meta-val">
                    {itemCollectionNames.map((n) => (
                      <span key={n} className="q-inline-col-badge">
                        <Folder size={11} strokeWidth={1.7} />
                        {n}
                      </span>
                    ))}
                  </span>
                </>
              )}
            </div>

            {item.tags.length > 0 && (
              <div className="q-tag-row">
                {item.tags.map((tag) => (
                  <span
                    key={tag}
                    className={`q-tag ${
                      tag.startsWith("_") || tag === "private" ? "is-private" : ""
                    }`}
                  >
                    {tag}
                  </span>
                ))}
              </div>
            )}
          </div>

          {item.abstractNote?.trim() && (
            <div className="q-section">
              <div className="q-section-head">
                <span>Abstract</span>
              </div>
              <p className="q-abstract-body">{item.abstractNote.trim()}</p>
            </div>
          )}

          <div className="q-section q-policy-quiet">
            <span>{policySummary}</span>
            <button type="button" className="q-link-btn" onClick={onOpenSettings}>
              Change in Settings →
            </button>
          </div>
        </>
      )}

      {tab === "notes" && (
        <div className="q-section">
          <form onSubmit={handleSaveNote} className="q-inline-form" style={{ marginBottom: 14 }}>
            <input
              className="q-input"
              type="text"
              placeholder="Note title (optional)"
              value={noteTitle}
              onChange={(e) => setNoteTitle(e.target.value)}
            />
            <textarea
              className="q-textarea"
              rows={3}
              placeholder="Write a research note (indexed by FTS5)…"
              value={noteBody}
              onChange={(e) => setNoteBody(e.target.value)}
              required
            />
            <div style={{ display: "flex", justifyContent: "flex-end" }}>
              <button
                type="submit"
                className="q-btn q-btn-primary"
                disabled={!noteBody.trim() || savingNote}
              >
                <Plus size={13} strokeWidth={1.7} />
                {savingNote ? "Saving…" : "Add Note"}
              </button>
            </div>
          </form>

          {item.notes.length === 0 ? (
            <p className="q-inspector-sub">No notes attached to this paper yet.</p>
          ) : (
            <div className="q-stack-list">
              {item.notes.map((n) => (
                <div key={n.key} className="q-note-entry">
                  {n.title && <div className="q-note-title">{n.title}</div>}
                  <div className="q-note-body">{n.content}</div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {tab === "attachments" && (
        <div className="q-section">
          {item.attachments.length === 0 ? (
            <p className="q-inspector-sub">
              No attached files stored yet. Attach or read structured text in the Reader view.
            </p>
          ) : (
            <div className="q-stack-list">
              {item.attachments.map((att) => (
                <div key={att.key} className="q-att-row">
                  <div className="q-att-main">
                    <FileText size={14} strokeWidth={1.7} />
                    <div style={{ minWidth: 0 }}>
                      <div className="q-att-title">{att.title}</div>
                      <div className="q-mono-sub">
                        {att.contentType || "file"}
                        {att.fileSize ? ` · ${formatBytes(att.fileSize)}` : ""}
                      </div>
                    </div>
                  </div>
                  <button type="button" className="q-btn" onClick={onOpenReader}>
                    <BookOpen size={13} strokeWidth={1.7} />
                    Open
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </aside>
  );
}
