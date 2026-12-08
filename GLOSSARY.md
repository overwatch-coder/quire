# Quire

Quire is a local-first reference library, reader, and citation workspace with policy-controlled export, sync, and AI boundaries.

## Language

### Library & Bibliography

**Library**:
A named container of references, collections, and files that shares a monotonic sync version and storage namespace.
_Avoid_: Database, vault, workspace

**Item**:
A single bibliographic entry (article, book, preprint, thesis, webpage, or report) identified by an immutable key within a Library.
_Avoid_: Record, entry, citation, reference

**Creator**:
An author, editor, translator, or contributor ordered on an Item by role and position.
_Avoid_: Author, person

**Citekey**:
A human-readable citation identifier (such as `vaswani2017attention`) used in LaTeX, Pandoc, and Markdown, optionally pinned against automatic regeneration.
_Avoid_: BibKey, slug, alias

**Collection**:
A named, optionally nested folder that groups Items without duplicating them.
_Avoid_: Folder, category, playlist

**Tag**:
A short label attached to an Item; tags prefixed with `_` (such as `_private`) are treated as internal metadata unless explicitly allowed.
_Avoid_: Label, keyword, badge

### Reading & Files

**Attachment**:
A local or remote file or web snapshot linked to an Item, tracked by content hash and storage mode.
_Avoid_: Document, blob, asset

**Annotation**:
A highlight, area clip, or margin comment anchored to a page and coordinates inside an Attachment.
_Avoid_: Markup, bookmark, highlight

**Note**:
A rich Markdown or HTML research note attached to an Item or standalone in a Library.
_Avoid_: Memo, scratchpad

**WatchFolder**:
A user-chosen directory monitored for newly dropped PDFs so metadata resolution and filing happen automatically.
_Avoid_: Inbox, hot folder

### Policies, Export & Sync

**ExportProfile**:
A named rule set specifying output format, included/excluded fields, tag filters, and whether notes, annotations, or file paths appear in exported text.
_Avoid_: Template, preset, filter

**PolicyScope**:
The effective sync and AI privacy boundary resolved for an Item from its own override and its containing Collections (most-restrictive wins).
_Avoid_: Permission, ACL, rule

**SyncCursor**:
The monotonic integer library version and cached last-synced object snapshot used to detect conflicts and exchange incremental deltas.
_Avoid_: Timestamp, watermark, checkpoint

**AiProvider**:
A configured local or cloud model endpoint (with live non-legacy model discovery) gated by PolicyScope before any item text leaves the device.
_Avoid_: LLM, backend, engine
