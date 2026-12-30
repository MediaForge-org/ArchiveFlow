//! Stores two unrelated sources side by side, so that anything tied to one
//! source fails here.

use std::collections::BTreeSet;
use std::path::Path;

use af_archive::{
    ArchiveFlowId, ArchiveIdentityId, ContentItemId, MediaAssetId, MediaReferenceId,
    PhysicalBlobId, RelationshipId, SourceAccountId, SourceId, SyncRunId, TaskJobId,
};
use af_core::{
    ArchiveIdentity, ContentItem, ContentItemStatus, DownloadProvenance, Provenance, Rating,
    RawPayloadRef, Relationship, RelationshipKind, SourceAccount, SourceDescriptor, SourceMetadata,
    SyncRun, SyncRunStatus, UserMetadata, UsernameHistoryEntry,
};
use af_database::{AuditEvent, ContentCursor, Database, DatabaseError};
use af_media_model::{
    ArchiveLocation, ContentKind, LocationStatus, MediaAsset, MediaCandidate, MediaKind,
    MediaReference, MediaReferenceRole, MediaSequence, PhysicalBlob,
};
use af_source_sdk::{CoreMetadata, SourceAdapter};
use af_source_testkit::DummyAdapter;
use af_task_engine::{TaskDependency, TaskJob, TaskKind, TaskStatus};
use jiff::Timestamp;
use serde_json::json;

const SOURCES: [&str; 2] = ["dummy-one", "dummy-two"];
const NOW: Timestamp = Timestamp::UNIX_EPOCH;

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).unwrap()
}

fn source_id(source: &str) -> SourceId {
    SourceId::new(source).unwrap()
}

fn account(source: &str) -> SourceAccount {
    SourceAccount {
        id: SourceAccountId::new(source).unwrap(),
        source_id: source_id(source),
        source_account_id: "42".to_string(),
        username_history: vec![UsernameHistoryEntry {
            username: "someone".to_string(),
            observed_at: NOW,
        }],
        created_at: NOW,
    }
}

fn item(source: &str, suffix: &str, published_at: Timestamp) -> ContentItem {
    ContentItem {
        id: ContentItemId::new(&format!("{source}-{suffix}")).unwrap(),
        source_account_id: account(source).id,
        source_content_id: suffix.to_string(),
        kind: ContentKind::Gallery,
        status: ContentItemStatus::Available,
        published_at,
        discovered_at: NOW,
    }
}

fn blob() -> PhysicalBlob {
    PhysicalBlob {
        id: PhysicalBlobId::new("b1").unwrap(),
        content_hash: "ab".repeat(32),
        size_bytes: 1_234,
        created_at: NOW,
    }
}

fn asset(suffix: &str, kind: MediaKind) -> MediaAsset {
    MediaAsset {
        id: MediaAssetId::new(suffix).unwrap(),
        kind,
        width_px: Some(1080),
        height_px: None,
        duration_ms: Some(5_000),
        physical_blob_id: None,
        created_at: NOW,
    }
}

fn reference(item: &ContentItem, asset: &MediaAsset, order: u32) -> MediaReference {
    MediaReference {
        id: MediaReferenceId::new(&format!("{}-{order}", item.id.as_str().replace('_', "-")))
            .unwrap(),
        content_item_id: item.id.clone(),
        media_asset_id: asset.id.clone(),
        source_media_id: Some(format!("m{order}")),
        role: MediaReferenceRole::Primary,
        order,
    }
}

/// Both sources with one account and one item each. All ids given by the
/// sources are identical.
fn database() -> Database {
    let mut database = Database::open_in_memory().unwrap();
    fill(&mut database);
    database
}

fn fill(database: &mut Database) {
    database
        .write(|db| {
            for source in SOURCES {
                let adapter = DummyAdapter::new(source);
                db.sources()
                    .save(&SourceDescriptor::from(&adapter as &dyn SourceAdapter))?;
                db.sources().insert_account(&account(source))?;
                db.content().insert(&item(source, "c1", NOW))?;
            }
            Ok::<_, DatabaseError>(())
        })
        .unwrap();
}

#[test]
fn equal_external_ids_of_two_sources_do_not_collide() {
    let database = database();
    let db = database.read();
    assert_eq!(db.sources().list().unwrap().len(), 2);
    for source in SOURCES {
        let id = source_id(source);
        assert_eq!(
            db.sources().account_by_external_id(&id, "42").unwrap(),
            Some(account(source))
        );
        assert_eq!(
            db.content().by_external_id(&id, "c1").unwrap(),
            Some(item(source, "c1", NOW))
        );
    }
}

