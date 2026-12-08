import { useEffect, useRef, useState } from "react";
import type { Item, WorkspaceTab } from "../types";

interface CommandPaletteProps {
  open: boolean;
  items: Item[];
  selectedItem: Item | null;
  theme: "light" | "dark";
  onClose: () => void;
  onSelectItem: (key: string) => void;
  onTabChange: (tab: WorkspaceTab) => void;
  onToggleAi: () => void;
  onToggleTheme: () => void;
  onImportZotero: () => void;
}

export function CommandPalette({
  open,
  items,
  selectedItem,
  theme,
  onClose,
  onSelectItem,
  onTabChange,
  onToggleAi,
  onToggleTheme,
  onImportZotero,
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) {
      setQuery("");
      inputRef.current?.focus();
    }
  }, [open]);

  if (!open) return null;

  const q = query.trim().toLowerCase();
  const actions = [
    {
      id: "tab-library",
      label: "Go to Library Table",
      hint: "View",
      run: () => onTabChange("library"),
    },
    {
      id: "tab-reader",
      label: "Open Built-in Reader",
      hint: "View",
      run: () => onTabChange("reader"),
    },
    {
      id: "tab-export",
      label: "Open Export Profiles Studio",
      hint: "Export",
      run: () => onTabChange("export"),
    },
    {
      id: "tab-settings",
      label: "Open Settings & AI Providers",
      hint: "Settings",
      run: () => onTabChange("settings"),
    },
    {
      id: "toggle-ai",
      label: "Toggle Quiet AI Assistant",
      hint: "AI",
      run: onToggleAi,
    },
    {
      id: "toggle-theme",
      label: `Switch to ${theme === "dark" ? "Light" : "Dark"} Mode`,
      hint: "Theme",
      run: onToggleTheme,
    },
    {
      id: "import-zotero",
      label: "Import Read-Only from ~/Zotero",
      hint: "Import",
      run: onImportZotero,
    },
  ];

  const filteredActions = actions.filter(
    (a) => !q || a.label.toLowerCase().includes(q) || a.hint.toLowerCase().includes(q)
  );
  const filteredItems = items
    .filter(
      (it) =>
        !q ||
        it.title.toLowerCase().includes(q) ||
        it.citekey.toLowerCase().includes(q)
    )
    .slice(0, 6);

  return (
    <div
      className="q-palette-backdrop"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="q-palette" role="dialog" aria-label="Command palette">
        <input
          ref={inputRef}
          className="q-palette-input"
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={
            selectedItem
              ? `Command or jump to paper (active: ${selectedItem.citekey})…`
              : "Type a command or jump to paper…"
          }
        />
        <div className="q-palette-list">
          {filteredActions.map((act) => (
            <button
              key={act.id}
              type="button"
              className="q-palette-item"
              onClick={() => {
                act.run();
                onClose();
              }}
            >
              <span>{act.label}</span>
              <span className="q-palette-hint">{act.hint}</span>
            </button>
          ))}
          {filteredItems.map((it) => (
            <button
              key={it.key}
              type="button"
              className="q-palette-item"
              onClick={() => {
                onSelectItem(it.key);
                onTabChange("library");
                onClose();
              }}
            >
              <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                Jump: {it.title}
              </span>
              <span className="q-palette-hint">{it.citekey || it.key}</span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
