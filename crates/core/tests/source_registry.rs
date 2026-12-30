//! Proves that unrelated sources can be registered without touching core.

use std::sync::Arc;

use af_core::{SourceRegistry, SourceRegistryError};
use af_source_sdk::SourceId;
use af_source_testkit::DummyAdapter;

fn registry_with(ids: &[&str]) -> SourceRegistry {
    let mut registry = SourceRegistry::default();
    for id in ids {
        registry.register(Arc::new(DummyAdapter::new(id))).unwrap();
    }
    registry
}

#[test]
fn registers_and_lists_independent_sources() {
    let registry = registry_with(&["dummy-two", "dummy-one"]);
    let ids: Vec<_> = registry.iter().map(|a| a.manifest().id.as_str()).collect();
    assert_eq!(ids, ["dummy-one", "dummy-two"]);
    assert_eq!(
        registry.get("dummy-one").unwrap().manifest().id.as_str(),
        "dummy-one"
    );
}

#[test]
fn rejects_a_duplicate_source_id() {
    let mut registry = registry_with(&["dummy-one"]);
    assert_eq!(
        registry.register(Arc::new(DummyAdapter::new("dummy-one"))),
        Err(SourceRegistryError::AlreadyRegistered(
            SourceId::new("dummy-one").unwrap()
        ))
    );
}

#[test]
fn returns_none_for_an_unregistered_source() {
    assert!(registry_with(&[]).get("unknown").is_none());
}
