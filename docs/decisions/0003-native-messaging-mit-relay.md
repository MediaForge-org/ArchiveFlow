# 0003 — Verbindung zur Extension über Native Messaging und Relay

- **Status:** angenommen
- **Datum:** 2026-12-30

## Kontext

Die Browser-Extension muss mit der laufenden Desktop-App sprechen, ohne Cloud und ohne dass andere Webseiten oder Programme mitreden können. Native Messaging startet pro Verbindung ein eigenes Programm. Die Desktop-App läuft dagegen schon und soll nicht vom Browser gestartet werden.

## Entscheidung

Der Browser startet `archiveflow-host`. Dieses kleine Programm reicht Nachrichten unverändert über einen lokalen Socket an die App weiter und kennt ihren Inhalt nicht.

Ein lokaler HTTP- oder WebSocket-Port wurde verworfen, weil ihn jede Webseite und jeder Benutzer des Rechners ansprechen könnte.

Schutz in drei Stufen:

1. Der Browser startet den Host nur für die festen Extension-IDs aus dem Host-Manifest.
2. Die App verlangt einen Zufallstoken. Er wechselt bei jedem Start und liegt in einem Ordner, den nur der aktuelle Benutzer lesen kann.
3. Die App nimmt nur Befehle aus `ExtensionCommand` an und beendet die Verbindung bei allem anderen.

Gegen Programme, die bereits unter demselben Benutzer laufen, schützt das nicht. Sie könnten den Token lesen.

## Folgen

- Die Extension-IDs folgen aus den öffentlichen Schlüsseln in `static/manifest.json` und `xtask/src/extension.rs`. Private Schlüssel gibt es nicht. Vergibt der Chrome Web Store eine andere ID, muss sie in `EXTENSION_IDS` ergänzt werden.
- Die App schreibt das Host-Manifest nur, wenn der Benutzer „Browser einrichten“ wählt.
- Unter Windows gehört die Registrierung in den Installer (P066), weil sie dort in der Registry steht.
- Alle 20 Sekunden geht ein Heartbeat an die App. Nach 60 Sekunden Stille beendet sie die Verbindung.
- Nach einem Abbruch verbindet sich die Extension beim nächsten Statusabruf oder spätestens nach einer Minute neu.
