# 0001 — Native Rust-Desktop-App mit egui

- **Status:** angenommen
- **Datum:** 2026-12-30

## Kontext

Das Grundgerüst aus P001 nutzte Tauri 2 mit React. Domänenmodell, Source SDK, Suche und Instagram-Adapter lagen in TypeScript, Task Engine, Storage und Hashing in Rust. Dadurch mussten Modelle doppelt gepflegt und über eine IPC-Grenze serialisiert werden.

## Entscheidung

Die Desktop-App ist eine native Rust-Anwendung mit egui/eframe. Alle gemeinsamen Bausteine und Source-Adapter sind Rust-Crates. TypeScript blieb zunächst für die Browser-Extensions, bis [0004](0004-browser-extension-in-rust.md) auch das ablöste.

Verglichen wurden Slint und egui anhand desselben Library-Screens mit 10.000 Testeinträgen. Aussehen, Programmgröße, Buildzeit und Speicherbedarf lagen nahezu gleichauf. Für egui sprach die MIT/Apache-Lizenz ohne Auflagen für proprietäre Apps.

## Folgen

- Eine Sprache und ein Datenmodell in der Desktop-App; WebView und Tauri-Systempakete entfallen.
- Adapter-Methoden sind synchron und dürfen blockieren. Sie werden aus Workern aufgerufen, nie aus dem UI-Thread.
- Icons kommen aus der Phosphor-Schrift (`egui-phosphor`), weil egui keine vollständige Icon-Schrift mitliefert.
- egui zeichnet im Immediate Mode. Aufwendigere Komponenten wie Medienkarten werden selbst gezeichnet, große Listen müssen virtualisiert werden (`ScrollArea::show_rows`).
- Videowiedergabe ist in egui nicht enthalten und wird im Viewer-Paket (P042) gesondert entschieden.
- App-Icon und Installer-Pakete fehlen noch und gehören zu P066.
