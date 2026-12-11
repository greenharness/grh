---
status: active
branch: prog/follow-ups/f52-grh-catalog-matches-pinned-tarball
ticket: decisions:follow-ups/f52-grh-catalog-matches-pinned-tarball
---
# grh tests that a part's catalog matches its pinned tarball (f52)

No test compares the skills and agents `catalog.toml` lists for a part with
what the pinned skills tarball holds; 0.6.0 was checked by hand. A drifted
catalog installs less than it says (`Bundle::files_for` fails at install).

## Decision
- `Bundle::missing(&self, catalog) -> Vec<String>`: every `skills/<name>/` or
  `agents/<name>.md` a part lists that the bundle lacks, as `part: path`.
  `files_for` stays the install path.
- Unit tests on a fixture tarball: complete → empty; a missing skill and a
  missing agent are each named.
- `tests/catalog_tarball.rs`, `#[ignore]` (needs the network, like
  `pins-check`): fetches the pinned tarball with `Bundle::fetch` (sha256
  verified) and asserts `missing` is empty for the shipped catalog.
- `make pins-check` and CI's pins job also run it
  (`cargo test --locked --test catalog_tarball -- --ignored`).

## Verification
`cargo test`; the ignored test run against the real 0.31.1 tarball; red proof
by renaming a catalog skill.
