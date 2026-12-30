import { describe, expect, it } from "vitest";

import { createManifest } from "../../manifest";

describe("manifest", () => {
  it("requests only the permissions the extension needs", () => {
    const manifest = createManifest("1.2.3", false);
    expect(manifest.permissions).toEqual(["alarms", "nativeMessaging", "storage"]);
    expect(manifest).not.toHaveProperty("host_permissions");
    expect(manifest.content_scripts[0]?.matches).toEqual(["https://www.instagram.com/*"]);
  });

  it("marks development builds", () => {
    expect(createManifest("1.2.3", true).name).toContain("(Dev)");
    expect(createManifest("1.2.3", false).name).not.toContain("(Dev)");
  });
});
