//! Optional blocking MusicBrainz adapter. Clone one client across an application
//! so all its searches and lookups share the same request pacing.

use crate::{Medium, MetadataProvider, Release, ReleaseId, ReleaseSummary, SearchQuery, Track};
use serde_json::Value;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const BASE_URL: &str = "https://musicbrainz.org/ws/2/release/";
const INTERVAL: Duration = Duration::from_millis(1100);

#[derive(Clone)]
pub struct MusicBrainz {
    http: reqwest::blocking::Client,
    next_request: Arc<Mutex<Instant>>,
}

impl MusicBrainz {
    /// Supply your application's identifying User-Agent, including contact URL.
    /// Construction performs no network request. Requests time out after 25s.
    pub fn new(user_agent: &str) -> Result<Self, String> {
        if user_agent.trim().is_empty() {
            return Err("MusicBrainz requires an identifying User-Agent.".into());
        }
        let http = reqwest::blocking::Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(25))
            .build()
            .map_err(|e| format!("MusicBrainz client: {e}"))?;
        Ok(Self {
            http,
            next_request: Arc::new(Mutex::new(Instant::now())),
        })
    }

    fn get(&self, url: &str, params: &[(&str, &str)]) -> Result<Value, String> {
        // Keep clones serialized through response receipt, including slow requests.
        let mut next = self
            .next_request
            .lock()
            .map_err(|_| "MusicBrainz request lock failed.")?;
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
        *next = Instant::now() + INTERVAL;
        self.http
            .get(url)
            .query(params)
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.json())
            .map_err(|e| format!("MusicBrainz request: {e}"))
    }
}

impl MetadataProvider for MusicBrainz {
    fn name(&self) -> &str {
        "musicbrainz"
    }

    fn search(&self, query: &SearchQuery) -> Result<Vec<ReleaseSummary>, String> {
        let mut terms = Vec::new();
        for (field, value) in [
            ("artist", query.artist.as_str()),
            ("release", query.title.as_str()),
        ] {
            if !value.trim().is_empty() {
                terms.push(format!("{field}:{}", quote(value.trim())));
            }
        }
        if terms.is_empty() {
            return Err("Enter an artist or release title.".into());
        }
        if let Some(format) = &query.format {
            terms.push(format!("format:{}", quote(format)));
        }
        let query = terms.join(" AND ");
        parse_search(&self.get(
            BASE_URL,
            &[("query", &query), ("fmt", "json"), ("limit", "20")],
        )?)
    }

    fn load(&self, id: &ReleaseId) -> Result<Release, String> {
        if id.provider != self.name() || !valid_id(&id.value) {
            return Err("Invalid MusicBrainz release identifier.".into());
        }
        parse_release(&self.get(
            &format!("{BASE_URL}{}", id.value),
            &[("inc", "recordings+artist-credits"), ("fmt", "json")],
        )?)
    }
}

fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or("").into()
}
fn optional_text(v: &Value, key: &str) -> Option<String> {
    v[key].as_str().filter(|s| !s.is_empty()).map(String::from)
}
fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
fn artist(v: &Value) -> String {
    v["artist-credit"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|credit| {
            format!(
                "{}{}",
                credit["name"]
                    .as_str()
                    .or(credit["artist"]["name"].as_str())
                    .unwrap_or(""),
                text(credit, "joinphrase")
            )
        })
        .collect()
}
fn release_id(v: &Value) -> Result<ReleaseId, String> {
    let value = text(v, "id");
    if !valid_id(&value) {
        return Err("MusicBrainz response has an invalid release ID.".into());
    }
    Ok(ReleaseId {
        provider: "musicbrainz".into(),
        value,
    })
}
fn parse_search(v: &Value) -> Result<Vec<ReleaseSummary>, String> {
    v["releases"]
        .as_array()
        .ok_or("MusicBrainz response is missing releases.")?
        .iter()
        .map(|r| {
            Ok(ReleaseSummary {
                id: release_id(r)?,
                title: text(r, "title"),
                artist: artist(r),
                date: optional_text(r, "date"),
                country: optional_text(r, "country"),
                detail: [
                    text(r, "date"),
                    text(r, "country"),
                    text(r, "disambiguation"),
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            })
        })
        .collect()
}
fn parse_release(v: &Value) -> Result<Release, String> {
    let id = release_id(v)?;
    let media = v["media"]
        .as_array()
        .ok_or("MusicBrainz response is missing media.")?
        .iter()
        .map(|m| {
            let position = m["position"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or("MusicBrainz medium has an invalid position.")?;
            let tracks = m["tracks"]
                .as_array()
                .ok_or("MusicBrainz medium is missing tracks.")?
                .iter()
                .map(|t| {
                    let number = text(t, "number");
                    let upper = number.to_uppercase();
                    let mut chars = upper.chars();
                    let first = chars.next();
                    let suffix = chars.as_str();
                    let side = first
                        .filter(|c| c.is_ascii_alphabetic())
                        .filter(|_| {
                            !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())
                        })
                        .map(|c| c.to_string());
                    Track {
                        number,
                        side,
                        title: t["title"]
                            .as_str()
                            .or(t["recording"]["title"].as_str())
                            .unwrap_or("Untitled")
                            .into(),
                        length_ms: t["length"].as_u64().or(t["recording"]["length"].as_u64()),
                    }
                })
                .collect();
            Ok(Medium {
                position,
                title: text(m, "title"),
                format: optional_text(m, "format"),
                tracks,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Release {
        source_url: format!("https://musicbrainz.org/release/{}", id.value),
        id,
        title: text(v, "title"),
        artist: artist(v),
        date: optional_text(v, "date"),
        media,
        attribution: "Metadata: MusicBrainz — https://musicbrainz.org/doc/About/Data_License"
            .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_editions_without_inventing_sides_or_durations() {
        let id = "12345678-1234-1234-1234-123456789abc";
        let v = json!({"id": id, "title": "Synthetic release", "date": "1991",
            "artist-credit": [{"name": "First", "joinphrase": " & "}, {"artist": {"name": "Second"}}],
            "media": [
                {"position": 1, "format": "Cassette", "tracks": [
                    {"number": "A1", "title": "One", "length": 120000},
                    {"number": "2", "recording": {"title": "Two"}},
                    {"number": "B1", "title": "Three", "recording": {"length": 90000}},
                    {"number": "Bonus", "title": "Extra"}]},
                {"position": 2, "format": "CD", "tracks": []}]});
        let release = parse_release(&v).unwrap();
        assert_eq!(release.artist, "First & Second");
        assert_eq!(release.media.len(), 2);
        let tracks = &release.media[0].tracks;
        assert_eq!(tracks[0].side.as_deref(), Some("A"));
        assert_eq!(tracks[1].side, None);
        assert_eq!(tracks[1].length_ms, None);
        assert_eq!(tracks[1].title, "Two");
        assert_eq!(tracks[2].side.as_deref(), Some("B"));
        assert_eq!(tracks[2].length_ms, Some(90000));
        assert_eq!(tracks[3].side, None);
        assert_eq!(release.id.provider, "musicbrainz");
        assert!(release.source_url.ends_with(id));
        assert!(!release.attribution.is_empty());
        let results = parse_search(&json!({"releases": [v]})).unwrap();
        assert_eq!(results[0].id, release.id);
        assert!(results[0].country.is_none());
    }

    #[test]
    fn rejects_invalid_requests_and_malformed_responses_offline() {
        assert_eq!(quote("a\\b\"c"), "\"a\\\\b\\\"c\"");
        assert!(!valid_id("------------------------------------"));
        assert!(parse_search(&json!({})).is_err());
        assert!(parse_release(&json!({"id": "bad"})).is_err());
        let client = MusicBrainz::new("release-metadata-tests/0.1 (offline tests)").unwrap();
        assert!(client.search(&SearchQuery::default()).is_err());
        assert!(
            client
                .load(&ReleaseId {
                    provider: "other".into(),
                    value: "bad".into()
                })
                .is_err()
        );
        assert!(Arc::ptr_eq(
            &client.next_request,
            &client.clone().next_request
        ));
    }
}
