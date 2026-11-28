# Release Metadata

Provider-independent Rust music-release metadata, with an optional MusicBrainz
adapter. MIT licensed. No dependency on PureDub or any audio processing library.

The default build contains common metadata types and a provider trait only:
**no HTTP client, authentication, or service is required**. Applications using
manual entry exclusively don't need this library at all.

## Use it

Until a crates.io release is published:

```toml
[dependencies]
release-metadata = { git = "https://github.com/bclark/release-metadata", tag = "v0.1.0" }
# Add features = ["musicbrainz"] to include the optional HTTP adapter.
```

```sh
git clone https://github.com/bclark/release-metadata.git
cd release-metadata
cargo test --locked --no-default-features
cargo run --locked --no-default-features --example custom_provider
cargo test --locked --all-features
```

The custom-provider example is a small in-memory synthetic catalog. It shows how
another crate can implement `MetadataProvider` without modifying this library.
All tests are offline; they do not contact MusicBrainz.

## Data and provider contract

| Type | Purpose |
|---|---|
| `SearchQuery` | Artist/title terms and an optional medium-format filter |
| `ReleaseSummary` | Edition-search result with provider-qualified identifier |
| `Release` | Artist, title, date, physical media, source URL and attribution |
| `Medium` | Physical-medium position, format, title and ordered tracks |
| `Track` | Original track number, title, optional side and duration |
| `MetadataProvider` | Blocking `search` and `load` operations, plus provider name |

IDs are qualified by provider, not assumed to be MusicBrainz UUIDs. Missing dates,
durations and sides remain `None`. There is no automatic halfway side split.
Source URLs and attribution are retained for applications to display. Metadata
never includes audio cut positions, file paths, or PureDub project objects.

Applications select a provider, let users review its result, then convert the
selected medium into their own editable project model. **PureDub Core does not
depend on this crate.** Neither module calls into the other.

## Optional MusicBrainz adapter

```rust,ignore
use release_metadata::{MetadataProvider, SearchQuery, musicbrainz::MusicBrainz};

let client = MusicBrainz::new("YourApp/0.1 (https://example.com/contact)")?;
let editions = client.search(&SearchQuery {
    artist: "Example artist".into(), title: "Example album".into(),
    format: Some("Cassette".into()),
})?;
// A real app lets the user choose an edition before loading it.
if let Some(edition) = editions.first() {
    let release = client.load(&edition.id)?;
}
```

Explicitly run an online search with your identifying User-Agent:

```sh
cargo run --locked --features musicbrainz --example musicbrainz -- "YourApp/0.1 (https://example.com/contact)" "Example artist" "Example album"
```

One client and its clones serialize requests and keep request starts at least
1.1 seconds apart. **Reuse/clone one client across your application**; separately
constructed clients don't share a limiter. Each HTTP operation has a 25-second
timeout; retries and caching are not implemented. Only search terms and release
identifiers are sent, never audio. Calls block, including pacing waits: run them
away from the UI thread.

The adapter preserves all returned media; callers decide which format to use.
Track numbers such as `A1` or `B2` provide explicit side labels; numeric-only and
unrecognized labels stay unknown. Artist-credit join phrases are preserved.
Review editions, medium choice, missing values and side assignments with users.

Respect [MusicBrainz API identification and rate limits](https://musicbrainz.org/doc/MusicBrainz_API)
and [metadata licensing/attribution](https://musicbrainz.org/doc/About/Data_License).
Other adapters must document their own service terms, authentication, privacy,
attribution and pacing. Only MusicBrainz is implemented here today.

## Platform and API status

Version 0.1, tested locally on Windows with synthetic/offline responses. The common
model is platform-independent Rust; Android/iOS packaging and foreign-language
bindings have not been validated. Synchronous errors currently use descriptive
`String` values. Linux/macOS checks are defined in `ci/check.yml`.

```sh
cargo fmt --check
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo doc --no-deps --all-features --locked
```

See [CONTRIBUTING.md](CONTRIBUTING.md), [CHANGELOG.md](CHANGELOG.md),
[LICENSE](LICENSE), and [THIRD_PARTY.md](THIRD_PARTY.md). `ci/check.yml` is a
GitHub Actions template; this publishing credential lacks workflow scope, so it
must be installed as `.github/workflows/check.yml` by a workflow-authorized owner.
