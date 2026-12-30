import { useStatus } from "./useStatus";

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

  const { version, lastPage } = state.status;
  return (
    <dl>
      <dt>Desktop-App</dt>
      <dd>Nicht verbunden</dd>
      <dt>Letzte Instagram-Seite</dt>
      <dd>{lastPage?.path ?? "Noch keine geöffnet"}</dd>
      <dt>Version</dt>
      <dd>{version}</dd>
    </dl>
  );
}
