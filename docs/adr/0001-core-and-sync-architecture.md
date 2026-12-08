# 0001: Rust Core with Shared React UI and Cloudflare Durable Objects Sync

Status: accepted

We use a Rust core (`crates/core`, `crates/ai`, `crates/local-server`) embedded in Tauri v2 for macOS, Linux, and Windows, paired with a single shared React/TypeScript UI (`packages/ui`) rendered in both Tauri and the Web Library, and a Cloudflare Workers + SQLite Durable Objects (`LibraryDO`) + R2 sync backend.

## Considered Options

- **Electron + Node backend**: Simpler single-language stack, but ships a full Chromium runtime (~200+ MB), consumes more RAM, and cannot compile directly into Tauri v2 mobile targets later.
- **VPS Docker (Postgres + MinIO + Axum)**: Full control with zero vendor lock-in, but requires maintaining TLS, backups, object storage, and WebSocket scaling; kept viable later because the sync API is standard versioned REST + content-addressed blobs + WebSocket invalidation.
- **Pure D1 without Durable Objects**: Lacks per-library serializable transactions for atomic `If-Unmodified-Since-Version` checks and integrated WebSocket Hibernation push.

## Consequences

- Each Library maps to one SQLite-backed `LibraryDO` (`new_sqlite_classes`) that serializes version increments and broadcasts invalidations to hibernated WebSocket clients, while R2 stores deduplicated attachments with zero egress fees.
- Local SQLite (WAL + FTS5 + vector embeddings) remains the source of truth on desktop, keeping Zotero (`~/Zotero`) completely untouched and enforcing `PolicyScope` locally before any sync or AI call runs.
