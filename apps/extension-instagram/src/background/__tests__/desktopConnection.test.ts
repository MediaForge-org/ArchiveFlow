import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { DesktopConnection } from "../desktopConnection";

type Listener = (message?: unknown) => void;

class FakePort {
  readonly sent: { type: string }[] = [];
  readonly disconnect = vi.fn();
  receive: Listener = () => undefined;
  drop: Listener = () => undefined;
  readonly onMessage = { addListener: (listener: Listener) => (this.receive = listener) };
  readonly onDisconnect = { addListener: (listener: Listener) => (this.drop = listener) };

  postMessage(message: { type: string }) {
    this.sent.push(message);
  }
}

const reply = (type: string, payload: unknown = null, version = 1) => ({ version, type, payload });
const welcome = reply("welcome", { appVersion: "2.0.0", capabilities: [] });
const connected = { kind: "connected", appVersion: "2.0.0" };

let ports: FakePort[];
let runtime: { lastError?: { message: string } };

beforeEach(() => {
  vi.useFakeTimers();
  ports = [];
  runtime = {};
  vi.stubGlobal("chrome", {
    runtime: Object.assign(runtime, {
      getManifest: () => ({ version: "1.2.3" }),
      connectNative: () => {
        const port = new FakePort();
        ports.push(port);
        return port;
      },
    }),
  });
});

afterEach(() => {
  vi.useRealTimers();
});

function open() {
  const connection = new DesktopConnection();
  const state = connection.ensureConnected();
  const port = ports[0]!;
  return { connection, state, port };
}

describe("DesktopConnection", () => {
  it("introduces itself and shares one connection", async () => {
    const { connection, state, port } = open();
    const second = connection.ensureConnected();
    port.receive(welcome);
    await expect(state).resolves.toEqual(connected);
    await expect(second).resolves.toEqual(connected);
    expect(ports).toHaveLength(1);
    expect(port.sent).toEqual([
      reply("hello", { extensionVersion: "1.2.3", sourceId: "instagram", capabilities: [] }),
    ]);
  });

  it.each([
    [reply("error", { code: "APP_UNAVAILABLE", message: "" }), "app_not_running"],
    [reply("error", { code: "UNSUPPORTED", message: "" }), "incompatible"],
    [reply("welcome", {}, 2), "incompatible"],
    [reply("error", { code: "UNAUTHORIZED", message: "" }), "failed"],
    [reply("nonsense"), "failed"],
  ])("closes the connection after %o", async (message, kind) => {
    const { state, port } = open();
    port.receive(message);
    await expect(state).resolves.toEqual({ kind });
    expect(port.disconnect).toHaveBeenCalled();
  });

  it("recognizes a missing native host", async () => {
    const { state, port } = open();
    runtime.lastError = { message: "Specified native messaging host not found." };
    port.drop();
    await expect(state).resolves.toEqual({ kind: "not_set_up" });
  });

  it("gives up when no answer comes", async () => {
    const { state } = open();
    vi.advanceTimersByTime(5_000);
    await expect(state).resolves.toEqual({ kind: "failed" });
  });

  it("stays connected while heartbeats are answered", async () => {
    const { connection, port } = open();
    port.receive(welcome);
    for (let count = 1; count <= 3; count++) {
      vi.advanceTimersByTime(20_000);
      expect(port.sent.filter(({ type }) => type === "heartbeat")).toHaveLength(count);
      port.receive(reply("heartbeat.ack"));
    }
    await expect(connection.ensureConnected()).resolves.toEqual(connected);
    expect(ports).toHaveLength(1);

    vi.advanceTimersByTime(25_000);
    expect(port.disconnect).toHaveBeenCalled();
  });

  it("reconnects after the app was restarted", async () => {
    const { connection, port } = open();
    port.receive(welcome);
    port.drop();
    const state = connection.ensureConnected();
    expect(ports).toHaveLength(2);
    // Late events of the old connection change nothing.
    port.drop();
    ports[1]!.receive(welcome);
    await expect(state).resolves.toEqual(connected);
  });
});
