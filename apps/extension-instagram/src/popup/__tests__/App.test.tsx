import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "../App";

const sendMessage = vi.fn();
const openOptionsPage = vi.fn();

beforeEach(() => {
  sendMessage.mockReset();
  openOptionsPage.mockReset();
  vi.stubGlobal("chrome", { runtime: { sendMessage, openOptionsPage } });
});

function replyWithStatus(lastPage: { path: string } | null) {
  sendMessage.mockResolvedValue({
    ok: true,
    value: { version: "1.2.3", desktop: "disconnected", lastPage },
  });
}

describe("popup", () => {
  it("shows the status reported by the service worker", async () => {
    replyWithStatus({ path: "/someone/" });
    render(<App />);
    expect(screen.getByRole("status")).toHaveTextContent("Status wird geladen");
    expect(await screen.findByText("/someone/")).toBeInTheDocument();
    expect(screen.getByText("Nicht verbunden")).toBeInTheDocument();
    expect(screen.getByText("1.2.3")).toBeInTheDocument();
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
