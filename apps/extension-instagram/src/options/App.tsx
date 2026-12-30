import { StatusPanel } from "../ui/StatusPanel";

export function App() {
  return (
    <main>
      <h1>ArchiveFlow für Instagram</h1>
      <StatusPanel />
      <p className="muted">
        Die Erweiterung merkt sich nur den Pfad der zuletzt geöffneten Instagram-Seite, und nur bis
        der Browser geschlossen wird. Sie speichert keine Zugangsdaten und lädt nichts herunter.
      </p>
    </main>
  );
}
