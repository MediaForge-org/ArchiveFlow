import type { AnyRequest, MessageType, Reply } from "../messaging/messages";
import { parseRequest } from "../messaging/messages";
import type { DesktopConnection } from "./desktopConnection";
import { loadLastPage, saveLastPage } from "./lastPage";

type Desktop = Pick<DesktopConnection, "ensureConnected">;

async function handle(request: AnyRequest, desktop: Desktop): Promise<unknown> {
  switch (request.type) {
    case "page.changed":
      await saveLastPage(request.payload);
      return null;
    case "status.get":
      return {
        version: chrome.runtime.getManifest().version,
        desktop: await desktop.ensureConnected(),
        lastPage: await loadLastPage(),
      };
  }
}

/**
 * Creates the `chrome.runtime.onMessage` listener. Only known messages from
 * this extension itself are answered. The listener returns `true` to keep the
 * reply channel open.
 */
export function createRouter(desktop: Desktop) {
  return (
    message: unknown,
    sender: chrome.runtime.MessageSender,
    sendReply: (reply: Reply<MessageType>) => void,
  ): boolean => {
    if (sender.id !== chrome.runtime.id) {
      return false;
    }
    const request = parseRequest(message);
    if (!request) {
      sendReply({ ok: false, error: "Unbekannte oder ungültige Nachricht." });
      return false;
    }
    handle(request, desktop).then(
      (value) => sendReply({ ok: true, value } as Reply<MessageType>),
      (error: unknown) => {
        console.error("[archiveflow]", request.type, error);
        sendReply({ ok: false, error: "Interner Fehler im Service Worker." });
      },
    );
    return true;
  };
}
