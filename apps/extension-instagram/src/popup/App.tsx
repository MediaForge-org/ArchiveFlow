import { StatusPanel } from "../ui/StatusPanel";

export function App() {
  return (
    <main>
      <h1>ArchiveFlow für Instagram</h1>
      <StatusPanel />
      <button type="button" onClick={() => void chrome.runtime.openOptionsPage()}>
        Statusseite öffnen
      </button>
    </main>
  );
}
