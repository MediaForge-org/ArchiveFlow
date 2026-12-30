//! Wiring of the installed source adapters. The only place in the desktop app
//! that names concrete sources.

use std::sync::Arc;

use af_core::{SourceRegistry, SourceRegistryError};
use af_source_instagram::InstagramAdapter;

pub fn registry() -> Result<SourceRegistry, SourceRegistryError> {
    let mut registry = SourceRegistry::default();
    registry.register(Arc::new(InstagramAdapter::default()))?;
    Ok(registry)
}
