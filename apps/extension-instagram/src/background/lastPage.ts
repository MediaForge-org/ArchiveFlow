import type { VisitedPage } from "../messaging/messages";
import { isVisitedPage } from "../messaging/messages";

const LAST_PAGE_KEY = "lastPage";

// Chrome may stop the service worker at any time, so the page is not kept in
// memory. Session storage is cleared when the browser closes.

export async function saveLastPage(page: VisitedPage): Promise<void> {
  await chrome.storage.session.set({ [LAST_PAGE_KEY]: { path: page.path } });
}

export async function loadLastPage(): Promise<VisitedPage | null> {
  const stored: unknown = (await chrome.storage.session.get(LAST_PAGE_KEY))[LAST_PAGE_KEY];
  return isVisitedPage(stored) ? stored : null;
}
