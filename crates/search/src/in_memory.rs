use std::collections::BTreeMap;

use af_archive::ArchiveFlowId;

use crate::{SearchDocument, SearchIndex, SearchQuery, SearchResult};

/// Substring search for tests and as a default until a persistent backend
/// exists. Every match scores the same, so results are ordered by id.
#[derive(Debug, Default)]
pub struct InMemorySearchIndex {
    documents: BTreeMap<ArchiveFlowId, SearchDocument>,
}

impl SearchIndex for InMemorySearchIndex {
    fn index(&mut self, document: SearchDocument) {
        self.documents.insert(document.id.clone(), document);
    }

    fn remove(&mut self, id: &ArchiveFlowId) {
        self.documents.remove(id);
    }

    fn search(&self, query: &SearchQuery) -> Vec<SearchResult> {
        let needle = query.text.trim().to_lowercase();
        self.documents
            .values()
            .filter(|doc| {
                query
                    .facets
                    .iter()
                    .all(|(key, value)| doc.facets.get(key) == Some(value))
            })
            .filter(|doc| doc.text.to_lowercase().contains(&needle))
            .take(query.limit.unwrap_or(usize::MAX))
            .map(|doc| SearchResult {
                id: doc.id.clone(),
                score: 1.0,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use af_archive::ContentItemId;

    use super::*;

    fn id(suffix: &str) -> ArchiveFlowId {
        ContentItemId::new(suffix).unwrap().into()
    }

    fn facets(source: &str) -> BTreeMap<String, String> {
        BTreeMap::from([("source".to_string(), source.to_string())])
    }

    fn sample_index() -> InMemorySearchIndex {
        let mut index = InMemorySearchIndex::default();
        for (suffix, text, source) in [
            ("a", "sunset over the beach", "source-one"),
            ("b", "mountain hike photos", "source-two"),
            ("c", "sunset again", "source-two"),
        ] {
            index.index(SearchDocument {
                id: id(suffix),
                text: text.to_string(),
                facets: facets(source),
            });
        }
        index
    }

    fn found(index: &InMemorySearchIndex, query: SearchQuery) -> Vec<ArchiveFlowId> {
        index
            .search(&query)
            .into_iter()
            .map(|result| result.id)
            .collect()
    }

    fn text(text: &str) -> SearchQuery {
        SearchQuery {
            text: text.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn matches_text_case_insensitively() {
        assert_eq!(found(&sample_index(), text("SUNSET")), [id("a"), id("c")]);
    }

    #[test]
    fn combines_facets_and_text() {
        let query = SearchQuery {
            facets: facets("source-two"),
            ..text("sunset")
        };
        assert_eq!(found(&sample_index(), query), [id("c")]);
    }

    #[test]
    fn returns_nothing_without_a_match() {
        assert!(found(&sample_index(), text("nonexistent")).is_empty());
    }

    #[test]
    fn forgets_removed_documents() {
        let mut index = sample_index();
        index.remove(&id("a"));
        assert_eq!(found(&index, text("sunset")), [id("c")]);
    }

    #[test]
    fn respects_the_limit() {
        let query = SearchQuery {
            limit: Some(1),
            ..text("sunset")
        };
        assert_eq!(found(&sample_index(), query).len(), 1);
    }
}
