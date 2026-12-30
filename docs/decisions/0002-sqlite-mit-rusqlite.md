# 0002 — SQLite über rusqlite

- **Status:** angenommen
- **Datum:** 2026-12-30

## Kontext

P006 verlangt eine lokale, source-neutrale Datenbasis mit versionierten Migrationen. SQLite war durch den Produktkontext vorgegeben, offen war der Zugriff aus Rust.

## Entscheidung

`crates/database` nutzt rusqlite mit mitgeliefertem SQLite und `rusqlite_migration`. SQL steht nur in dieser Crate. Repositories geben Domänentypen zurück und liefern stabile Fehlerarten (`DatabaseError`).

Synchroner Zugriff passt zu den ebenfalls synchronen Source-Adaptern: Beides läuft in Workern, nie im UI-Thread. Eine async-Laufzeit wäre nur dafür nötig.

## Folgen

- Migrationen gehen nur vorwärts. Eine veröffentlichte Migration wird nie geändert, es folgt eine neue. Datenbanken einer neueren App-Version werden abgelehnt.
- rusqlite wird nur so weit aktualisiert, wie `rusqlite_migration` es unterstützt.
- Zeitstempel werden als Mikrosekunden gespeichert, feinere Anteile gehen verloren.
- Aufzählungen stehen unter ihrem serde-Namen in der Datenbank. Umbenennen erfordert eine Migration.
- Pfade werden relativ und mit `/` gespeichert, damit ein Archiv zwischen Betriebssystemen umziehen kann.
