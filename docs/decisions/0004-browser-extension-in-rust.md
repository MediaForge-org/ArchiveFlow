# 0004 — Browser-Extension in Rust

- **Status:** angenommen
- **Datum:** 2026-12-30

## Kontext

Die Extension war in TypeScript mit React geschrieben. Das Protokoll zur Desktop-App gab es dadurch doppelt, und das Projekt brauchte neben Cargo auch Node, pnpm, Vite, Vitest, ESLint und Prettier. ArchiveFlow soll durchgehend in Rust entstehen.

## Entscheidung

Die Extension ist eine Rust-Crate und wird mit `wasm-bindgen` zu WebAssembly kompiliert. App und Extension nutzen dieselbe Crate `af-protocol`.

Browser starten Extensions nur über JavaScript. Deshalb bleiben zwei kleine Dateien in `static/`, die das Modul laden und Ereignisse weiterreichen. Sie enthalten keine Logik.

Ein Framework für die Oberfläche wurde verworfen. Popup und Statusseite sind statisches HTML, das Rust nur ausfüllt.

Build, Paketierung und Browsertests laufen über `cargo xtask`, ohne Node.

## Folgen

- Es gibt kein Content-Skript mehr. Den Seitenwechsel meldet der Browser über `tabs.onUpdated`, dafür braucht die Extension `host_permissions` für instagram.com. Der Zugriff bleibt auf dieselbe Seite beschränkt.
- Muss die Extension später Inhalte aus der Seite lesen, braucht es dafür wieder ein Skript in der Seite. Bevorzugt werden Abfragen aus dem Service Worker.
- Die Content Security Policy erlaubt `wasm-unsafe-eval`. Das betrifft nur WebAssembly, kein JavaScript aus Zeichenketten.
- `wasm-bindgen` und `wasm-bindgen-cli-support` müssen exakt dieselbe Version haben.
