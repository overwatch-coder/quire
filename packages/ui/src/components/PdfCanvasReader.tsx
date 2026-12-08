import { useEffect, useRef, useState } from "react";
import { GlobalWorkerOptions, TextLayer, getDocument, type PDFDocumentProxy } from "pdfjs-dist";
import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import { ZoomIn, ZoomOut } from "lucide-react";
import type { Annotation } from "../types";

GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

interface NormalizedHighlightPosition {
  pageIndex?: number;
  rects?: number[][];
}

interface PendingSelection {
  text: string;
  pageNumber: number;
  positionJson: string;
  popupX: number;
  popupY: number;
}

interface PdfCanvasReaderProps {
  pdfUrl: string;
  annotations: Annotation[];
  activeAnnotationKey?: string | null;
  jumpRequest: { page: number; nonce: number } | null;
  onCreateHighlight: (payload: {
    text: string;
    comment?: string;
    color: string;
    pageLabel: string;
    positionJson: string;
  }) => Promise<void>;
  onSelectAnnotation?: (key: string) => void;
}

const HIGHLIGHT_COLORS = [
  { hex: "#ffd400", label: "Yellow" },
  { hex: "#22c55e", label: "Green" },
  { hex: "#3b82f6", label: "Blue" },
  { hex: "#fb7185", label: "Rose" },
] as const;

function parseNormalizedRects(ann: Annotation, pageNumber: number): number[][] {
  if (!ann.positionJson || ann.positionJson === "{}") return [];
  try {
    const parsed = JSON.parse(ann.positionJson) as NormalizedHighlightPosition;
    const expectedIndex = pageNumber - 1;
    if (
      typeof parsed.pageIndex === "number" &&
      parsed.pageIndex !== expectedIndex
    ) {
      return [];
    }
    if (
      typeof parsed.pageIndex !== "number" &&
      ann.pageLabel !== String(pageNumber)
    ) {
      return [];
    }
    if (!Array.isArray(parsed.rects)) return [];
    // Only render normalized 0..1 coordinates directly onto canvas pages
    return parsed.rects.filter(
      (r) =>
        Array.isArray(r) &&
        r.length === 4 &&
        r.every((v) => typeof v === "number" && v >= 0 && v <= 1.05)
    );
  } catch {
    return [];
  }
}

interface PdfPageCanvasProps {
  doc: PDFDocumentProxy;
  pageNumber: number;
  scale: number;
  pageAnnotations: Annotation[];
  activeAnnotationKey?: string | null;
  onSelectAnnotation?: (key: string) => void;
}

function PdfPageCanvas({
  doc,
  pageNumber,
  scale,
  pageAnnotations,
  activeAnnotationKey,
  onSelectAnnotation,
}: PdfPageCanvasProps) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const textRef = useRef<HTMLDivElement | null>(null);
  const [size, setSize] = useState<{ width: number; height: number }>({
    width: Math.round(612 * scale),
    height: Math.round(792 * scale),
  });
  const [visible, setVisible] = useState(pageNumber <= 3);

  useEffect(() => {
    const el = hostRef.current;
    if (!el) return;
    if (typeof IntersectionObserver === "undefined") {
      setVisible(true);
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          setVisible(true);
        }
      },
      { rootMargin: "450px 0px" }
    );
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!visible) return;
    let cancelled = false;
    let renderTask: { cancel: () => void; promise: Promise<void> } | null = null;
    let textLayer: TextLayer | null = null;

    async function renderPage() {
      const page = await doc.getPage(pageNumber);
      if (cancelled) return;
      const viewport = page.getViewport({ scale });
      setSize({
        width: Math.ceil(viewport.width),
        height: Math.ceil(viewport.height),
      });

      const canvas = canvasRef.current;
      const textDiv = textRef.current;
      if (!canvas || !textDiv) return;

      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.floor(viewport.width * dpr);
      canvas.height = Math.floor(viewport.height * dpr);
      canvas.style.width = `${viewport.width}px`;
      canvas.style.height = `${viewport.height}px`;

      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      renderTask = page.render({ canvasContext: ctx, viewport });
      await renderTask.promise.catch(() => {});
      if (cancelled) return;

      textDiv.replaceChildren();
      textDiv.style.width = `${viewport.width}px`;
      textDiv.style.height = `${viewport.height}px`;
      textDiv.style.setProperty("--scale-factor", String(scale));

      const textContent = await page.getTextContent();
      if (cancelled) return;
      textLayer = new TextLayer({
        textContentSource: textContent,
        container: textDiv,
        viewport,
      });
      await textLayer.render().catch(() => {});
    }

    renderPage();

    return () => {
      cancelled = true;
      renderTask?.cancel();
      textLayer?.cancel();
    };
  }, [doc, pageNumber, scale, visible]);

  return (
    <div
      ref={hostRef}
      className="q-pdf-page"
      data-page-number={pageNumber}
      style={{ width: size.width, height: size.height }}
    >
      <canvas ref={canvasRef} className="q-pdf-canvas" />
      <div className="q-pdf-highlights" aria-hidden="true">
        {pageAnnotations.map((ann) => {
          const rects = parseNormalizedRects(ann, pageNumber);
          return rects.map((r, idx) => (
            <div
              key={`${ann.key}-${idx}`}
              className={`q-pdf-highlight-rect ${
                activeAnnotationKey === ann.key ? "is-active" : ""
              }`}
              style={{
                left: `${r[0] * 100}%`,
                top: `${r[1] * 100}%`,
                width: `${Math.max(0.4, (r[2] - r[0]) * 100)}%`,
                height: `${Math.max(0.8, (r[3] - r[1]) * 100)}%`,
                backgroundColor: ann.color || "#ffd400",
              }}
              onClick={() => onSelectAnnotation?.(ann.key)}
            />
          ));
        })}
      </div>
      <div ref={textRef} className="q-pdf-textlayer textLayer" />
      <span className="q-pdf-page-badge">{pageNumber}</span>
    </div>
  );
}

