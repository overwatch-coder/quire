---
name: Quire
description: Calm, high-signal research workspace built around the Proof Sheet visual system.
colors:
  pine-accent: "#146c43"
  pine-accent-dark: "#34d399"
  pine-tint: "#e6f3ec"
  galley-white: "#ffffff"
  silver-stone: "#eef0f3"
  inspector-wash: "#f8f9fa"
  row-hover: "#f3f5f7"
  row-selected: "#eaf4ee"
  obsidian-ink: "#111318"
  slate-muted: "#4b5563"
  slate-faint: "#647082"
  hairline-border: "#dde2e7"
  strong-border: "#c5cdd6"
  amber-local: "#9a4a06"
  amber-local-bg: "#fef3c7"
  crimson-blocked: "#b91c1c"
  crimson-blocked-bg: "#fee2e2"
typography:
  title:
    fontFamily: "-apple-system, BlinkMacSystemFont, \"SF Pro Display\", \"Segoe UI\", Roboto, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.015em"
  body:
    fontFamily: "-apple-system, BlinkMacSystemFont, \"SF Pro Text\", \"Segoe UI\", Roboto, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.45
    letterSpacing: "0em"
  label:
    fontFamily: "-apple-system, BlinkMacSystemFont, \"SF Pro Text\", \"Segoe UI\", Roboto, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "0em"
  mono:
    fontFamily: "ui-monospace, \"SF Mono\", Menlo, Consolas, monospace"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "0em"
rounded:
  sm: "5px"
  md: "8px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
components:
  button-primary:
    backgroundColor: "{colors.pine-accent}"
    textColor: "{colors.galley-white}"
    rounded: "{rounded.sm}"
    padding: "0 10px"
    height: "30px"
  button-secondary:
    backgroundColor: "{colors.galley-white}"
    textColor: "{colors.obsidian-ink}"
    rounded: "{rounded.sm}"
    padding: "0 10px"
    height: "30px"
  input-search:
    backgroundColor: "{colors.galley-white}"
    textColor: "{colors.obsidian-ink}"
    rounded: "{rounded.sm}"
    padding: "0 58px 0 30px"
    height: "30px"
  tag-token:
    backgroundColor: "{colors.galley-white}"
    textColor: "{colors.slate-muted}"
    rounded: "{rounded.sm}"
    padding: "2px 7px"
---

# Design System: Quire

## Overview

**Creative North Star: "The Proof Sheet"**

Quire treats academic reference management like an editorial proof sheet rather than a cluttered desktop database. A cool silver-stone navigation rail frames a bright galley-white paper table and a soft inspection margin where every item's privacy boundary and exact citation export update live as you work.

The workspace avoids toolbar ribbons, modal popups, and decorative chrome. Metadata stays scannable at a glance—title, authors, year, venue, citekey, and policy pip—while AI stays silent behind a single header toggle until explicitly invited.

**Key Characteristics:**
- High signal-to-noise 3-pane workspace with `1px` structural seams and zero nested card cages.
- Invariant semantic color legend where pine green, warm amber, and muted crimson exclusively communicate Sync and AI boundaries.
- Live Proof Margin pairing export rule toggles with an explicit stripped-field exclusion ledger.
- Zero-latency keyboard interactions (`⌘K` command palette opens and closes in `0ms`).

## Colors

The palette pairs cool architectural neutrals with a single committed deep pine accent and strict semantic state indicators.

### Primary
- **Deep Pine** (`#146c43`, dark `#34d399`): Used for primary actions, active view tabs, selected segmentation controls, and cloud-synced status pips.
- **Pine Tint** (`#e6f3ec`): Subtle background highlight for active toggles and text selection.

### Neutral
- **Silver Stone** (`#eef0f3`, dark `#0f1317`): Top bar and left navigation rail ground separating persistent navigation from the central workspace.
- **Galley White** (`#ffffff`, dark `#14191f`): Primary reading and reference-table canvas for maximum legibility.
- **Inspector Wash** (`#f8f9fa`, dark `#11161b`): Right-hand inspection and live export proof surface.
- **Obsidian Ink** (`#111318`, dark `#eef1f5`): Primary typography and active row labels.
- **Slate Muted** (`#4b5563`) & **Slate Faint** (`#647082`): Secondary metadata, table headers, and tabular counts.
- **Hairline Border** (`#dde2e7`) & **Strong Border** (`#c5cdd6`): Structural dividers between panes, table rows, and controls.

### Named Rules
**The Invariant Legend Rule.** Color never decorates. Deep pine signals Cloud Synced or primary action, warm amber (`#9a4a06` on `#fef3c7`) signals Local Only / Ollama or `_private` tags, and muted crimson (`#b91c1c` on `#fee2e2`) signals AI Disabled or offline state.

## Typography

**Display Font:** `-apple-system, BlinkMacSystemFont, "SF Pro Display", "Segoe UI", Roboto, sans-serif`
**Body Font:** `-apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif`
**Label/Mono Font:** `ui-monospace, "SF Mono", Menlo, Consolas, monospace`

