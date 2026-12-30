/**
 * Payload types crossing the extension boundary. Mirrors `dto.rs` in
 * `crates/protocol`; both sides test against `fixtures/dto.json`.
 */

/** A source as the extension sees it. */
export interface SourceSummary {
  readonly sourceId: string;
  readonly displayName: string;
  readonly capabilities: readonly string[];
}

/** Names one publication by the source's own ids. */
export interface ContentReference {
  readonly sourceId: string;
  readonly sourceContentId: string;
  /** `null` when the page does not reveal the account. */
  readonly sourceAccountId: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

export function isSourceSummary(value: unknown): value is SourceSummary {
  return (
    isRecord(value) &&
    typeof value.sourceId === "string" &&
    typeof value.displayName === "string" &&
    Array.isArray(value.capabilities) &&
    value.capabilities.every((capability) => typeof capability === "string")
  );
}

export function isContentReference(value: unknown): value is ContentReference {
  return (
    isRecord(value) &&
    typeof value.sourceId === "string" &&
    typeof value.sourceContentId === "string" &&
    (value.sourceAccountId === null || typeof value.sourceAccountId === "string")
  );
}
