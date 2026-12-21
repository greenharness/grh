//! The shipped catalog against the skills tarball it pins. Needs the network,
//! so it is ignored by `cargo test`; `make pins-check` and CI's pinned-
//! manifests job run it with `--ignored`.

use grh::catalog::Catalog;
use grh::skills::Bundle;

// NOTE: keep exactly one #[test] in this test binary. The test below calls
// std::env::remove_var, which mutates the process-wide environment, and test
// threads run concurrently, so another test here that reads or writes the
// environment would race it. Each file under tests/ is its own binary, so only
// a second test in this file is affected. Moving to edition 2024 makes
// remove_var unsafe: revisit then.
/// Every skill and agent a part lists is in the pinned release, whose sha256
/// `Bundle::fetch` verifies first, and the release holds none that no part
/// lists. A drift would install less than it says, or leave an entry out.
#[test]
#[ignore = "downloads the pinned skills tarball"]
fn every_listed_skill_and_agent_is_in_the_pinned_tarball() {
    // The pin, from GitHub: not a mirror a developer's environment names.
    std::env::remove_var("GRH_RELEASE_BASE");
    let catalog = Catalog::load().expect("the shipped catalog loads");
    eprintln!(
        "fetching skills {} from {}",
        catalog.skills_version, catalog.skills_repo
    );
    let bundle = Bundle::fetch(&catalog).unwrap_or_else(|e| {
        panic!("could not fetch or verify the pinned skills tarball (not catalog drift): {e:?}")
    });
    let missing = bundle.missing(&catalog);
    assert!(
        missing.is_empty(),
        "catalog drift: catalog.toml lists what skills {} does not hold:\n{}\nfix catalog.toml or bump skills_version and skills_sha256",
        catalog.skills_version,
        missing.join("\n")
    );
    let unlisted = bundle.unlisted(&catalog);
    assert!(
        unlisted.is_empty(),
        "catalog drift: skills {} holds what no part of catalog.toml lists:\n{}\nlist each in a part, or bump skills_version and skills_sha256 to a release without it",
        catalog.skills_version,
        unlisted.join("\n")
    );
}
