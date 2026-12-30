import { describe, expect, it } from "vitest";
import fixtures from "../../fixtures/dto.json";
import { isContentReference, isSourceSummary } from "../dto";

describe.each([
  { name: "SourceSummary", guard: isSourceSummary, cases: fixtures.sourceSummary },
  { name: "ContentReference", guard: isContentReference, cases: fixtures.contentReference },
])("$name", ({ guard, cases }) => {
  it("accepts the shared wire format", () => {
    for (const wire of cases.valid) {
      expect(guard(wire)).toBe(true);
      expect(JSON.parse(JSON.stringify(wire))).toEqual(wire);
    }
  });

  it("rejects malformed payloads", () => {
    for (const wire of cases.invalid) {
      expect(guard(wire), JSON.stringify(wire)).toBe(false);
    }
  });
});
