-- Internal af_* ids are primary keys. Ids of a source are only unique within
-- that source. Timestamps are microseconds since the Unix epoch.

CREATE TABLE sources (
    id                  TEXT PRIMARY KEY,
    display_name        TEXT NOT NULL,
    adapter_api_version TEXT NOT NULL,
    adapter_version     TEXT NOT NULL,
    capabilities        TEXT NOT NULL CHECK (json_valid(capabilities))
) STRICT;

CREATE TABLE source_accounts (
    id          TEXT PRIMARY KEY,
    source_id   TEXT NOT NULL REFERENCES sources (id),
    external_id TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    UNIQUE (source_id, external_id),
    -- Target of the composite foreign key in content_items.
    UNIQUE (id, source_id)
) STRICT;

CREATE TABLE source_account_usernames (
    source_account_id TEXT NOT NULL REFERENCES source_accounts (id) ON DELETE CASCADE,
    observed_at       INTEGER NOT NULL,
    username          TEXT NOT NULL,
    PRIMARY KEY (source_account_id, observed_at, username)
) STRICT, WITHOUT ROWID;

CREATE TABLE archive_identities (
    id         TEXT PRIMARY KEY,
    label      TEXT NOT NULL,
    created_at INTEGER NOT NULL
) STRICT;

CREATE TABLE identity_links (
    archive_identity_id TEXT NOT NULL REFERENCES archive_identities (id) ON DELETE CASCADE,
    source_account_id   TEXT NOT NULL REFERENCES source_accounts (id) ON DELETE CASCADE,
    PRIMARY KEY (archive_identity_id, source_account_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX identity_links_by_account ON identity_links (source_account_id);

CREATE TABLE content_items (
    id                TEXT PRIMARY KEY,
    source_account_id TEXT NOT NULL,
    -- Repeated from the account, so that the source's id can be unique here.
    source_id         TEXT NOT NULL,
    external_id       TEXT NOT NULL,
    kind              TEXT NOT NULL,
    status            TEXT NOT NULL,
    published_at      INTEGER NOT NULL,
    discovered_at     INTEGER NOT NULL,
    -- NULL while the search index has not seen the current state.
    search_indexed_at INTEGER,
    UNIQUE (source_id, external_id),
    FOREIGN KEY (source_account_id, source_id) REFERENCES source_accounts (id, source_id)
) STRICT;
CREATE INDEX content_items_by_account ON content_items (source_account_id, published_at DESC, id DESC);
CREATE INDEX content_items_by_date ON content_items (published_at DESC, id DESC);
CREATE INDEX content_items_by_kind ON content_items (kind, published_at DESC, id DESC);
CREATE INDEX content_items_to_index ON content_items (id) WHERE search_indexed_at IS NULL;

CREATE TABLE physical_blobs (
    id           TEXT PRIMARY KEY,
    content_hash TEXT NOT NULL UNIQUE,
    size_bytes   INTEGER NOT NULL CHECK (size_bytes >= 0),
    created_at   INTEGER NOT NULL
) STRICT;

CREATE TABLE blob_locations (
    storage_root     TEXT NOT NULL,
    relative_path    TEXT NOT NULL,
    physical_blob_id TEXT NOT NULL REFERENCES physical_blobs (id),
    status           TEXT NOT NULL,
    last_verified_at INTEGER,
    PRIMARY KEY (storage_root, relative_path)
) STRICT, WITHOUT ROWID;
CREATE INDEX blob_locations_by_blob ON blob_locations (physical_blob_id);

CREATE TABLE media_assets (
    id               TEXT PRIMARY KEY,
    kind             TEXT NOT NULL,
    width_px         INTEGER,
    height_px        INTEGER,
    duration_ms      INTEGER,
    -- NULL while the medium has only been discovered.
    physical_blob_id TEXT REFERENCES physical_blobs (id),
    created_at       INTEGER NOT NULL
) STRICT;
CREATE INDEX media_assets_by_blob ON media_assets (physical_blob_id);

CREATE TABLE media_references (
    id              TEXT PRIMARY KEY,
    content_item_id TEXT NOT NULL REFERENCES content_items (id),
    media_asset_id  TEXT NOT NULL REFERENCES media_assets (id),
    external_id     TEXT,
    role            TEXT NOT NULL,
    position        INTEGER NOT NULL CHECK (position >= 0),
    UNIQUE (content_item_id, position)
) STRICT;
CREATE INDEX media_references_by_asset ON media_references (media_asset_id);

CREATE TABLE provenance (
    media_reference_id  TEXT PRIMARY KEY REFERENCES media_references (id),
    source_id           TEXT NOT NULL REFERENCES sources (id),
    account_external_id TEXT NOT NULL,
    content_external_id TEXT NOT NULL,
    media_external_id   TEXT,
    adapter_version     TEXT NOT NULL,
    published_at        INTEGER NOT NULL,
    discovered_at       INTEGER NOT NULL,
    downloaded_at       INTEGER,
    candidate           TEXT CHECK (json_valid(candidate)),
    physical_blob_id    TEXT REFERENCES physical_blobs (id),
    content_hash        TEXT,
    -- A download is recorded completely or not at all.
    CHECK (
        (downloaded_at IS NULL) = (candidate IS NULL)
        AND (downloaded_at IS NULL) = (physical_blob_id IS NULL)
        AND (downloaded_at IS NULL) = (content_hash IS NULL)
    )
) STRICT;
CREATE INDEX provenance_by_content ON provenance (source_id, content_external_id);
CREATE INDEX provenance_by_blob ON provenance (physical_blob_id);

CREATE TABLE metadata_core (
    content_item_id TEXT PRIMARY KEY REFERENCES content_items (id) ON DELETE CASCADE,
    caption         TEXT,
    language        TEXT
) STRICT;

CREATE TABLE metadata_source (
    content_item_id   TEXT PRIMARY KEY REFERENCES content_items (id) ON DELETE CASCADE,
    namespace         TEXT NOT NULL REFERENCES sources (id),
    fields            TEXT NOT NULL CHECK (json_valid(fields)),
    -- Reference to a raw payload file, never the payload itself.
    raw_relative_path TEXT,
    raw_content_hash  TEXT,
    raw_size_bytes    INTEGER,
    CHECK (
        (raw_relative_path IS NULL) = (raw_content_hash IS NULL)
        AND (raw_relative_path IS NULL) = (raw_size_bytes IS NULL)
    )
) STRICT;

CREATE TABLE metadata_user (
    content_item_id TEXT PRIMARY KEY REFERENCES content_items (id) ON DELETE CASCADE,
    rating          INTEGER CHECK (rating BETWEEN 1 AND 5),
    favorite        INTEGER NOT NULL CHECK (favorite IN (0, 1)),
    note            TEXT
) STRICT;

CREATE TABLE metadata_user_tags (
    content_item_id TEXT NOT NULL REFERENCES content_items (id) ON DELETE CASCADE,
    tag             TEXT NOT NULL,
    PRIMARY KEY (content_item_id, tag)
) STRICT, WITHOUT ROWID;
CREATE INDEX metadata_user_tags_by_tag ON metadata_user_tags (tag);

-- Links entities of any kind, therefore without foreign keys.
CREATE TABLE relationships (
    id         TEXT PRIMARY KEY,
    kind       TEXT NOT NULL,
    from_id    TEXT NOT NULL,
    to_id      TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE (from_id, to_id, kind)
) STRICT;
CREATE INDEX relationships_by_target ON relationships (to_id);

CREATE TABLE tasks (
    -- Insertion order, which is also the default processing order.
    sequence INTEGER PRIMARY KEY,
    id       TEXT NOT NULL UNIQUE,
    kind     TEXT NOT NULL,
    status   TEXT NOT NULL
) STRICT;
CREATE INDEX tasks_by_status ON tasks (status);

CREATE TABLE task_dependencies (
    task_id    TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    depends_on TEXT NOT NULL REFERENCES tasks (id),
    PRIMARY KEY (task_id, depends_on)
) STRICT, WITHOUT ROWID;
CREATE INDEX task_dependencies_by_upstream ON task_dependencies (depends_on);

CREATE TABLE sync_runs (
    id                   TEXT PRIMARY KEY,
    source_account_id    TEXT NOT NULL REFERENCES source_accounts (id),
    status               TEXT NOT NULL,
    started_at           INTEGER NOT NULL,
    finished_at          INTEGER,
    new_count            INTEGER NOT NULL,
    changed_count        INTEGER NOT NULL,
    missing_remote_count INTEGER NOT NULL
) STRICT;
CREATE INDEX sync_runs_by_account ON sync_runs (source_account_id, started_at DESC);

CREATE TABLE audit_events (
    id          INTEGER PRIMARY KEY,
    occurred_at INTEGER NOT NULL,
    action      TEXT NOT NULL,
    entity_id   TEXT,
    detail      TEXT NOT NULL CHECK (json_valid(detail))
) STRICT;
CREATE INDEX audit_events_by_entity ON audit_events (entity_id, id DESC);
