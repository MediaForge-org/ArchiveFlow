import {
  createHeartbeat,
  createHello,
  HOST_NAME,
  parseDesktopReply,
  type ProtocolErrorCode,
} from "@archiveflow/protocol";

import type { DesktopState } from "../messaging/messages";

const SOURCE_ID = "instagram";
/** The app closes connections that stay silent for 60 seconds. */
const HEARTBEAT_INTERVAL_MS = 20_000;
const REPLY_TIMEOUT_MS = 5_000;

function stateForError(code: ProtocolErrorCode): DesktopState {
  switch (code) {
    case "APP_UNAVAILABLE":
      return { kind: "app_not_running" };
    case "UNSUPPORTED":
      return { kind: "incompatible" };
    default:
      return { kind: "failed" };
  }
}

function isOtherVersion(message: unknown): boolean {
  return (
    typeof message === "object" && message !== null && "version" in message && message.version !== 1
  );
}

/**
 * Connection to the desktop app through the native host. While it is open,
 * the port keeps the service worker alive. After it closes, the worker may
 * stop, so retries are up to an alarm and to whoever asks for the state.
 */
export class DesktopConnection {
  #state: DesktopState = { kind: "connecting" };
  #port: chrome.runtime.Port | null = null;
  #replyTimeout: ReturnType<typeof setTimeout> | undefined;
  #heartbeat: ReturnType<typeof setInterval> | undefined;
  #waiting: ((state: DesktopState) => void)[] = [];

  /** Connects if necessary and resolves once the outcome is known. */
  ensureConnected(): Promise<DesktopState> {
    if (!this.#port) {
      this.#open();
    }
    if (this.#state.kind !== "connecting") {
      return Promise.resolve(this.#state);
    }
    return new Promise((resolve) => this.#waiting.push(resolve));
  }

  #open(): void {
    this.#state = { kind: "connecting" };
    const port = chrome.runtime.connectNative(HOST_NAME);
    this.#port = port;
    port.onMessage.addListener((message: unknown) => {
      if (port === this.#port) {
        this.#receive(message);
      }
    });
    port.onDisconnect.addListener(() => {
      // Reading the error also marks it as handled.
      const reason = chrome.runtime.lastError?.message ?? "";
      if (port === this.#port) {
        this.#close(this.#stateAfterDisconnect(reason));
      }
    });
    const { version } = chrome.runtime.getManifest();
    this.#request(
      createHello({ extensionVersion: version, sourceId: SOURCE_ID, capabilities: [] }),
    );
  }

  #request(message: unknown): void {
    clearTimeout(this.#replyTimeout);
    this.#replyTimeout = setTimeout(() => this.#close({ kind: "failed" }), REPLY_TIMEOUT_MS);
    this.#port?.postMessage(message);
  }

  #receive(message: unknown): void {
    clearTimeout(this.#replyTimeout);
    const reply = parseDesktopReply(message);
    if (!reply) {
      this.#close({ kind: isOtherVersion(message) ? "incompatible" : "failed" });
      return;
    }
    switch (reply.type) {
      case "welcome":
        this.#settle({ kind: "connected", appVersion: reply.payload.appVersion });
        clearInterval(this.#heartbeat);
        this.#heartbeat = setInterval(
          () => this.#request(createHeartbeat()),
          HEARTBEAT_INTERVAL_MS,
        );
        break;
      case "heartbeat.ack":
        break;
      case "error":
        this.#close(stateForError(reply.payload.code));
        break;
    }
  }

  #stateAfterDisconnect(reason: string): DesktopState {
    // Chrome offers no error codes, only these English messages.
    if (/not found|forbidden/i.test(reason)) {
      return { kind: "not_set_up" };
    }
    return { kind: this.#state.kind === "connected" ? "app_not_running" : "failed" };
  }

  #close(state: DesktopState): void {
    clearTimeout(this.#replyTimeout);
    clearInterval(this.#heartbeat);
    const port = this.#port;
    this.#port = null;
    port?.disconnect();
    this.#settle(state);
  }

  #settle(state: DesktopState): void {
    this.#state = state;
    for (const resolve of this.#waiting.splice(0)) {
      resolve(state);
    }
  }
}
