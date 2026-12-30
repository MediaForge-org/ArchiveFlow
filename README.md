# ArchiveFlow

ArchiveFlow is a **local-first, source-neutral social media archive manager**.
**Instagram is Source #1 — the first fully implemented platform — but it is
not the architecture of the product.** TikTok, X, Reddit, YouTube, Threads
and further sources are meant to be added later as versioned source
adapters, without rewriting the Task Engine, Archive/Database, Library/
Explorer, Search, Storage, Backup or shared UI.

Every architectural decision in this repository is bound by
[`docs/ARCHITECTURE_GUARDRAILS.md`](docs/ARCHITECTURE_GUARDRAILS.md). Read it
before touching anything under `crates/` — it is the review criterion for
whether a change belongs in the core or in a source adapter.

## Repository layout

```text
apps/
  desktop/               Native Rust desktop app (egui/eframe) — the main product.
  native-host/           Small program the browser starts to reach the desktop app.
  extension-instagram/   MV3 browser companion for Instagram, compiled to WebAssembly.
crates/
  core/                  Domain model (SourceAccount, ContentItem, ...) and SourceRegistry.
  source-sdk/            Versioned contract every source adapter implements.
  source-testkit/        Contract suite, reference adapter and fixture rules for adapter tests.
  media-model/           MediaReference, MediaAsset, PhysicalBlob, MediaCandidate.
  archive/               ArchiveFlow ids (`af_*`), typed per entity kind.
  database/              SQLite schema, migrations and repositories. The only place with SQL.
  search/                Search index contract with an in-memory reference implementation.
  companion/             Local connection between extensions and app: server, relay, browser setup.
  protocol/              Extension ↔ desktop protocol, used by both sides.
  task-engine/           Generic task/job DAG primitives. Download is just one task kind.
  settings/              Versioned settings: schema, defaults, validation, atomic storage.
  storage/               Content-addressed physical blob path resolution.
  media-probe/           Media technical-property probing contract.
  thumbnail/             Thumbnail sizing.
  diagnostics/           Local structured logs, redaction, rotation, error classes. No telemetry.
  hashing/               SHA-256 content hashing for blob identity and dedup.
sources/
  instagram/             Instagram source adapter (Source #1). Scaffold only, no account/media access yet.
xtask/                   Development tasks: extension build, browser tests, packaging.
tests/browser/           Tests of the extension in a real Chromium.
tests/fixtures/          Synthetic answers of each source, used by tests instead of the network.
docs/                    Guardrails, decisions, work packages and UI mockups.
```

Nothing under `crates/` may depend on or branch on a specific
source. Source-specific logic lives exclusively in `sources/*` and
`apps/extension-*`. A test in `crates/core` rejects hardcoded source names in
the shared crates.

## Toolchain

Everything is Rust in one Cargo workspace: egui/eframe for the desktop app,
`wasm-bindgen` for the browser extension. The only JavaScript are two small
files that load the extension, because browsers cannot start WebAssembly
themselves. `rustup` installs the pinned compiler with its WebAssembly target.

The reasons are recorded in
[`docs/decisions/`](docs/decisions/0001-native-rust-desktop-mit-egui.md).

## Getting started

```bash
cargo xtask app         # desktop app with the native host next to it
cargo xtask extension   # extension for development in dist/development
```

Load the folder below `apps/extension-instagram/dist/` as an unpacked
extension in Chromium. Then choose "Browser einrichten" in the app's settings.
This writes one file into the configuration of each installed Chromium browser.

All checks and tests:

```bash
cargo xtask check
```

The browser tests load the release build of the extension, use temporary
profiles and never contact Instagram. They need Chromium or Chrome for Testing,
because regular Chrome ignores extensions given on the command line:

```bash
CHROMIUM=/path/to/chromium cargo xtask browser-tests
```

## Release artifacts and CI

```bash
cargo xtask package   # release builds of app, native host and extension in artifacts/
```

The task copies only named files, rejects anything that looks like a
credential and writes SHA-256 checksums. The Rust version is pinned in
`rust-toolchain.toml`, all dependencies in `Cargo.lock`.

The CI runs all checks, the browser tests and the packaging for every pull
request, and `main` accepts only pull requests that passed. The artifacts of a
run can be downloaded for 14 days. They are Linux builds without an installer.

## Contributing a new source

1. Create the crate `sources/<name>/`, depending only on `af-source-sdk` and
   `af-media-model` — never on another source. `af-core` is allowed as a
   dev-dependency for registry tests, `af-source-testkit` for the contract.
2. Implement the `SourceAdapter` trait and declare an honest
   `capabilities()` set.
3. Put synthetic answers into `tests/fixtures/<name>/` and run
   `af_source_testkit::contract::verify` against them.
4. Register the adapter with `af_core::SourceRegistry` in the desktop app's
   wiring. No change under `crates/` should be required.
5. Ask the guardrail review question: _"Would this code work unchanged if a
   second source adapter were registered tomorrow?"_