#[test]
fn the_same_external_id_twice_in_one_source_is_a_conflict() {
    let database = database();
    let db = database.read();
    let duplicate = ContentItem {
        id: ContentItemId::new("other").unwrap(),
        ..item(SOURCES[0], "c1", NOW)
    };
    assert!(matches!(
        db.content().insert(&duplicate),
        Err(DatabaseError::Conflict(_))
    ));
}

#[test]
fn usernames_change_without_changing_the_account() {
    let database = database();
    let sources = database.read().sources();
    let id = account(SOURCES[0]).id;
    let renamed = UsernameHistoryEntry {
        username: "renamed".to_string(),
        observed_at: at(10),
    };
    sources.record_username(&id, &renamed).unwrap();
    sources.record_username(&id, &renamed).unwrap();
    let history = sources.account(&id).unwrap().unwrap().username_history;
    let names: Vec<_> = history
        .iter()
        .map(|entry| entry.username.as_str())
        .collect();
    assert_eq!(names, ["someone", "renamed"]);
}

#[test]
fn identities_link_accounts_across_sources() {
    let database = database();
    let identities = database.read().identities();
    let mut identity = ArchiveIdentity {
        id: ArchiveIdentityId::new("i1").unwrap(),
        label: "Someone".to_string(),
        linked_source_account_ids: SOURCES.map(|source| account(source).id).to_vec(),
        created_at: NOW,
    };
    identities.save(&identity).unwrap();
    assert_eq!(
        identities.get(&identity.id).unwrap().as_ref(),
        Some(&identity)
    );

    identity.linked_source_account_ids.pop();
    identities.save(&identity).unwrap();
    assert_eq!(identities.get(&identity.id).unwrap(), Some(identity));
}

#[test]
fn pages_follow_each_other_without_gaps_even_at_equal_times() {
    let database = database();
    let content = database.read().content();
    for (suffix, second) in [("c2", 5), ("c3", 5), ("c4", 9)] {
        content
            .insert(&item(SOURCES[0], suffix, at(second)))
            .unwrap();
    }

    let account = account(SOURCES[0]).id;
    let mut found = Vec::new();
    let mut cursor: Option<ContentCursor> = None;
    loop {
        let page = content.page(&account, cursor.as_ref(), 1).unwrap();
        let Some(last) = page.last() else { break };
        cursor = Some(last.into());
        found.extend(page.into_iter().map(|item| item.source_content_id));
    }
    assert_eq!(found, ["c4", "c3", "c2", "c1"]);
}

#[test]
fn metadata_layers_do_not_overwrite_each_other() {
    let database = database();
    let content = database.read().content();
    let id = item(SOURCES[0], "c1", NOW).id;
    assert_eq!(content.metadata(&id).unwrap(), None);

    let user = UserMetadata {
        tags: BTreeSet::from(["travel".to_string()]),
        rating: Some(Rating::try_from(4).unwrap()),
        favorite: true,
        note: Some("mine".to_string()),
    };
    content.save_user_metadata(&id, &user).unwrap();

    let source = SourceMetadata {
        namespace: source_id(SOURCES[0]),
        fields: json!({ "nested": { "value": 1 } })
            .as_object()
            .unwrap()
            .clone(),
    };
    let raw = RawPayloadRef {
        relative_path: "raw/c1.json.zst".into(),
        content_hash: "cd".repeat(32),
        size_bytes: 10,
    };
    for caption in ["first sync", "second sync"] {
        let core = CoreMetadata {
            caption: Some(caption.to_string()),
            language: None,
        };
        content
            .save_adapter_metadata(&id, &core, &source, Some(&raw))
            .unwrap();
        let metadata = content.metadata(&id).unwrap().unwrap();
        assert_eq!(metadata.core, core);
        assert_eq!(metadata.source, source);
        assert_eq!(metadata.raw_payload.as_ref(), Some(&raw));
        assert_eq!(metadata.user, user);
    }
}

#[test]
fn changed_items_return_to_the_search_index_queue() {
    let database = database();
    let content = database.read().content();
    let id = item(SOURCES[0], "c1", NOW).id;
    assert_eq!(content.pending_search_index(10).unwrap().len(), 2);

    content.mark_search_indexed(&id, NOW).unwrap();
    assert!(!content.pending_search_index(10).unwrap().contains(&id));

    content
        .set_status(&id, ContentItemStatus::MissingRemote)
        .unwrap();
    assert!(content.pending_search_index(10).unwrap().contains(&id));
}

