const PROTOCOL_ERROR_CODES = [
  /** The desktop app is not running. */
  "APP_UNAVAILABLE",
  "INTERNAL",
  "TIMEOUT",
  "UNAUTHORIZED",
  "UNSUPPORTED",
  "VALIDATION",
] as const;

export type ProtocolErrorCode = (typeof PROTOCOL_ERROR_CODES)[number];

/**
 * Stable error DTO crossing the IPC boundary. Mirrors `ProtocolError` in
 * `crates/protocol`, so neither side ever has to parse message text to branch
 * on the kind of failure.
 */
export interface ProtocolError {
  readonly code: ProtocolErrorCode;
  readonly message: string;
}

export function isProtocolError(value: unknown): value is ProtocolError {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    PROTOCOL_ERROR_CODES.some((code) => code === value.code) &&
    "message" in value &&
    typeof value.message === "string"
  );
}
