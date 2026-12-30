use std::sync::Mutex;

use af_media_model::{ContentKind, MediaCandidate, MediaKind};
use af_source_sdk::{
    CancellationToken, Capability, CoreMetadata, DiscoveredAccount, DiscoveredContentItem,
    HealthDiagnostics, HealthState, NormalizedMetadata, Page, PaginationCursor, RatePolicyHint,
    SessionState, SourceAdapter, SourceCapabilities, SourceError, SourceErrorCode, SourceId,
    SourceManifest, ADAPTER_API_VERSION,
};
use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::contract::{Expected, Situation, Subject};

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../../tests/fixtures/dummy/", $name, ".json"))
    };
}

/// Reference adapter: a generic source that is not a real platform. Reads its
/// answers from `tests/fixtures/dummy`.
pub struct DummyAdapter {
    manifest: SourceManifest,
    /// Replaces the first answer of the source.
    first_response: Mutex<Option<Response>>,
}

type Response = Result<&'static str, SourceError>;

#[derive(Deserialize)]
#[serde(untagged)]
enum Answer<T> {
    Failure { error: Failure },
    Success(T),
}

#[derive(Deserialize)]
struct Failure {
    code: String,
    retry_after_ms: Option<u64>,
}

#[derive(Deserialize)]
struct Profile {
    id: String,
    handle: String,
    name: String,
}

#[derive(Deserialize)]
struct Feed {
    items: Vec<Post>,
    next: Option<String>,
}

#[derive(Deserialize)]
struct Post {
    id: String,
    owner: String,
    created_ms: i64,
    text: String,
    images: Vec<Image>,
}

#[derive(Deserialize)]
struct Image {
    id: String,
    width: u32,
    height: u32,
}

impl DummyAdapter {
    pub fn new(id: &str) -> Self {
        Self::in_situation(id, Situation::Healthy)
    }

    pub fn in_situation(id: &str, situation: Situation) -> Self {
        let first_response = match situation {
            Situation::Healthy => None,
            Situation::Offline => Some(Err(SourceError::new(
                SourceErrorCode::NetworkError,
                "no connection",
            ))),
            Situation::RateLimited => Some(Ok(fixture!("error-rate-limited"))),
            Situation::SignedOut => Some(Ok(fixture!("error-signed-out"))),
            Situation::MalformedResponse => Some(Ok(fixture!("error-malformed"))),
        };
        Self {
            manifest: SourceManifest {
                id: SourceId::new(id).expect("valid test source id"),
                display_name: "Dummy Source".to_string(),
                adapter_api_version: ADAPTER_API_VERSION.to_string(),
                adapter_version: "0.1.0".to_string(),
            },
            first_response: Mutex::new(first_response),
        }
    }

    /// The reference for the contract suite.
    pub fn subject() -> Subject {
        let item = |id: &str, kind, published_at: &str, media_count| DiscoveredContentItem {
            source_content_id: id.to_string(),
            source_account_id: "42".to_string(),
            kind,
            published_at: published_at.parse().expect("valid test timestamp"),
            media_count,
        };
        Subject {
            adapter: Box::new(|situation| Box::new(Self::in_situation("dummy", situation))),
            expected: Some(Expected {
                account: DiscoveredAccount {
                    source_account_id: "42".to_string(),
                    username: "example_dummy".to_string(),
                    display_name: Some("Example Dummy".to_string()),
                },
                content: vec![
                    item("p3", ContentKind::Gallery, "2024-03-01T12:00:00.25Z", 2),
                    item("p2", ContentKind::ImagePost, "2024-02-01T12:00:00Z", 1),
                    item("p1", ContentKind::ImagePost, "2024-01-01T12:00:00Z", 1),
                ],
            }),
        }
    }

    fn fetch<T: DeserializeOwned>(&self, response: Response) -> Result<T, SourceError> {
        let first = self.first_response.lock().expect("not poisoned").take();
        let answer = serde_json::from_str(first.unwrap_or(response)?).map_err(|error| {
            SourceError::new(SourceErrorCode::InvalidResponse, error.to_string())
        })?;
        match answer {
            Answer::Success(value) => Ok(value),
            Answer::Failure { error } => Err(match error.code.as_str() {
                "slow_down" => SourceError::rate_limited("rate limited", error.retry_after_ms),
                "sign_in" => SourceError::new(SourceErrorCode::AuthRequired, "not signed in"),
                "missing" => SourceError::new(SourceErrorCode::NotFound, "not found"),
                _ => SourceError::new(SourceErrorCode::Unknown, "unknown failure"),
            }),
        }
    }

