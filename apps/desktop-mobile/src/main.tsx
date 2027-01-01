import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { initI18n, applyDocumentDir } from "@avaflow/ui";
import { useSettings } from "./stores/settings";
import "./index.css";

const lang = useSettings.getState().uiLanguage;
initI18n(lang);
applyDocumentDir(useSettings.getState().effectiveLanguage());
applyThemeSideEffects();

function applyThemeSideEffects() {
  // applyTheme imported lazily to keep this file lean
  import("@avaflow/ui").then(({ applyTheme }) => {
    const { theme, accent } = useSettings.getState();
    applyTheme(theme, accent);
  });
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
