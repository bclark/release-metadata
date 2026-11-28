//! Provider-independent music release metadata.
//!
//! The default build has no HTTP client. Enable `musicbrainz` for the bundled
//! adapter, or implement [`MetadataProvider`] in your own crate. This crate has
//! no dependency on PureDub, audio processing, playback, or application storage.

use serde::{Deserialize, Serialize};

#[cfg(feature = "musicbrainz")]
pub mod musicbrainz;

/// Provider-qualified identifier; IDs are only meaningful within their provider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseId {
    pub provider: String,
    pub value: String,
}

/// Search result. `detail` is supplementary edition information for display.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseSummary {
    pub id: ReleaseId,
    pub title: String,
    pub artist: String,
    pub date: Option<String>,
    pub country: Option<String>,
    pub detail: String,
}

/// A release and the media reported by its provider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub id: ReleaseId,
    pub title: String,
    pub artist: String,
    pub date: Option<String>,
    pub media: Vec<Medium>,
    /// Source page and attribution remain available to the consuming application.
    pub source_url: String,
    pub attribution: String,
}

/// One physical medium. Side information is preserved per track, never guessed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Medium {
    pub position: u32,
    pub title: String,
    pub format: Option<String>,
    pub tracks: Vec<Track>,
}

/// Metadata only: editable audio cut positions belong to the consuming app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub number: String,
    pub title: String,
    pub side: Option<String>,
    pub length_ms: Option<u64>,
}

/// Optional format filter; an empty artist or title is allowed individually.
#[derive(Clone, Debug, Default)]
pub struct SearchQuery {
    pub artist: String,
    pub title: String,
    pub format: Option<String>,
}

/// Synchronous provider contract. Run network operations away from the UI thread.
///
/// Implementations own authentication, pacing, and response conversion. Returned
/// metadata is untrusted assistance: users must review editions and side labels.
pub trait MetadataProvider: Send + Sync {
    fn name(&self) -> &str;
    fn search(&self, query: &SearchQuery) -> Result<Vec<ReleaseSummary>, String>;
    fn load(&self, id: &ReleaseId) -> Result<Release, String>;
}
