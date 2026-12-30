//! Source-neutral search contract with an in-memory reference
//! implementation. A persistent full-text backend lands in a later package.

mod in_memory;
mod index;

pub use in_memory::InMemorySearchIndex;
pub use index::{SearchDocument, SearchIndex, SearchQuery, SearchResult};
