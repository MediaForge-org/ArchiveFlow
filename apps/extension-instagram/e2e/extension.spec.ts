import { resolve } from "node:path";

import { type BrowserContext, chromium, expect, test } from "@playwright/test";

// Loads the release build into a real Chromium. Instagram is replaced by a
// local page. Name resolution is off, so a request that is not intercepted
// fails instead of reaching the real site.
const EXTENSION = resolve(import.meta.dirname, "../dist/production");

let context: BrowserContext;

test.beforeEach(async () => {
  context = await chromium.launchPersistentContext("", {
    channel: "chromium",
    args: [
      `--disable-extensions-except=${EXTENSION}`,
      `--load-extension=${EXTENSION}`,
      "--host-resolver-rules=MAP * ~NOTFOUND",
    ],
  });
  await context.route(/^https:\/\/www\.instagram\.com\//, (route) =>
    route.fulfill({ contentType: "text/html", body: "<title>Lokale Testseite</title>" }),
  );
});

test.afterEach(async () => {
  await context.close();
});

test("tracks page changes of the single page app", async () => {
  const worker = context.serviceWorkers()[0] ?? (await context.waitForEvent("serviceworker"));
  const extensionId = new URL(worker.url()).hostname;
  const errors: string[] = [];
  context.on("weberror", (error) => errors.push(error.error().message));

  const status = await context.newPage();
  const showsPath = async (path: string) => {
    await expect(async () => {
      await status.goto(`chrome-extension://${extensionId}/options.html`);
      await expect(status.getByText(path, { exact: true })).toBeVisible({ timeout: 1_000 });
    }).toPass();
  };

  const page = await context.newPage();
  await page.goto("https://www.instagram.com/someone/?token=secret");
  await expect(page).toHaveTitle("Lokale Testseite");
  await showsPath("/someone/");

  await page.evaluate(() => history.pushState(null, "", "/p/abc/"));
  await showsPath("/p/abc/");

  await page.goBack();
  await showsPath("/someone/");

  await expect(status.getByText("Nicht verbunden")).toBeVisible();
  expect(errors).toEqual([]);
});
