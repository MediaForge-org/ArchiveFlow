import { createMessage, isProtocolMessage } from "@archiveflow/protocol";

/** The Instagram page a tab shows. Never contains query or fragment. */
export interface VisitedPage {
  readonly path: string;
}

/** State of the connection to the desktop app. */
export type DesktopState =
  | { readonly kind: "connecting" }
  | { readonly kind: "connected"; readonly appVersion: string }
  | { readonly kind: "app_not_running" }
  /** The browser does not know the native host. */
  | { readonly kind: "not_set_up" }
  | { readonly kind: "incompatible" }
  | { readonly kind: "failed" };

export interface ExtensionStatus {
  readonly version: string;
  readonly desktop: DesktopState;
  readonly lastPage: VisitedPage | null;
}

/** Every message inside the extension with its request and response type. */
export interface MessageMap {
  readonly "page.changed": { readonly request: VisitedPage; readonly response: null };
  readonly "status.get": { readonly request: null; readonly response: ExtensionStatus };
}

export type MessageType = keyof MessageMap;
export type Request<Type extends MessageType> = MessageMap[Type]["request"];
export type Response<Type extends MessageType> = MessageMap[Type]["response"];

export type Reply<Type extends MessageType> =
  | { readonly ok: true; readonly value: Response<Type> }
  | { readonly ok: false; readonly error: string };

export function isVisitedPage(value: unknown): value is VisitedPage {
  return (
    typeof value === "object" &&
    value !== null &&
    "path" in value &&
    typeof value.path === "string" &&
    /^\/[^?#]*$/.test(value.path)
  );
}

const REQUEST_GUARDS: {
  readonly [Type in MessageType]: (payload: unknown) => payload is Request<Type>;
} = {
  "page.changed": isVisitedPage,
  "status.get": (payload): payload is null => payload === null,
};

export type AnyRequest = {
  readonly [Type in MessageType]: { readonly type: Type; readonly payload: Request<Type> };
}[MessageType];

/** Returns the message if its type is known and its payload is valid. */
export function parseRequest(message: unknown): AnyRequest | null {
  if (!isProtocolMessage(message) || !Object.hasOwn(REQUEST_GUARDS, message.type)) {
    return null;
  }
  const type = message.type as MessageType;
  return REQUEST_GUARDS[type](message.payload)
    ? ({ type, payload: message.payload } as AnyRequest)
    : null;
}

/** Sends a request to the service worker and unwraps its reply. */
export async function sendRequest<Type extends MessageType>(
  type: Type,
  payload: Request<Type>,
): Promise<Response<Type>> {
  const reply = await chrome.runtime.sendMessage<unknown, Reply<Type> | undefined>(
    createMessage(type, payload),
  );
  if (!reply?.ok) {
    throw new Error(reply?.error ?? "Der Service Worker hat nicht geantwortet.");
  }
  return reply.value;
}
