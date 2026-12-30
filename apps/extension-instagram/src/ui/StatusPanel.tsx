import type { DesktopState } from "../messaging/messages";
import { useStatus } from "./useStatus";

function describe(desktop: DesktopState): string {
  switch (desktop.kind) {
    case "connecting":
      return "Verbinde …";
    case "connected":
      return `Verbunden (Version ${desktop.appVersion})`;
    case "app_not_running":
      return "Nicht gestartet. Öffne ArchiveFlow und aktualisiere den Status.";
    case "not_set_up":
      return "Nicht eingerichtet. Öffne in ArchiveFlow die Einstellungen und wähle „Browser einrichten“.";
    case "incompatible":
      return "Die Versionen passen nicht zusammen. Aktualisiere ArchiveFlow und die Erweiterung.";
    case "failed":
      return "Verbindung fehlgeschlagen. Starte ArchiveFlow neu und aktualisiere den Status.";
  }
}

export function StatusPanel() {
  const { state, reload } = useStatus();

  if (state.kind === "loading") {
    return <p role="status">Status wird geladen …</p>;
  }
  if (state.kind === "failed") {
    return (
      <>
        <p role="alert">{state.message}</p>
        <button type="button" onClick={reload}>
          Erneut versuchen
        </button>
      </>
    );
  }

  const { version, desktop, lastPage } = state.status;
  return (
    <>
      <dl>
        <dt>Desktop-App</dt>
        <dd>{describe(desktop)}</dd>
        <dt>Letzte Instagram-Seite</dt>
        <dd>{lastPage?.path ?? "Noch keine geöffnet"}</dd>
        <dt>Version</dt>
        <dd>{version}</dd>
      </dl>
      <button type="button" onClick={reload}>
        Status aktualisieren
      </button>
    </>
  );
}
