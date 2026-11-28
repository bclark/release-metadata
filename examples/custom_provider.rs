//! A minimal third-party provider. No HTTP dependency or feature is required.
use release_metadata::{MetadataProvider, Release, ReleaseId, ReleaseSummary, SearchQuery};

struct LocalCatalog;

impl MetadataProvider for LocalCatalog {
    fn name(&self) -> &str {
        "local-catalog"
    }
    fn search(&self, query: &SearchQuery) -> Result<Vec<ReleaseSummary>, String> {
        if !"Synthetic album"
            .to_lowercase()
            .contains(&query.title.to_lowercase())
        {
            return Ok(vec![]);
        }
        Ok(vec![ReleaseSummary {
            id: ReleaseId {
                provider: self.name().into(),
                value: "demo-1".into(),
            },
            title: "Synthetic album".into(),
            artist: "Example artist".into(),
            date: None,
            country: None,
            detail: "Example local catalog entry".into(),
        }])
    }
    fn load(&self, id: &ReleaseId) -> Result<Release, String> {
        if id.provider != self.name() || id.value != "demo-1" {
            return Err("Unknown local catalog entry.".into());
        }
        Ok(Release {
            id: id.clone(),
            title: "Synthetic album".into(),
            artist: "Example artist".into(),
            date: None,
            media: vec![],
            source_url: String::new(),
            attribution: "Synthetic example data".into(),
        })
    }
}

fn main() -> Result<(), String> {
    let provider: &dyn MetadataProvider = &LocalCatalog;
    let results = provider.search(&SearchQuery {
        title: "Synthetic".into(),
        ..Default::default()
    })?;
    let release = provider.load(&results[0].id)?;
    assert_eq!(release.id.provider, "local-catalog");
    println!("{}: {}", release.artist, release.title);
    Ok(())
}
