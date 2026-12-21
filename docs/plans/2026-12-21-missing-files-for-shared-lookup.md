---
status: active
canonical: decisions:docs/programmes/follow-ups/f329-grh-missing-files-for-shared-lookup.md
branch: prog/follow-ups/f329-grh-missing-files-for-shared-lookup
ticket: decisions:follow-ups/f329-grh-missing-files-for-shared-lookup
---
# One lookup for `missing` and `files_for` (f329)

## Goal

`Bundle::missing` and `Bundle::files_for` call one private lookup for a part's
skills and agents, so the consistency test guards a single code path. Messages
and output order stay as they are.

## Steps

1. In `src/skills.rs`, add `lookup(&self, part)` returning the files found and
   the absent `skills/<n>/` / `agents/<n>.md` paths.
2. `missing` formats `part: <path>` from it; `files_for` fails on the first absent path.
3. Run `cargo test skills::` and clippy.

## Verification

- `cargo test skills::`: 9 passed, 0 failed (observed). The consistency test
  now also pins `files_for`'s error text for a missing skill and agent.
- `cargo clippy --all-targets`: clean (observed).
