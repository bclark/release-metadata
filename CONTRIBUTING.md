# Contributing

Use stable Rust and run the README's default and all-feature checks. Tests must
use synthetic response data and remain offline. Never commit API keys, personal
catalog data or recordings.

New providers should implement MetadataProvider and return common types. Keep
provider credentials, HTTP dependencies and authentication optional. Preserve
unknown values, track ordering, provider-qualified IDs and attribution; never
invent side assignments or durations. Document service limits and licensing.
Do not add a dependency on PureDub Core, GUI frameworks, or audio libraries.

The public API is 0.1 and may change. Record changes in CHANGELOG.md, including
feature requirements and breaking changes. Contributions use the MIT license;
update THIRD_PARTY.md when dependencies change.
