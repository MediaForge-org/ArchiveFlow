import { describe, expect, it } from "vitest";

import fixtures from "../../fixtures/connection.json";
import { createHeartbeat, createHello, parseDesktopReply } from "../connection";

describe("connection messages", () => {
  it("creates the commands the app expects", () => {
    expect([
      createHello({ extensionVersion: "0.1.0", sourceId: "dummy", capabilities: [] }),
      createHeartbeat(),
    ]).toEqual(fixtures.commands);
  });

  it("reads every reply of the app", () => {
    for (const { type, payload, ...envelope } of fixtures.replies) {
      expect(parseDesktopReply({ ...envelope, type, payload })).toEqual({ type, payload });
    }
  });

  it("rejects anything else", () => {
    for (const reply of fixtures.rejectedReplies) {
      expect(parseDesktopReply(reply), JSON.stringify(reply)).toBeNull();
    }
  });
});
