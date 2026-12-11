---
status: active
branch: prog/follow-ups/f52-grh-catalog-matches-pinned-tarball
ticket: decisions:follow-ups/f52-grh-catalog-matches-pinned-tarball
plan-id: p-01M9KKWTHTNPE0KH5Y1HMEG07W
---
# grh tests that a part's catalog matches its pinned tarball (f52)

## Review panel
none — approve if one ignored network test plus Bundle::missing is the right size.
📍 grh · 1 PR · next: land. Panel: backend, rust, tui, unix (sonnet).
**Changed by review:** failure text separates fetch error from drift; CI step `if: always()`; `GRH_RELEASE_BASE` cleared; `missing`/`files_for` consistency test.
**Verdicts:** 4 approve-with-changes; outage on the tarball fetch fails the CI step even on pull requests (carried).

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

## Non-goals
The reverse (tarball entries no part lists) is not checked.

## Code review
- grh: backend, lang:rust (unix and tui left out: no command output changes)

## Verification
- `cargo test` → all pass, including `missing` empty iff `files_for` succeeds.
- `cargo test --locked --test catalog_tarball -- --ignored` on skills 0.31.1 → 1 passed (observed).
- Red proof: the unit test with an absent skill and agent → `p: skills/gone-skill/`, `p: agents/gone-agent.md`.

Files: `src/skills.rs`, `tests/catalog_tarball.rs`, `Makefile`, `.github/workflows/ci.yaml`.
<!-- panel: repos=grh -->
