# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

delegated: Tauri v2 + Rust core (SQLite WAL/FTS5, Axum local server on 127.0.0.1:23119/23120, pluggable AI providers) + shared React/TypeScript UI + Cloudflare Workers (SQLite Durable Objects + R2 + Workers Assets) with Docker sync portability

## Users

Academic researchers, writers, and deep readers who organize papers, annotate PDFs, cite in Obsidian/Markdown, LaTeX/Overleaf (`.bib`), and Microsoft Word, and want full control over UI, export, privacy, and AI.

## Product Purpose

Standalone end-to-end reference manager and research workspace with full Zotero parity, drop-in compatibility with Zotero Browser Connectors/Local API/CSL, granular Export/Sync/AI policy controls, built-in Better BibTeX citekeys and PDF renaming, offline semantic search, and pluggable AI.

## Positioning

Combines Zotero's ecosystem compatibility with native Rust speed, first-class Export/Sync/AI privacy policies, built-in citekey & file management without plugins, and a calm minimalist workspace where AI stays out of the way until invited.

## Operating Context

Primary writing targets: Obsidian/Markdown, LaTeX/Overleaf (`.bib`), Microsoft Word, plus focused reading, annotating, and organizing. Local Zotero 10 (`~/Zotero`) remains completely untouched; read-only import brings in existing libraries safely.

## Capabilities and Constraints

- Full library management: items, creators, hierarchical collections, tags, rich notes, attachments, and PDF/EPUB annotations.
- Search: SQLite FTS5 full-text search combined with offline semantic vector search.
- Granular Export Profiles with live preview: control exact fields, notes, annotations, local file paths, URLs, abstracts, and tag inclusion/exclusion per export target (BibTeX, BibLaTeX, RIS, CSL JSON, Obsidian Markdown).
- Sync and AI privacy scopes per item and per collection (`cloud`, `local_only`, `local_ollama`, `disabled`).
- Built-in Better BibTeX-style citekeys (pinned/unpinned, customizable templates) and smart PDF renaming.
- Watch folder ingestion with automatic DOI/CrossRef/OpenAlex/arXiv metadata resolution.
- Keyboard-first workflows including `⌘K` command palette.
- Drop-in local HTTP server on `127.0.0.1:23119` (or side-by-side `:23120`) supporting Zotero Browser Connectors (`/connector/*`), Local API v3 (`/api/*`), and Quire UI routes (`/quire/v1/*`).
- Self-hosted sync on Cloudflare Workers + SQLite Durable Objects + R2 + WebSocket push, plus custom Web Library served via Workers Assets, with portable REST design for Docker deployment.
- Pluggable AI providers (Gemini, OpenAI, Groq, Ollama, and custom OpenAI-compatible endpoints) with live non-legacy model discovery.

## Brand Commitments

Product name: **Quire**. User-specified aesthetic direction: clean minimalist (high signal-to-noise precision — never hiding key metadata like authors, year, venue, or tags behind excessive whitespace; no cluttered ribbons or toolbars; no over-prominent AI chrome; prefer inline, drawer, or popover controls over interruptive modal popups).

## Evidence on Hand

Real local Zotero 10.0.9 library at `~/Zotero/zotero.sqlite` (84 items, 9 collections, 18 attachments, 1 note; schema userdata v131) available read-only for import testing.

## Product Principles

1. Quiet precision over visual noise.
2. User sovereignty over export, sync, and AI boundaries.
3. Zero-latency local-first speed.
4. Ecosystem compatibility without legacy bloat.
