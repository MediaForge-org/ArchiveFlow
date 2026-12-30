/**
 * Messages between extension and desktop app. Mirrors `command.rs` in
 * `crates/protocol`; both sides test against `fixtures/connection.json`.
 */
import type { ProtocolMessage } from "./envelope";
import { createMessage, isProtocolMessage } from "./envelope";
import type { ProtocolError } from "./error";
import { isProtocolError } from "./error";

/** Name under which the native host is registered in the browser. */
export const HOST_NAME = "com.archiveflow.companion";

export interface Hello {
  readonly extensionVersion: string;
  readonly sourceId: string;
  /** Protocol features of the extension, not capabilities of the source. */
  readonly capabilities: readonly string[];
}

export interface Welcome {
  readonly appVersion: string;
  readonly capabilities: readonly string[];
}

export type DesktopReply =
  | { readonly type: "welcome"; readonly payload: Welcome }
  | { readonly type: "heartbeat.ack"; readonly payload: null }
  | { readonly type: "error"; readonly payload: ProtocolError };

export const createHello = (hello: Hello): ProtocolMessage<"hello", Hello> =>
  createMessage("hello", hello);

export const createHeartbeat = (): ProtocolMessage<"heartbeat", null> =>
  createMessage("heartbeat", null);

function isWelcome(value: unknown): value is Welcome {
  return (
    typeof value === "object" &&
    value !== null &&
    "appVersion" in value &&
    typeof value.appVersion === "string" &&
    "capabilities" in value &&
    Array.isArray(value.capabilities) &&
    value.capabilities.every((capability) => typeof capability === "string")
  );
}

/** Returns `null` for anything the app is not supposed to send. */
export function parseDesktopReply(message: unknown): DesktopReply | null {
  if (!isProtocolMessage(message)) {
    return null;
  }
  const { type, payload } = message;
  if (type === "welcome" && isWelcome(payload)) {
    return { type, payload };
  }
  if (type === "heartbeat.ack" && payload === null) {
    return { type, payload };
  }
  if (type === "error" && isProtocolError(payload)) {
    return { type, payload };
  }
  return null;
}
