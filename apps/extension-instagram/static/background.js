// Loads the Rust code. Chrome wakes the service worker only for listeners that
// are registered right away, before the WebAssembly module is ready.
import init, * as extension from "./extension.js";

const ready = init();

chrome.runtime.onMessage.addListener((message, _sender, reply) => {
  ready.then(() => extension.answer(message)).then(reply);
  return true;
});
chrome.tabs.onUpdated.addListener((_tab, { url }) => {
  if (url) ready.then(() => extension.page_changed(url));
});
chrome.alarms.onAlarm.addListener(() => ready.then(extension.connect));
ready.then(extension.start);
