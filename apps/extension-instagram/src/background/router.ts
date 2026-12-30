import type { AnyRequest, Reply, MessageType } from "../messaging/messages";
import { parseRequest } from "../messaging/messages";
import { loadStatus, saveLastPage } from "./status";

async function handle(request: AnyRequest): Promise<unknown> {
  switch (request.type) {
    case "page.changed":
      await saveLastPage(request.payload);
      return null;
    case "status.get":
      return loadStatus();
  }
}

/**
 * `chrome.runtime.onMessage` listener. Only known messages from this extension
 * itself are answered. Returns `true` to keep the reply channel open.
 */
export function routeMessage(
  message: unknown,
  sender: chrome.runtime.MessageSender,
  sendReply: (reply: Reply<MessageType>) => void,
): boolean {
  if (sender.id !== chrome.runtime.id) {
    return false;
  }
  const request = parseRequest(message);
  if (!request) {
    sendReply({ ok: false, error: "Unbekannte oder ungültige Nachricht." });
    return false;
  }
  handle(request).then(
    (value) => sendReply({ ok: true, value } as Reply<MessageType>),
    (error: unknown) => {
      console.error("[archiveflow]", request.type, error);
      sendReply({ ok: false, error: "Interner Fehler im Service Worker." });
    },
  );
  return true;
}
