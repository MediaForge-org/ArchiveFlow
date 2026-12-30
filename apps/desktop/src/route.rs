use af_core::SourceRegistry;
use af_source_sdk::Capability;
use egui_phosphor::regular as icon;

/// Every page of the app.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Route {
    #[default]
    Overview,
    AllMedia,
    Accounts,
    Following,
    Saved,
    Posts,
    ShortVideos,
    Stories,
    Highlights,
    Collections,
    Planner,
    Queue,
    History,
    Storage,
    Settings,
}

impl Route {
    /// Navigation order, one slice per visually separated group.
    pub const GROUPS: [&'static [Self]; 4] = [
        &[
            Self::Overview,
            Self::AllMedia,
            Self::Accounts,
            Self::Following,
            Self::Saved,
        ],
        &[
            Self::Posts,
            Self::ShortVideos,
            Self::Stories,
            Self::Highlights,
            Self::Collections,
        ],
        &[Self::Planner, Self::Queue],
        &[Self::History, Self::Storage, Self::Settings],
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "Übersicht",
            Self::AllMedia => "Alle Medien",
            Self::Accounts => "Accounts",
            Self::Following => "Following",
            Self::Saved => "Gespeichert",
            Self::Posts => "Posts",
            Self::ShortVideos => "Reels",
            Self::Stories => "Stories",
            Self::Highlights => "Highlights",
            Self::Collections => "Collections",
            Self::Planner => "Planner",
            Self::Queue => "Queue",
            Self::History => "Verlauf",
            Self::Storage => "Speicher",
            Self::Settings => "Einstellungen",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Overview => "Gesamtüberblick über dein Archiv",
            Self::AllMedia => "Alle archivierten Medien aus allen Quellen",
            Self::Accounts => "Archivierte Accounts",
            Self::Following => "Accounts, denen du folgst",
            Self::Saved => "In der Quelle gespeicherte Beiträge",
            Self::Posts => "Archivierte Beiträge",
            Self::ShortVideos => "Archivierte Kurzvideos",
            Self::Stories => "Archivierte Stories",
            Self::Highlights => "Archivierte Highlights",
            Self::Collections => "Deine lokalen Sammlungen",
            Self::Planner => "Downloads vor dem Start planen",
            Self::Queue => "Laufende und wartende Aufgaben",
            Self::History => "Abgeschlossene Downloads und Synchronisierungen",
            Self::Storage => "Belegter und freier Speicherplatz",
            Self::Settings => "Anwendung und Verhalten anpassen",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Overview => icon::HOUSE,
            Self::AllMedia => icon::IMAGES,
            Self::Accounts => icon::USER,
            Self::Following => icon::USERS,
            Self::Saved => icon::BOOKMARK_SIMPLE,
            Self::Posts => icon::IMAGE,
            Self::ShortVideos => icon::FILM_STRIP,
            Self::Stories => icon::CLOCK_COUNTDOWN,
            Self::Highlights => icon::STAR,
            Self::Collections => icon::FOLDER,
            Self::Planner => icon::CALENDAR_DOTS,
            Self::Queue => icon::QUEUE,
            Self::History => icon::CLOCK_COUNTER_CLOCKWISE,
            Self::Storage => icon::HARD_DRIVES,
            Self::Settings => icon::GEAR,
        }
    }

    /// The capability a source must declare for this page to have content.
    pub fn required_capability(self) -> Option<Capability> {
        match self {
            Self::Following => Some(Capability::FOLLOWING),
            Self::Saved => Some(Capability::SAVED),
            Self::Posts => Some(Capability::POSTS),
            Self::ShortVideos => Some(Capability::SHORT_VIDEO),
            Self::Stories => Some(Capability::STORIES),
            Self::Highlights => Some(Capability::HIGHLIGHTS),
            Self::Overview
            | Self::AllMedia
            | Self::Accounts
            | Self::Collections
            | Self::Planner
            | Self::Queue
            | Self::History
            | Self::Storage
            | Self::Settings => None,
        }
    }

    /// Whether any registered source can fill this page.
    pub fn is_supported(self, sources: &SourceRegistry) -> bool {
        self.required_capability().is_none_or(|capability| {
            sources
                .iter()
                .any(|adapter| adapter.capabilities().supports(&capability))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::Arc;

    use af_source_sdk::testing::DummyAdapter;

    use super::*;

    #[test]
    fn navigation_lists_every_route_once() {
        let routes: Vec<_> = Route::GROUPS.concat();
        assert_eq!(routes.len(), 15);
        assert_eq!(routes.iter().collect::<HashSet<_>>().len(), routes.len());
    }

    #[test]
    fn support_depends_on_capabilities_of_any_source() {
        let mut sources = SourceRegistry::default();
        assert!(Route::Queue.is_supported(&sources));
        assert!(!Route::Posts.is_supported(&sources));

        sources
            .register(Arc::new(DummyAdapter::new("dummy")))
            .unwrap();
        assert!(Route::Posts.is_supported(&sources));
        assert!(!Route::Stories.is_supported(&sources));
    }
}
