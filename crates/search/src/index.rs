use std::collections::BTreeMap;

use af_archive::ArchiveFlowId;

/// Anything searchable, whichever source it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchDocument {
    pub id: ArchiveFlowId,
    pub text: String,
    pub facets: BTreeMap<String, String>,
}

/// Empty text or facets match everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchQuery {
    pub text: String,
    pub facets: BTreeMap<String, String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub id: ArchiveFlowId,
    pub score: f32,
}

pub trait SearchIndex {
    /// Adds a document or replaces the one with the same id.
    fn index(&mut self, document: SearchDocument);
    fn remove(&mut self, id: &ArchiveFlowId);
    /// Results ordered by descending score.
    fn search(&self, query: &SearchQuery) -> Vec<SearchResult>;
}
