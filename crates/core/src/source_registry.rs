use std::collections::BTreeMap;
use std::sync::Arc;

use af_source_sdk::{SourceAdapter, SourceId};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SourceRegistryError {
    #[error("source \"{0}\" is already registered")]
    AlreadyRegistered(SourceId),
}

/// Registers and looks up source adapters by manifest id. Adding a source
/// must never require a change in this file.
#[derive(Default)]
pub struct SourceRegistry {
    adapters: BTreeMap<SourceId, Arc<dyn SourceAdapter>>,
}

impl SourceRegistry {
    pub fn register(&mut self, adapter: Arc<dyn SourceAdapter>) -> Result<(), SourceRegistryError> {
        let id = adapter.manifest().id.clone();
        if self.adapters.contains_key(&id) {
            return Err(SourceRegistryError::AlreadyRegistered(id));
        }
        self.adapters.insert(id, adapter);
        Ok(())
    }

    pub fn get(&self, source_id: &str) -> Option<&Arc<dyn SourceAdapter>> {
        self.adapters.get(source_id)
    }

    /// All adapters, ordered by source id.
    pub fn iter(&self) -> impl Iterator<Item = &Arc<dyn SourceAdapter>> {
        self.adapters.values()
    }
}
