//! The shipped catalog against the skills tarball it pins. Needs the network,
//! so it is ignored by `cargo test`; `make pins-check` and CI's pinned-
//! manifests job run it with `--ignored`.

use grh::catalog::Catalog;
use grh::skills::Bundle;

/// Every skill and agent a part lists is in the pinned release, whose sha256
/// `Bundle::fetch` verifies first. A drift would install less than it says.
#[test]
#[ignore = "downloads the pinned skills tarball"]
fn every_listed_skill_and_agent_is_in_the_pinned_tarball() {
    let catalog = Catalog::load().expect("the shipped catalog loads");
    let bundle = Bundle::fetch(&catalog).unwrap_or_else(|e| panic!("fetching the pin: {e:?}"));
    let missing = bundle.missing(&catalog);
    assert!(
        missing.is_empty(),
        "catalog.toml lists what skills {} does not hold:\n{}",
        catalog.skills_version,
        missing.join("\n")
    );
}
