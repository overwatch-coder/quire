import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { QuireApp } from "@quire/ui";

const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const serverUrl =
  import.meta.env.VITE_QUIRE_SERVER_URL ??
  (import.meta.env.DEV && !isTauri ? "" : "http://127.0.0.1:23120");

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <QuireApp serverUrl={serverUrl} />
  </StrictMode>
);