    fn feed(&self, cursor: Option<&str>) -> Result<Feed, SourceError> {
        self.fetch(match cursor {
            None => Ok(fixture!("feed-1")),
            Some("page-2") => Ok(fixture!("feed-2")),
            Some(_) => Ok(fixture!("error-not-found")),
        })
    }

    fn post(&self, id: &str) -> Result<Post, SourceError> {
        let mut cursor = None;
        loop {
            let feed = self.feed(cursor.as_deref())?;
            if let Some(post) = feed.items.into_iter().find(|post| post.id == id) {
                return Ok(post);
            }
            cursor = feed.next;
            if cursor.is_none() {
                return Err(SourceError::new(SourceErrorCode::NotFound, "not found"));
            }
        }
    }
}

impl SourceAdapter for DummyAdapter {
    fn manifest(&self) -> &SourceManifest {
        &self.manifest
    }

    fn capabilities(&self) -> SourceCapabilities {
        SourceCapabilities::from_iter([Capability::POSTS])
    }

    fn session_state(&self) -> SessionState {
        SessionState::Unauthenticated
    }

    fn discover_account(&self, username_or_id: &str) -> Result<DiscoveredAccount, SourceError> {
        let known = matches!(username_or_id, "42" | "example_dummy");
        let profile: Profile = self.fetch(Ok(if known {
            fixture!("profile")
        } else {
            fixture!("error-not-found")
        }))?;
        Ok(DiscoveredAccount {
            source_account_id: profile.id,
            username: profile.handle,
            display_name: Some(profile.name),
        })
    }

    fn discover_content(
        &self,
        _source_account_id: &str,
        cursor: Option<&PaginationCursor>,
    ) -> Result<Page<DiscoveredContentItem>, SourceError> {
        let feed = self.feed(cursor.map(|cursor| cursor.0.as_str()))?;
        let items = feed.items.into_iter().map(|post| {
            let published_at = Timestamp::from_millisecond(post.created_ms).map_err(|error| {
                SourceError::new(SourceErrorCode::InvalidResponse, error.to_string())
            })?;
            Ok(DiscoveredContentItem {
                source_content_id: post.id,
                source_account_id: post.owner,
                kind: if post.images.len() > 1 {
                    ContentKind::Gallery
                } else {
                    ContentKind::ImagePost
                },
                published_at,
                media_count: post.images.len() as u32,
            })
        });
        Ok(Page {
            items: items.collect::<Result<_, SourceError>>()?,
            next_cursor: feed.next.map(PaginationCursor),
        })
    }

    fn resolve_media_candidates(
        &self,
        source_content_id: &str,
        cancellation: &CancellationToken,
    ) -> Result<Vec<MediaCandidate>, SourceError> {
        if cancellation.is_cancelled() {
            return Err(SourceError::new(SourceErrorCode::Cancelled, "cancelled"));
        }
        let candidate = |image: Image| MediaCandidate {
            candidate_id: image.id,
            kind: MediaKind::Image,
            mime_type: None,
            width_px: Some(image.width),
            height_px: Some(image.height),
            size_bytes: None,
            quality_label: None,
        };
        let post = self.post(source_content_id)?;
        Ok(post.images.into_iter().map(candidate).collect())
    }

    fn normalize_metadata(
        &self,
        source_content_id: &str,
    ) -> Result<NormalizedMetadata, SourceError> {
        Ok(NormalizedMetadata {
            core: CoreMetadata {
                caption: Some(self.post(source_content_id)?.text),
                language: None,
            },
            source: Default::default(),
            raw: None,
        })
    }

    fn rate_policy_hint(&self) -> RatePolicyHint {
        RatePolicyHint {
            max_requests_per_minute: Some(30),
            ..Default::default()
        }
    }

    fn health(&self) -> HealthDiagnostics {
        HealthDiagnostics {
            state: HealthState::Ok,
            checked_at: Timestamp::UNIX_EPOCH,
            detail: None,
        }
    }
}
