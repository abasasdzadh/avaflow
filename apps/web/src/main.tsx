import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { initI18n, applyDocumentDir, applyTheme } from "@avaflow/ui";
import "./index.css";

initI18n();
applyDocumentDir(localStorage.getItem("avaflow-lang") ?? navigator.language);
applyTheme("dark", "azure");

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