#[test]
fn a_gallery_keeps_its_order_and_mixed_media_kinds() {
    let database = database();
    let media = database.read().media();
    let item = item(SOURCES[0], "c1", NOW);
    let image = asset("image", MediaKind::Image);
    let video = asset("video", MediaKind::Video);
    media.insert_asset(&image).unwrap();
    media.insert_asset(&video).unwrap();
    let sequence = MediaSequence::new(vec![
        reference(&item, &video, 1),
        reference(&item, &image, 0),
    ])
    .unwrap();
    media.insert_sequence(&sequence).unwrap();

    let references = media.references(&item.id).unwrap();
    assert_eq!(references, sequence.references());
    assert_eq!(
        media.asset(&references[1].media_asset_id).unwrap(),
        Some(video)
    );
}

#[test]
fn moving_a_shared_file_changes_no_identity() {
    let database = database();
    let media = database.read().media();
    let blob = blob();
    media.insert_blob(&blob).unwrap();

    // Two sources, two assets, one file.
    let mut assets = Vec::new();
    for source in SOURCES {
        let asset = asset(source, MediaKind::Image);
        media.insert_asset(&asset).unwrap();
        media.attach_blob(&asset.id, &blob.id).unwrap();
        let reference = reference(&item(source, "c1", NOW), &asset, 0);
        media
            .insert_sequence(&MediaSequence::new(vec![reference]).unwrap())
            .unwrap();
        assets.push(asset.id);
    }
    let location = ArchiveLocation {
        physical_blob_id: blob.id.clone(),
        storage_root: "main".to_string(),
        relative_path: "ab/file".into(),
        status: LocationStatus::Verified,
        last_verified_at: Some(NOW),
    };
    media.save_location(&location).unwrap();

    media
        .move_location(
            ("main", Path::new("ab/file")),
            ("backup", Path::new("cd/file")),
        )
        .unwrap();

    assert_eq!(
        media.locations(&blob.id).unwrap(),
        [ArchiveLocation {
            storage_root: "backup".to_string(),
            relative_path: "cd/file".into(),
            ..location
        }]
    );
    for id in &assets {
        let asset = media.asset(id).unwrap().unwrap();
        assert_eq!(asset.physical_blob_id.as_ref(), Some(&blob.id));
    }
    assert_eq!(media.blob_by_hash(&blob.content_hash).unwrap(), Some(blob));
}

#[test]
fn a_path_cannot_belong_to_two_blobs_or_leave_the_storage_root() {
    let database = database();
    let media = database.read().media();
    let first = blob();
    let second = PhysicalBlob {
        id: PhysicalBlobId::new("b2").unwrap(),
        content_hash: "ef".repeat(32),
        ..blob()
    };
    media.insert_blob(&first).unwrap();
    media.insert_blob(&second).unwrap();
    let location = |blob: &PhysicalBlob, path: &str| ArchiveLocation {
        physical_blob_id: blob.id.clone(),
        storage_root: "main".to_string(),
        relative_path: path.into(),
        status: LocationStatus::Unverified,
        last_verified_at: None,
    };
    media.save_location(&location(&first, "ab/file")).unwrap();
    assert!(matches!(
        media.save_location(&location(&second, "ab/file")),
        Err(DatabaseError::Conflict(_))
    ));
    for path in ["../outside", "/etc/passwd", ""] {
        assert!(matches!(
            media.save_location(&location(&first, path)),
            Err(DatabaseError::InvalidValue)
        ));
    }
}

#[test]
fn provenance_is_completed_after_the_download() {
    let database = database();
    let media = database.read().media();
    let item = item(SOURCES[0], "c1", NOW);
    let asset = asset("a1", MediaKind::Image);
    let blob = blob();
    media.insert_asset(&asset).unwrap();
    media.insert_blob(&blob).unwrap();
    let reference = reference(&item, &asset, 0);
    media
        .insert_sequence(&MediaSequence::new(vec![reference.clone()]).unwrap())
        .unwrap();

    let mut provenance = Provenance {
        media_reference_id: reference.id.clone(),
        source_id: source_id(SOURCES[0]),
        source_account_id: "42".to_string(),
        source_content_id: "c1".to_string(),
        source_media_id: Some("m0".to_string()),
        adapter_version: "0.1.0".to_string(),
        published_at: NOW,
        discovered_at: NOW,
        download: None,
    };
    for download in [
        None,
        Some(DownloadProvenance {
            downloaded_at: at(7),
            candidate: MediaCandidate {
                candidate_id: "original".to_string(),
                kind: MediaKind::Image,
                mime_type: None,
                width_px: Some(1080),
                height_px: None,
                size_bytes: Some(1_234),
                quality_label: None,
            },
            physical_blob_id: blob.id.clone(),
            content_hash: blob.content_hash.clone(),
        }),
    ] {
        provenance.download = download;
        media.save_provenance(&provenance).unwrap();
        assert_eq!(
            media.provenance(&reference.id).unwrap().as_ref(),
            Some(&provenance)
        );
    }
}

