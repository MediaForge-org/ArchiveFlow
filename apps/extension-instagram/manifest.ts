/**
 * Source of `manifest.json`. Permissions stay minimal: `storage` keeps the
 * status across service worker restarts, and the content script match is the
 * only access to web pages.
 */
export function createManifest(version: string, isDevelopment: boolean) {
  const name = "ArchiveFlow für Instagram";
  return {
    manifest_version: 3,
    name: isDevelopment ? `${name} (Dev)` : name,
    version,
    description: "Verbindet geöffnete Instagram-Seiten mit der ArchiveFlow-Desktop-App.",
    // First version with the Navigation API and `storage.session`.
    minimum_chrome_version: "102",
    action: { default_popup: "popup.html" },
    options_ui: { page: "options.html", open_in_tab: true },
    background: { service_worker: "background.js", type: "module" },
    content_scripts: [
      {
        matches: ["https://www.instagram.com/*"],
        js: ["content.js"],
        run_at: "document_idle",
      },
    ],
    permissions: ["storage"],
  };
}
