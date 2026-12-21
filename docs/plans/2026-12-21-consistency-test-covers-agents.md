---
status: active
canonical: decisions:docs/programmes/follow-ups/f326-grh-consistency-test-covers-agents.md
branch: prog/follow-ups/f326-grh-consistency-test-covers-agents
ticket: decisions:follow-ups/f326-grh-consistency-test-covers-agents
---
# Pin `missing` to `files_for` for a missing agent (f326)

## Goal

The test that pins `Bundle::missing` to `files_for` also fails when a catalog
agent (`agents/<name>.md`) is absent from the pinned tarball, so a drift in the
agent branch cannot pass.

## Steps

1. In `src/skills.rs`, extend `missing_is_empty_exactly_when_files_for_succeeds`
   with a part that lists a present skill and an absent agent.
2. Run `cargo test skills::`.
