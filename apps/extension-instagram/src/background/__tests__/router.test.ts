import { createMessage } from "@archiveflow/protocol";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { DesktopState } from "../../messaging/messages";
import { createRouter } from "../router";

const OWN_ID = "own-extension";
const CONNECTED: DesktopState = { kind: "connected", appVersion: "2.0.0" };
const routeMessage = createRouter({ ensureConnected: () => Promise.resolve(CONNECTED) });
let stored: Record<string, unknown>;

beforeEach(() => {
  stored = {};
  vi.stubGlobal("chrome", {
    runtime: { id: OWN_ID, getManifest: () => ({ version: "1.2.3" }) },
    storage: {
      session: {
        get: async (key: string) => ({ [key]: stored[key] }),
        set: async (items: Record<string, unknown>) => void Object.assign(stored, items),
      },
    },
  });
});

function route(message: unknown, senderId = OWN_ID) {
  return new Promise((resolve) => {
    if (!routeMessage(message, { id: senderId }, resolve)) {
      // An invalid message is answered synchronously, a foreign one never.
      resolve("ignored");
    }
  });
}

describe("router", () => {
  it("keeps the last page in session storage and reports it", async () => {
    await expect(route(createMessage("page.changed", { path: "/someone/" }))).resolves.toEqual({
      ok: true,
      value: null,
    });
    await expect(route(createMessage("status.get", null))).resolves.toEqual({
      ok: true,
      value: { version: "1.2.3", desktop: CONNECTED, lastPage: { path: "/someone/" } },
    });
  });

  it("ignores messages from other extensions", async () => {
    await expect(route(createMessage("status.get", null), "other")).resolves.toBe("ignored");
  });

  it.each([
    ["no envelope", { type: "status.get", payload: null }],
    ["unknown type", createMessage("shell.run", null)],
    ["inherited property as type", createMessage("toString", null)],
    ["wrong payload", createMessage("page.changed", { path: 1 })],
    ["path with a query", createMessage("page.changed", { path: "/?token=secret" })],
  ])("rejects a message with %s", async (_name, message) => {
    await expect(route(message)).resolves.toMatchObject({ ok: false });
    expect(stored).toEqual({});
  });

  it("reports a storage failure without its details", async () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    vi.spyOn(chrome.storage.session, "get").mockImplementation(() =>
      Promise.reject(new Error("disk detail")),
    );
    await expect(route(createMessage("status.get", null))).resolves.toEqual({
      ok: false,
      error: "Interner Fehler im Service Worker.",
    });
  });
});
