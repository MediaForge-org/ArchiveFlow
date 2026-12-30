import { expect, expectStatus, test } from "./browser";

test("tracks page changes of the single page app", async ({ context }) => {
  const errors: string[] = [];
  context.on("weberror", (error) => errors.push(error.error().message));
  const status = await context.newPage();
  const page = await context.newPage();

  await page.goto("https://www.instagram.com/someone/?token=secret");
  await expect(page).toHaveTitle("Lokale Testseite");
  await expectStatus(status, /^\/someone\/$/);

  await page.evaluate(() => history.pushState(null, "", "/p/abc/"));
  await expectStatus(status, /^\/p\/abc\/$/);

  await page.goBack();
  await expectStatus(status, /^\/someone\/$/);

  await expectStatus(status, /Nicht eingerichtet/);
  expect(errors).toEqual([]);
});
