import { routeMessage } from "./router";

// Listeners must be registered synchronously, so that Chrome can wake the
// service worker for them.
chrome.runtime.onMessage.addListener(routeMessage);
