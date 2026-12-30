import type { ExtensionStatus, VisitedPage } from "../messaging/messages";
import { isVisitedPage } from "../messaging/messages";

const LAST_PAGE_KEY = "lastPage";

// Chrome may stop the service worker at any time, so nothing is kept in
// memory. Session storage is cleared when the browser closes.

export async function saveLastPage(page: VisitedPage): Promise<void> {
  await chrome.storage.session.set({ [LAST_PAGE_KEY]: { path: page.path } });
}

export async function loadStatus(): Promise<ExtensionStatus> {
  const stored: unknown = (await chrome.storage.session.get(LAST_PAGE_KEY))[LAST_PAGE_KEY];
  return {
    version: chrome.runtime.getManifest().version,
    desktop: "disconnected",
    lastPage: isVisitedPage(stored) ? stored : null,
  };
}
