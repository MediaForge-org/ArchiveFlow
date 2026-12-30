/**
 * Source of `manifest.json`. Permissions stay minimal: `storage` keeps the
 * status across service worker restarts, and the content script match is the
 * only access to web pages. `nativeMessaging` reaches the desktop app and
 * `alarms` retries the connection while the service worker sleeps.
 */

/**
 * Public keys that give each build a fixed extension id. The desktop app
 * accepts exactly these ids, see `EXTENSION_IDS` in apps/desktop.
 */
const PUBLIC_KEYS = {
  production:
    "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAnX9E0SZP/pEl5EqMv/tQXrsB2G8SMqJglQQN7EZ7YDDhmWesCzi4UJp7ieyWmh+ePAaXkXn6eaGnbNvqCKWRgLR+8/9Fn0TWpZTqFv7Jbf0g7n4l9jf4cbZfhlYDVYreMj9T8FHqQSynW9CPTxAkfdUCLUnlkhVR7iJxtJxyuZrUv8fvAQXKVDr2kmrEv66vP8lriV677lLOHOqow+HSwH2oORaronLjnom0FzGHgOsnAY/frzTgz7sr/kg660DBuOjf3rxy+WwWpcImPDXCxMdOQawu+X7Gax1y5n0ML5yxUTOYb3bQWC/JuQYBW2VIvM+PtFj9Z4/NFkDGyW9HuQIDAQAB",
  development:
    "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAubFjMrx1xkW9sF6ry9FyfL1zRO20+qH8zRZjfETfE1ATq0zhfhUWchEQ0Ajpq3U3NPvIA1NULlxCtdM9RDg80bjyZ03gYMcsWvnA4UkBzVevL4RN/vitmX9EBUdDURGgDcKswYKppK9lmzxIToVQy3x1iefIqmQeA0lD3RnSVa86+inp1rzynNH7WE0MUpiJ8LjQLikHnAPdaL1J2CKMHltg/usP7e584gIqIUvNN99+lKH/xD5ciNhL9mflplGZ6DH7dshYhNQVEQXoHskQt6681bE5uj7gCi9ChLGeQ1lk/4FEGeXbS8a08C3QwyArLynzeZTR/TeR2nbgSTr2kwIDAQAB",
};

export function createManifest(version: string, isDevelopment: boolean) {
  const name = "ArchiveFlow für Instagram";
  return {
    manifest_version: 3,
    name: isDevelopment ? `${name} (Dev)` : name,
    version,
    description: "Verbindet geöffnete Instagram-Seiten mit der ArchiveFlow-Desktop-App.",
    key: PUBLIC_KEYS[isDevelopment ? "development" : "production"],
    // From here on a native port keeps the service worker alive.
    minimum_chrome_version: "105",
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
    permissions: ["alarms", "nativeMessaging", "storage"],
  };
}
