import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { test as base, type BrowserContext, chromium, expect, type Page } from "@playwright/test";

const EXTENSION = resolve(import.meta.dirname, "../dist/production");
/** Must match `EXTENSION_IDS` in apps/desktop. */
export const EXTENSION_ID = "edkaninpkkfelihjdnonkcnclgofijid";

interface Fixtures {
  /** Temporary folder that replaces the user's data folder. */
  readonly home: string;
  readonly profile: string;
  readonly context: BrowserContext;
}

/**
 * Loads the release build into a real Chromium with a temporary profile.
 * Instagram is replaced by a local page. Name resolution is off, so a request
 * that is not intercepted fails instead of reaching the real site.
 */
export const test = base.extend<Fixtures>({
  // eslint-disable-next-line no-empty-pattern
  home: async ({}, provide) => {
    const home = await mkdtemp(join(tmpdir(), "archiveflow-e2e-"));
    await provide(home);
    await rm(home, { recursive: true, force: true });
  },
  profile: async ({ home }, provide) => {
    const profile = join(home, "profile");
    await mkdir(profile);
    await provide(profile);
  },
  context: async ({ home, profile }, provide) => {
    const context = await chromium.launchPersistentContext(profile, {
      channel: "chromium",
      env: { ...process.env, XDG_DATA_HOME: home },
      args: [
        `--disable-extensions-except=${EXTENSION}`,
        `--load-extension=${EXTENSION}`,
        "--host-resolver-rules=MAP * ~NOTFOUND",
      ],
    });
    await context.route(/^https:\/\/www\.instagram\.com\//, (route) =>
      route.fulfill({ contentType: "text/html", body: "<title>Lokale Testseite</title>" }),
    );
    await provide(context);
    await context.close();
  },
});

/** Reloads the options page until it shows `text`. */
export async function expectStatus(page: Page, text: string | RegExp): Promise<void> {
  await expect(async () => {
    await page.goto(`chrome-extension://${EXTENSION_ID}/options.html`);
    await expect(page.getByText(text)).toBeVisible({ timeout: 1_000 });
  }).toPass({ timeout: 15_000 });
}

export { expect };
