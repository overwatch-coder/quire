import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import type { QuireClient } from "../api/client";
import type { Item } from "../types";
import { PdfCanvasReader } from "./PdfCanvasReader";

interface ReaderViewProps {
  client: QuireClient;
  item: Item | null;
  onAddAnnotation: (
    itemKey: string,
    payload: {
      attachmentKey?: string;
      text: string;
      comment?: string;
      color?: string;
      pageLabel?: string;
      positionJson?: string;
    }
  ) => Promise<void>;
  onDeleteAnnotation: (annotationKey: string) => Promise<void>;
  onAddNote: (itemKey: string, title: string, content: string) => Promise<void>;
}

export function ReaderView({
  client,
  item,
  onAddAnnotation,
  onDeleteAnnotation,
  onAddNote,
}: ReaderViewProps) {
  const pdfAttachment = item?.attachments.find(
    (a) => a.contentType.includes("pdf") || a.title.toLowerCase().endsWith(".pdf")
  );
  const [surfaceMode, setSurfaceMode] = useState<"pdf" | "text">("pdf");
  const [addingAnn, setAddingAnn] = useState(false);
  const [annText, setAnnText] = useState("");
  const [annComment, setAnnComment] = useState("");
  const [annPage, setAnnPage] = useState("1");
  const [annColor, setAnnColor] = useState("#ffd400");
  const [noteBody, setNoteBody] = useState("");
  const [activeAnnKey, setActiveAnnKey] = useState<string | null>(null);
  const [jumpRequest, setJumpRequest] = useState<{ page: number; nonce: number } | null>(null);

  if (!item) {
    return (
      <section className="q-center">
        <div className="q-pane-header">
          <h1 className="q-pane-title">Reader</h1>
        </div>
        <div className="q-empty-state">
          <h2>No paper selected</h2>
          <p>Select an item from your Library to read its PDF, highlights, and notes.</p>
        </div>
      </section>
    );
  }

  async function submitAnnotation(e: React.FormEvent) {
    e.preventDefault();
    if (!item || !annText.trim()) return;
    await onAddAnnotation(item.key, {
      attachmentKey: pdfAttachment?.key,
      text: annText.trim(),
      comment: annComment.trim(),
      color: annColor,
      pageLabel: annPage.trim() || "1",
    });
    setAnnText("");
    setAnnComment("");
    setAddingAnn(false);
  }

  async function submitNote(e: React.FormEvent) {
    e.preventDefault();
    if (!item || !noteBody.trim()) return;
    await onAddNote(item.key, "Research Note", noteBody.trim());
    setNoteBody("");
  }

  const showPdfCanvas = Boolean(pdfAttachment && pdfAttachment.path && surfaceMode === "pdf");

  return (
    <section className="q-center">
      <div className="q-pane-header">
        <h1 className="q-pane-title">{pdfAttachment ? pdfAttachment.title : item.title}</h1>
        <div className="q-pane-actions">
          <span className="q-pane-meta">{item.annotations.length} annotations</span>
          {pdfAttachment && pdfAttachment.path && (
            <div className="q-segmented">
              <button
                type="button"
                className={`q-seg-btn ${surfaceMode === "pdf" ? "is-active" : ""}`}
                onClick={() => setSurfaceMode("pdf")}
              >
                PDF
              </button>
              <button
                type="button"
                className={`q-seg-btn ${surfaceMode === "text" ? "is-active" : ""}`}
                onClick={() => setSurfaceMode("text")}
              >
                Structured Text
              </button>
            </div>
          )}
        </div>
      </div>

      <div className="q-reader">
        <div className="q-reader-stage">
          {showPdfCanvas && pdfAttachment ? (
            <PdfCanvasReader
              pdfUrl={client.attachmentFileUrl(pdfAttachment.key)}
              annotations={item.annotations}
              activeAnnotationKey={activeAnnKey}
              jumpRequest={jumpRequest}
              onSelectAnnotation={(key) => setActiveAnnKey(key)}
              onCreateHighlight={async (payload) => {
                await onAddAnnotation(item.key, {
                  attachmentKey: pdfAttachment.key,
                  ...payload,
                });
              }}
            />
          ) : (
            <article className="q-paper-sheet">
              <h2>{item.title}</h2>
              <div className="q-paper-byline">
                {item.creators.map((c) => `${c.firstName} ${c.lastName}`.trim()).join(", ") || "Unknown"}
                {item.publicationTitle ? ` · ${item.publicationTitle}` : ""}
                {item.year ? ` (${item.year})` : ""}
              </div>
              <p className="q-paper-p">
                {item.abstractNote ||
                  "No abstract stored for this item yet. Add a highlight or note in the margin rail on the right."}
              </p>
              {item.notes.length > 0 && (
                <>
                  <h3 style={{ fontSize: 13, marginTop: 22, marginBottom: 8 }}>Notes</h3>
                  {item.notes.map((n) => (
                    <p key={n.key} className="q-paper-p">
                      {n.content}
                    </p>
                  ))}
                </>
              )}
            </article>
          )}
        </div>

        <aside className="q-reader-rail">
          <div className="q-section-head" style={{ marginBottom: 2 }}>
            <span>Annotations</span>
            <button type="button" className="q-btn" onClick={() => setAddingAnn((v) => !v)}>
              <Plus size={13} strokeWidth={1.7} />
              Highlight
            </button>
          </div>

          {addingAnn && (
            <form className="q-inline-form" onSubmit={submitAnnotation}>
              <textarea
                className="q-textarea"
                rows={2}
                placeholder="Quoted passage…"
                value={annText}
                onChange={(e) => setAnnText(e.target.value)}
                required
              />
              <input
                className="q-input"
                type="text"
                placeholder="Margin comment"
                value={annComment}
                onChange={(e) => setAnnComment(e.target.value)}
              />
              <div style={{ display: "flex", gap: 6 }}>
                <input
                  className="q-input"
                  style={{ width: 64 }}
                  type="text"
                  placeholder="Page"
                  value={annPage}
                  onChange={(e) => setAnnPage(e.target.value)}
                />
                <select
                  className="q-select"
                  value={annColor}
                  onChange={(e) => setAnnColor(e.target.value)}
                >
                  <option value="#ffd400">Yellow</option>
                  <option value="#22c55e">Green</option>
                  <option value="#3b82f6">Blue</option>
                  <option value="#fb7185">Rose</option>
                </select>
              </div>
              <div style={{ display: "flex", gap: 6, justifyContent: "flex-end" }}>
                <button type="button" className="q-btn" onClick={() => setAddingAnn(false)}>
                  Cancel
                </button>
                <button type="submit" className="q-btn q-btn-primary">
                  Save
                </button>
              </div>
            </form>
          )}

          {item.annotations.length === 0 ? (
            <div style={{ fontSize: 12.5, color: "var(--muted)" }}>
              No annotations yet. Drag across text in the PDF to highlight in-place, or add a manual quote above.
            </div>
          ) : (
            item.annotations.map((ann) => {
              const pageNum = Number.parseInt(ann.pageLabel || "1", 10) || 1;
              return (
                <div
                  key={ann.key}
                  className={`q-ann-card ${activeAnnKey === ann.key ? "is-active" : ""}`}
                  onClick={() => {
                    setActiveAnnKey(ann.key);
                    setJumpRequest({ page: pageNum, nonce: Date.now() });
                  }}
                >
                  <div className="q-ann-meta" style={{ justifyContent: "space-between" }}>
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                      <span className="q-ann-swatch" style={{ background: ann.color }} />
                      <span>Page {ann.pageLabel || "1"}</span>
                    </span>
                    <button
                      type="button"
                      className="q-inline-icon-btn"
                      title="Delete highlight"
                      aria-label="Delete highlight"
                      onClick={(e) => {
                        e.stopPropagation();
                        void onDeleteAnnotation(ann.key);
                      }}
                    >
                      <Trash2 size={12} strokeWidth={1.7} />
                    </button>
                  </div>
                  <div style={{ fontSize: 12.5, marginBottom: 4 }}>"{ann.text}"</div>
                  {ann.comment && (
                    <div style={{ fontSize: 12, color: "var(--muted)" }}>{ann.comment}</div>
                  )}
                </div>
              );
            })
          )}

          <form className="q-inline-form" style={{ marginTop: "auto" }} onSubmit={submitNote}>
            <label className="q-field-label" htmlFor="reader-quick-note">
              Quick paper note
            </label>
            <textarea
              id="reader-quick-note"
              className="q-textarea"
              rows={2}
              placeholder="Write a note (indexed by FTS5)…"
              value={noteBody}
              onChange={(e) => setNoteBody(e.target.value)}
            />
            <button type="submit" className="q-btn">
              Save note
            </button>
          </form>
        </aside>
      </div>
    </section>
  );
}
