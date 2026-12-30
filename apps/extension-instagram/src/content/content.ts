import { sendRequest } from "../messaging/messages";
import { type NavigationEvents, watchPath } from "./navigation";

const { navigation } = window as unknown as { readonly navigation: NavigationEvents };

const stop = watchPath(
  navigation,
  () => window.location.pathname,
  (path) => {
    // After an extension update this script lives on without a connection.
    if (!chrome.runtime?.id) {
      stop();
      return;
    }
    sendRequest("page.changed", { path }).catch((error: unknown) => {
      console.warn("[archiveflow] page change not reported", error);
    });
  },
);