export function PdfCanvasReader({
  pdfUrl,
  annotations,
  activeAnnotationKey,
  jumpRequest,
  onCreateHighlight,
  onSelectAnnotation,
}: PdfCanvasReaderProps) {
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const [doc, setDoc] = useState<PDFDocumentProxy | null>(null);
  const [numPages, setNumPages] = useState(0);
  const [scale, setScale] = useState(1.2);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selection, setSelection] = useState<PendingSelection | null>(null);
  const [commentOpen, setCommentOpen] = useState(false);
  const [commentText, setCommentText] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let cancelled = false;
    let loadedDoc: PDFDocumentProxy | null = null;
    setLoading(true);
    setError(null);
    setSelection(null);

    const task = getDocument({ url: pdfUrl });
    task.promise
      .then((pdf) => {
        if (cancelled) {
          void pdf.destroy();
          return;
        }
        loadedDoc = pdf;
        setDoc(pdf);
        setNumPages(pdf.numPages);
        setLoading(false);
      })
      .catch((err) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : "Failed to load PDF document");
          setLoading(false);
        }
      });

    return () => {
      cancelled = true;
      void loadedDoc?.destroy();
    };
  }, [pdfUrl]);

  useEffect(() => {
    if (!jumpRequest || !scrollRef.current) return;
    const target = scrollRef.current.querySelector<HTMLElement>(
      `.q-pdf-page[data-page-number="${jumpRequest.page}"]`
    );
    target?.scrollIntoView({ behavior: "smooth", block: "start" });
  }, [jumpRequest]);

  function handleMouseUp() {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || sel.rangeCount === 0) {
      return;
    }
    const text = sel.toString().replace(/\s+/g, " ").trim();
    if (!text) return;

    const range = sel.getRangeAt(0);
    const containerNode =
      range.commonAncestorContainer instanceof HTMLElement
        ? range.commonAncestorContainer
        : range.commonAncestorContainer.parentElement;
    const pageEl = containerNode?.closest<HTMLElement>(".q-pdf-page");
    if (!pageEl) return;

    const pageNumber = Number.parseInt(pageEl.dataset.pageNumber ?? "1", 10) || 1;
    const pageRect = pageEl.getBoundingClientRect();
    if (pageRect.width <= 0 || pageRect.height <= 0) return;

    const rawRects = Array.from(range.getClientRects()).filter(
      (r) => r.width >= 2 && r.height >= 2
    );
    const rects = rawRects.map((r) => [
      Math.max(0, Math.min(1, (r.left - pageRect.left) / pageRect.width)),
      Math.max(0, Math.min(1, (r.top - pageRect.top) / pageRect.height)),
      Math.max(0, Math.min(1, (r.right - pageRect.left) / pageRect.width)),
      Math.max(0, Math.min(1, (r.bottom - pageRect.top) / pageRect.height)),
    ]);

    const bounds = range.getBoundingClientRect();
    setCommentOpen(false);
    setCommentText("");
    setSelection({
      text,
      pageNumber,
      positionJson: JSON.stringify({
        pageIndex: pageNumber - 1,
        rects,
      }),
      popupX: Math.max(120, Math.min(window.innerWidth - 160, bounds.left + bounds.width / 2)),
      popupY: Math.max(64, bounds.top - 12),
    });
  }

  async function saveWithColor(hex: string) {
    if (!selection || saving) return;
    setSaving(true);
    try {
      await onCreateHighlight({
        text: selection.text,
        comment: commentText.trim(),
        color: hex,
        pageLabel: String(selection.pageNumber),
        positionJson: selection.positionJson,
      });
      window.getSelection()?.removeAllRanges();
      setSelection(null);
      setCommentText("");
      setCommentOpen(false);
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="q-pdf-shell">
      <div className="q-pdf-toolbar">
        <span className="q-mono-sub">
          {numPages > 0 ? `${numPages} pages` : loading ? "Loading PDF…" : "PDF"}
          {" · Select any text on the page to highlight"}
        </span>
        <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
          <button
            type="button"
            className="q-btn q-icon-btn"
            onClick={() => setScale((s) => Math.max(0.7, Number((s - 0.15).toFixed(2))))}
            title="Zoom out"
            aria-label="Zoom out"
          >
            <ZoomOut size={14} strokeWidth={1.7} />
          </button>
          <span className="q-mono-sub" style={{ minWidth: 44, textAlign: "center" }}>
            {Math.round(scale * 100)}%
          </span>
          <button
            type="button"
            className="q-btn q-icon-btn"
            onClick={() => setScale((s) => Math.min(2.4, Number((s + 0.15).toFixed(2))))}
            title="Zoom in"
            aria-label="Zoom in"
          >
            <ZoomIn size={14} strokeWidth={1.7} />
          </button>
        </div>
      </div>

      <div
        ref={scrollRef}
        className="q-pdf-scroll"
        onMouseUp={handleMouseUp}
        onScroll={() => {
          if (selection && !commentOpen) setSelection(null);
        }}
      >
        {loading && (
          <div className="q-empty-state">
            <h2>Rendering PDF pages…</h2>
            <p>Loading document canvas and selectable text layer.</p>
          </div>
        )}
        {error && (
          <div className="q-empty-state">
            <h2>Could not render PDF</h2>
            <p>{error}</p>
          </div>
        )}
        {doc &&
          Array.from({ length: numPages }, (_, idx) => idx + 1).map((pageNum) => (
            <PdfPageCanvas
              key={pageNum}
              doc={doc}
              pageNumber={pageNum}
              scale={scale}
              pageAnnotations={annotations.filter(
                (a) =>
                  a.pageLabel === String(pageNum) ||
                  parseNormalizedRects(a, pageNum).length > 0
              )}
              activeAnnotationKey={activeAnnotationKey}
              onSelectAnnotation={onSelectAnnotation}
            />
          ))}
      </div>

      {selection && (
        <div
          className="q-selection-popover"
          style={{ left: selection.popupX, top: selection.popupY }}
          onMouseDown={(e) => e.stopPropagation()}
        >
          <div className="q-popover-swatches">
            {HIGHLIGHT_COLORS.map((c) => (
              <button
                key={c.hex}
                type="button"
                className="q-swatch-btn"
                style={{ backgroundColor: c.hex }}
                title={`Highlight ${c.label} (Page ${selection.pageNumber})`}
                aria-label={`Highlight ${c.label}`}
                disabled={saving}
                onClick={() => void saveWithColor(c.hex)}
              />
            ))}
            <button
              type="button"
              className="q-btn"
              style={{ height: 24, padding: "0 8px", fontSize: 12 }}
              onClick={() => setCommentOpen((v) => !v)}
            >
              + Note
            </button>
            <button
              type="button"
              className="q-btn q-btn-ghost"
              style={{ height: 24, padding: "0 6px", fontSize: 12 }}
              onClick={() => {
                setSelection(null);
                window.getSelection()?.removeAllRanges();
              }}
            >
              Cancel
            </button>
          </div>

          {commentOpen && (
            <div className="q-popover-comment">
              <input
                className="q-input"
                type="text"
                placeholder="Add margin note…"
                value={commentText}
                onChange={(e) => setCommentText(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    void saveWithColor("#ffd400");
                  }
                }}
                autoFocus
              />
              <button
                type="button"
                className="q-btn q-btn-primary"
                disabled={saving}
                onClick={() => void saveWithColor("#ffd400")}
              >
                Save
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