#[test]
fn tasks_keep_their_order_and_dependencies() {
    let database = database();
    let tasks = database.read().tasks();
    let job = |suffix: &str| TaskJob {
        id: TaskJobId::new(suffix).unwrap(),
        kind: TaskKind::DownloadMedia,
        status: TaskStatus::Pending,
    };
    let (first, second) = (job("z"), job("a"));
    tasks.insert(&first).unwrap();
    tasks.insert(&second).unwrap();
    let dependency = TaskDependency {
        task_id: second.id.clone(),
        depends_on: first.id.clone(),
    };
    tasks.add_dependency(&dependency).unwrap();
    assert_eq!(
        tasks.by_status(TaskStatus::Pending).unwrap(),
        [first.clone(), second.clone()]
    );
    assert_eq!(tasks.dependencies(&second.id).unwrap(), [dependency]);

    tasks.set_status(&first.id, TaskStatus::Completed).unwrap();
    let status = tasks.get(&first.id).unwrap().unwrap().status;
    assert_eq!(status, TaskStatus::Completed);

    assert!(matches!(
        tasks.add_dependency(&TaskDependency {
            task_id: first.id,
            depends_on: job("ghost").id,
        }),
        Err(DatabaseError::BrokenReference(_))
    ));
    assert!(matches!(
        tasks.set_status(&job("ghost").id, TaskStatus::Failed),
        Err(DatabaseError::NotFound)
    ));
}

#[test]
fn sync_runs_relationships_and_audit_events_round_trip() {
    let database = database();
    let db = database.read();
    let mut run = SyncRun {
        id: SyncRunId::new("s1").unwrap(),
        source_account_id: account(SOURCES[0]).id,
        status: SyncRunStatus::Running,
        started_at: NOW,
        finished_at: None,
        new_count: 0,
        changed_count: 0,
        missing_remote_count: 0,
    };
    db.syncs().save(&run).unwrap();
    run.status = SyncRunStatus::Completed;
    run.finished_at = Some(at(5));
    run.new_count = 3;
    db.syncs().save(&run).unwrap();
    assert_eq!(
        db.syncs().recent(&run.source_account_id, 10).unwrap(),
        [run]
    );

    let [from, to] = SOURCES.map(|source| ArchiveFlowId::from(item(source, "c1", NOW).id));
    let relationship = Relationship {
        id: RelationshipId::new("r1").unwrap(),
        kind: RelationshipKind::DuplicateOf,
        from_id: from.clone(),
        to_id: to.clone(),
        created_at: NOW,
    };
    db.relationships().insert(&relationship).unwrap();
    for entity in [&from, &to] {
        assert_eq!(
            db.relationships().of(entity).unwrap(),
            std::slice::from_ref(&relationship)
        );
    }

    let event = AuditEvent {
        occurred_at: NOW,
        action: "content.linked".to_string(),
        entity_id: Some(from.clone()),
        detail: json!({ "to": to }),
    };
    db.audit().append(&event).unwrap();
    assert_eq!(db.audit().recent(&from, 10).unwrap(), [event]);
}

#[test]
fn a_failed_transaction_leaves_nothing_behind() {
    let mut database = database();
    let new_item = item(SOURCES[0], "c2", NOW);
    let result = database.write(|db| {
        db.content().insert(&new_item)?;
        db.content().insert(&item(SOURCES[0], "c1", NOW))
    });
    assert!(matches!(result, Err(DatabaseError::Conflict(_))));
    assert_eq!(database.read().content().get(&new_item.id).unwrap(), None);
}

#[test]
fn data_survives_reopening_the_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("archive.db");
    fill(&mut Database::open(&path).unwrap());

    let database = Database::open(&path).unwrap();
    let expected = item(SOURCES[1], "c1", NOW);
    assert_eq!(
        database.read().content().get(&expected.id).unwrap(),
        Some(expected)
    );
}

#[test]
fn refuses_a_database_from_a_newer_version_and_a_damaged_file() {
    let directory = tempfile::tempdir().unwrap();
    let newer = directory.path().join("newer.db");
    drop(Database::open(&newer).unwrap());
    rusqlite::Connection::open(&newer)
        .unwrap()
        .pragma_update(None, "user_version", 999)
        .unwrap();
    assert!(matches!(
        Database::open(&newer),
        Err(DatabaseError::NewerSchema)
    ));

    let damaged = directory.path().join("damaged.db");
    std::fs::write(&damaged, "not a database".repeat(100)).unwrap();
    assert!(matches!(
        Database::open(&damaged),
        Err(DatabaseError::Sqlite(_))
    ));
}
