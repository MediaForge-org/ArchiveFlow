import type { BuildOptions } from "vite";

/** Release and dev builds are kept apart and can be loaded side by side. */
export function sharedBuildOptions(mode: string): BuildOptions {
  const isDevelopment = mode === "development";
  return {
    outDir: `dist/${mode}`,
    // Both builds write to the same folder, see `bundle.js`.
    emptyOutDir: false,
    minify: !isDevelopment,
    sourcemap: isDevelopment,
  };
}
