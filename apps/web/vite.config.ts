import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import path from "node:path";

// GitHub Pages deploy: base must match the repo path.
const base = process.env.VITE_PAGES_BASE ?? "/avaflow/";

export default defineConfig({
  base,
  plugins: [react(), tailwindcss()],
  resolve: { alias: { "@": path.resolve(__dirname, "src") } },
  build: {
    target: "es2022",
    outDir: "dist",
    sourcemap: false,
    // single-threaded WASM build: no SharedArrayBuffer requirement →
    // GitHub Pages (no COOP/COEP headers) works out of the box.
  },
  worker: { format: "es" },
});
