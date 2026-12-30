import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { DesktopState } from "../../messaging/messages";
import { App } from "../App";

const sendMessage = vi.fn();
const openOptionsPage = vi.fn();

beforeEach(() => {
  sendMessage.mockReset();
  openOptionsPage.mockReset();
  vi.stubGlobal("chrome", { runtime: { sendMessage, openOptionsPage } });
});

function replyWithStatus(
  lastPage: { path: string } | null,
  desktop: DesktopState = { kind: "connected", appVersion: "2.0.0" },
) {
  sendMessage.mockResolvedValue({
    ok: true,
    value: { version: "1.2.3", desktop, lastPage },
  });
}

describe("popup", () => {
  it("shows the status reported by the service worker", async () => {
    replyWithStatus({ path: "/someone/" });
    render(<App />);
    expect(screen.getByRole("status")).toHaveTextContent("Status wird geladen");
    expect(await screen.findByText("/someone/")).toBeInTheDocument();
    expect(screen.getByText("Verbunden (Version 2.0.0)")).toBeInTheDocument();
    expect(screen.getByText("1.2.3")).toBeInTheDocument();
  });

  it.each([
    [{ kind: "app_not_running" }, /Nicht gestartet/],
    [{ kind: "not_set_up" }, /Nicht eingerichtet/],
    [{ kind: "incompatible" }, /Versionen passen nicht/],
    [{ kind: "failed" }, /fehlgeschlagen/],
  ] as const)("explains the state %o", async (desktop, text) => {
    replyWithStatus(null, desktop);
    render(<App />);
    expect(await screen.findByText(text)).toBeInTheDocument();
  });

  it("shows an error and recovers on retry", async () => {
    sendMessage.mockResolvedValueOnce({ ok: false, error: "kaputt" });
    render(<App />);
    expect(await screen.findByRole("alert")).toHaveTextContent("kaputt");

    replyWithStatus(null);
    fireEvent.click(screen.getByRole("button", { name: "Erneut versuchen" }));
    expect(await screen.findByText("Noch keine geöffnet")).toBeInTheDocument();
  });

  it("opens the options page", async () => {
    replyWithStatus(null);
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Statusseite öffnen" }));
    expect(openOptionsPage).toHaveBeenCalledOnce();
    await screen.findByText("Noch keine geöffnet");
  });
});
