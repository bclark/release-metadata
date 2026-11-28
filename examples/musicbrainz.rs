use release_metadata::{MetadataProvider, SearchQuery, musicbrainz::MusicBrainz};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("Usage: cargo run --features musicbrainz --example musicbrainz -- <identifying-user-agent> <artist> <album>".into());
    }
    let provider = MusicBrainz::new(&args[0])?;
    let results = provider.search(&SearchQuery {
        artist: args[1].clone(),
        title: args[2].clone(),
        format: Some("Cassette".into()),
    })?;
    for release in results {
        println!(
            "{} | {} | {} | {}",
            release.id.value, release.artist, release.title, release.detail
        );
    }
    Ok(())
}
