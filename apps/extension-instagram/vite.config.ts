import { resolve } from "node:path";

import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

import { createManifest } from "./manifest";
import { version } from "./package.json";
import { sharedBuildOptions } from "./vite.shared";

function emitManifest(isDevelopment: boolean): Plugin {
  return {
    name: "archiveflow-manifest",
    generateBundle() {
      this.emitFile({
        type: "asset",
        fileName: "manifest.json",
        source: JSON.stringify(createManifest(version, isDevelopment), null, 2),
      });
    },
  };
}

// Popup, options page and service worker. The content script is built by
// vite.content.config.ts.
export default defineConfig(({ mode }) => ({
  plugins: [react(), emitManifest(mode === "development")],
  base: "./",
  build: {
    ...sharedBuildOptions(mode),
    rollupOptions: {
      input: {
        popup: resolve(__dirname, "popup.html"),
        options: resolve(__dirname, "options.html"),
        background: resolve(__dirname, "src/background/background.ts"),
      },
      output: { entryFileNames: "[name].js" },
    },
  },
}));