**Character:** System sans-serif provides native optical sizing and effortless scanability across macOS, Linux, and Windows, while monospace is strictly reserved for citekeys, DOIs, port numbers, and live BibTeX/CSL code proofs.

### Hierarchy
- **Title** (`600`, `15px`, `1.3` line-height, `-0.015em` tracking): Pane headings and selected paper titles in the inspector.
- **Body** (`400`, `14px`, `1.45` line-height): Standard UI copy and table cells (`13px` in dense rows), capped at `68ch` in paper reader prose.
- **Label** (`600`, `12px`, `1.3` line-height): Sentence-case table column headers, rail group headings, and inline form labels.
- **Mono** (`400`, `11.5px–12px`, `1.5` line-height): Citekeys, DOIs, keyboard hints (`⌘K`), and live export output.

### Named Rules
**The Tabular Numerals Rule.** Every year column, item count, and stripped-field ledger number uses `font-variant-numeric: tabular-nums` so vertical columns never jitter.

## Layout

Desktop uses a full-viewport (`100vh`) grid: a `48px` top bar above a 3-pane workspace consisting of a `224px` left rail (with internally scrolling collections/tags and a pinned footer), a fluid center table or reader, and a `390px` right inspector (`356px` + `320px` when the quiet AI drawer opens). Below `1080px`, the venue column hides and the inspector narrows to `330px`. Below `820px`, panes stack vertically with a `220px` capped rail so library rows remain immediately reachable.

## Elevation & Depth

Surfaces are flat by default and separated by `1px` borders and subtle neutral value shifts between rail, galley, and inspector. Shadows are reserved exclusively for floating command-palette overlays (`0 10px 28px rgba(17, 19, 24, 0.12)`).

### Shadow Vocabulary
- **Popover Overlay** (`box-shadow: 0 10px 28px rgba(17, 19, 24, 0.12)`): Applied only to the centered `⌘K` command palette dialog.

### Named Rules
**The Single-Boundary Rule.** Never combine a `1px` border with a wide drop shadow on cards, and never nest bordered cards inside other bordered cards.

## Shapes

Controls use crisp, restrained `5px` corners (`--radius-sm`) for buttons, inputs, segmented controls, and tags, paired with `8px` corners (`--radius`) for larger sheets (`paper-sheet`, `palette`, `panel-box`). Policy pips (`7px`) are pure circles.

## Components

### Buttons
- **Shape:** Subtle rounded rectangle (`5px` radius, `30px` height, `0 10px` padding).
- **Primary:** Deep pine fill (`#146c43`) with white text (`#ffffff`) and tactile `:active` press (`scale(0.97)`).
- **Hover / Focus:** Explicit `140ms ease-out` background/border transition and `2px` pine focus-visible outline (`2px` offset).
- **Secondary / Ghost:** Galley white fill with `1px` hairline border for secondary actions; transparent background with muted text for quiet header toggles (`AI`).

### Chips
- **Style:** `2px 7px` padding, `5px` radius, `1px` hairline border (`#dde2e7`), galley white ground.
- **State:** Private tags (`_private`, `private`) switch to warm amber border and tint (`#9a4a06` on `#fef3c7`).

### Cards / Containers
- **Corner Style:** `8px` radius on studio boxes and reader paper sheets.
- **Background:** Inspector wash (`#f8f9fa`) for configuration boxes; galley white (`#ffffff`) for the paper reader sheet.
- **Shadow Strategy:** Zero shadow; `1px` hairline border only.
- **Internal Padding:** `16px` (`32px 38px` inside the paper reader sheet).

### Inputs / Fields
- **Style:** `1px` hairline border (`#dde2e7`), `5px` radius, galley white background, pine `caret-color`.
- **Focus:** Border shifts cleanly to deep pine (`#146c43`).

### Navigation
- **Style:** `224px` left rail on silver-stone ground with `6px 8px` items, `13px` sentence-case labels, and pinned bottom status footer showing local server port and Zotero-untouched guarantee.

### Live Proof Margin
Pairs inline export checkboxes (`Abstract`, `URLs`, `File path`, `Notes`, `Skip _private`) with a format switcher (`BibTeX`, `Obsidian`, `CSL`), an explicit stripped-field exclusion ledger, and a live monospace code preview.

## Do's and Don'ts

### Do:
- **Do** keep title, authors, year (`tabular-nums`), venue, citekey, and policy pip visible in every library row.
- **Do** use inline drawers or segmented controls instead of modal popups for adding collections, papers, highlights, or switching policies.
- **Do** keep `⌘K` command-palette open/close at `0ms` with zero entrance animation.

### Don't:
- **Don't** place uppercase eyebrow kickers above section headings or use Unicode emojis as UI icons.
- **Don't** use `transition: all` or add decorative AI buttons inside library rows.
- **Don't** draw one-sided accent bars down the edge of rounded containers.
