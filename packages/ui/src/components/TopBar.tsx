import {
  BookOpen,
  Moon,
  PanelLeft,
  PanelRight,
  Search,
  Sparkles,
  Sun,
} from "lucide-react";
import type { WorkspaceTab } from "../types";

interface TopBarProps {
  search: string;
  onSearchChange: (val: string) => void;
  activeTab: WorkspaceTab;
  onTabChange: (tab: WorkspaceTab) => void;
  leftCollapsed: boolean;
  onToggleLeft: () => void;
  rightCollapsed: boolean;
  onToggleRight: () => void;
  showRightToggle: boolean;
  aiOpen: boolean;
  onToggleAi: () => void;
  theme: "light" | "dark";
  onToggleTheme: () => void;
  onOpenPalette: () => void;
}

export function TopBar({
  search,
  onSearchChange,
  activeTab,
  onTabChange,
  leftCollapsed,
  onToggleLeft,
  rightCollapsed,
  onToggleRight,
  showRightToggle,
  aiOpen,
  onToggleAi,
  theme,
  onToggleTheme,
  onOpenPalette,
}: TopBarProps) {
  return (
    <header className="q-topbar">
      <div className="q-topbar-left">
        <button
          type="button"
          className={`q-btn q-icon-btn ${!leftCollapsed ? "is-active" : ""}`}
          onClick={onToggleLeft}
          title={leftCollapsed ? "Expand left sidebar" : "Collapse left sidebar"}
          aria-label="Toggle left sidebar"
        >
          <PanelLeft size={15} strokeWidth={1.7} />
        </button>
        <span className="q-brand">
          <BookOpen size={16} strokeWidth={1.7} />
          Quire
        </span>
      </div>

      <div className="q-topbar-center">
        <div className="q-search-wrap">
          <span className="q-search-icon" aria-hidden="true">
            <Search size={14} strokeWidth={1.7} />
          </span>
          <input
            className="q-search-input"
            type="search"
            value={search}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="Search titles, authors, citekeys, fulltext…"
            aria-label="Search library"
          />
          <button
            type="button"
            className="q-kbd-btn"
            onClick={onOpenPalette}
            title="Open command palette"
          >
            ⌘K
          </button>
        </div>
      </div>

      <div className="q-topbar-right">
        <div className="q-segmented" role="tablist" aria-label="Workspace view">
          {(
            [
              ["library", "Library"],
              ["reader", "Reader"],
              ["export", "Export"],
              ["settings", "Settings"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={activeTab === id}
              className={`q-seg-btn ${activeTab === id ? "is-active" : ""}`}
              onClick={() => onTabChange(id)}
            >
              {label}
            </button>
          ))}
        </div>

        <button
          type="button"
          className={`q-btn q-btn-ghost ${aiOpen ? "is-active" : ""}`}
          onClick={onToggleAi}
          title="Toggle quiet research assistant"
          aria-pressed={aiOpen}
        >
          <Sparkles size={14} strokeWidth={1.7} />
          AI
        </button>

        {showRightToggle && (
          <button
            type="button"
            className={`q-btn q-icon-btn ${!rightCollapsed ? "is-active" : ""}`}
            onClick={onToggleRight}
            title={rightCollapsed ? "Expand inspector sidebar" : "Collapse inspector sidebar"}
            aria-label="Toggle right inspector sidebar"
          >
            <PanelRight size={15} strokeWidth={1.7} />
          </button>
        )}

        <button
          type="button"
          className="q-btn q-icon-btn"
          onClick={onToggleTheme}
          title={theme === "dark" ? "Switch to light mode" : "Switch to dark mode"}
          aria-label="Toggle color theme"
        >
          {theme === "dark" ? (
            <Sun size={15} strokeWidth={1.7} />
          ) : (
            <Moon size={15} strokeWidth={1.7} />
          )}
        </button>
      </div>
    </header>
  );
}
