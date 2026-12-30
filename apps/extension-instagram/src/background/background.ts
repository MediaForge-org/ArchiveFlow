import { DesktopConnection } from "./desktopConnection";
import { createRouter } from "./router";

const RECONNECT_ALARM = "reconnect";

const desktop = new DesktopConnection();

// Listeners must be registered synchronously, so that Chrome can wake the
// service worker for them.
chrome.runtime.onMessage.addListener(createRouter(desktop));
chrome.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === RECONNECT_ALARM) {
    void desktop.ensureConnected();
  }
});

void chrome.alarms.create(RECONNECT_ALARM, { periodInMinutes: 1 });
void desktop.ensureConnected();
