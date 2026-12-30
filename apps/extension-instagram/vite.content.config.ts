import { resolve } from "node:path";

import { defineConfig } from "vite";

import { sharedBuildOptions } from "./vite.shared";

export default defineConfig(({ mode }) => ({
  build: {
    ...sharedBuildOptions(mode),
    lib: {
      entry: resolve(__dirname, "src/content/content.ts"),
      name: "archiveflowContent",
      formats: ["iife"],
      fileName: () => "content.js",
    },
  },
}));
