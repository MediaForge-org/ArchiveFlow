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
  extension-instagram/   MV3 browser companion for Instagram — source-specific, not core.
crates/
  core/                  Domain model (SourceAccount, ContentItem, ...) and SourceRegistry.
  source-sdk/            Versioned contract every source adapter implements.
  source-testkit/        Contract suite, reference adapter and fixture rules for adapter tests.
  media-model/           MediaReference, MediaAsset, PhysicalBlob, MediaCandidate.
  archive/               ArchiveFlow ids (`af_*`), typed per entity kind.
  database/              SQLite schema, migrations and repositories. The only place with SQL.
  search/                Search index contract with an in-memory reference implementation.
  companion/             Local connection between extensions and app: server, relay, browser setup.
  protocol/              Desktop side of the extension ↔ desktop protocol.
  task-engine/           Generic task/job DAG primitives. Download is just one task kind.
  settings/              Versioned settings: schema, defaults, validation, atomic storage.
  storage/               Content-addressed physical blob path resolution.
  media-probe/           Media technical-property probing contract.
  thumbnail/             Thumbnail sizing.
  diagnostics/           Local structured logs, redaction, rotation, error classes. No telemetry.
  hashing/               SHA-256 content hashing for blob identity and dedup.
packages/
  protocol/              TypeScript side of the protocol, used by the extensions.
sources/
  instagram/             Instagram source adapter (Source #1). Scaffold only, no account/media access yet.
tests/fixtures/          Synthetic answers of each source, used by tests instead of the network.
docs/                    Guardrails, decisions, work packages and UI mockups.
```

Nothing under `crates/` or `packages/` may depend on or branch on a specific
source. Source-specific logic lives exclusively in `sources/*` and
`apps/extension-*`. A test in `crates/core` rejects hardcoded source names in
the shared crates.

## Toolchain

- **Desktop, crates and sources**: Rust (Cargo workspace), egui/eframe,
  `rustfmt`, `clippy`, `cargo test`, `egui_kittest` for UI tests.
- **Browser companion**: TypeScript, React, Chromium Manifest V3, pnpm
  workspace, Vite, Vitest, Playwright, ESLint, Prettier.

Why the desktop app is native Rust is recorded in
[`docs/decisions/0001-native-rust-desktop-mit-egui.md`](docs/decisions/0001-native-rust-desktop-mit-egui.md).

## Getting started

Desktop app (needs only Rust):

```bash
cargo run -p af-desktop
cargo test --workspace
```

Instagram browser companion (needs Node and pnpm):

```bash
pnpm install
pnpm dev:extension-instagram   # rebuilds dist/development on every change
pnpm build                     # release build in dist/production
```

To connect the extension, build the native host next to the app with
`pnpm dev:desktop`, then choose "Browser einrichten" in the app's settings.
This writes one file into the configuration of each installed Chromium browser.

Load the folder below `apps/extension-instagram/dist/` as an unpacked
extension in Chromium. The browser tests load the release build, use
temporary profiles and never contact Instagram:

```bash
pnpm --filter @archiveflow/extension-instagram exec playwright install chromium
pnpm test:e2e
```

Run the format, lint, type and test checks for both sides:

```bash
pnpm check
```

## Release artifacts and CI

```bash
pnpm run package   # release builds of app, native host and extension in artifacts/
```

The script copies only named files, rejects anything that looks like a
credential and writes SHA-256 checksums. The Rust version is pinned in
`rust-toolchain.toml`, all dependencies in the lockfiles.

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
