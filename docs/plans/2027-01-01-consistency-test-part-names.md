---
status: done
branch: prog/follow-ups/f513-grh-consistency-test-names-each-part
repos: [grh]
adrs: []
ticket: decisions:follow-ups/f513-grh-consistency-test-names-each-part
plan-id: p-01MB78ZP4B7T6SFARY4W9R7VEF
---
# Consistency test part names

## Review panel
📍 grh · 1 phase · 203 words · next: Implement phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-6). ⚠ codex: usage limit until 2027-01-06.
**Verdicts:** 4 approve; 0 carried; words 203 → 203 (×1.00).
👉 **Decide:** none; the programme approval covers it.
**Changed by review:** nothing.

## Picture

```
missing_is_empty_exactly_when_files_for_succeeds
  part      before  after
  e.part    "p"     "p"         (env fixture, unchanged)
  bad       "p"     "no-skill"
  bad_agent "p"     "no-agent"
```

The two local parts of the test get names of their own; the fixture keeps `p`.

## Goal
In grh's `missing_is_empty_exactly_when_files_for_succeeds` (`src/skills.rs`),
the three parts are all named `p`, so a failing assertion does not say which
one broke. Each gets its own name, and each assertion on a part prints it.

## Non-goals
No production code, no test behaviour change, no rename of the `env()` fixture
part `p` (the `remove` tests select it by that name).

## Code review
- grh: lang:rust (backend, unix, tui left out: test-only rename, no code path or output changes)

## Behaviour
The test asserts the same values on the same three parts. The two local parts
are named `no-skill` and `no-agent`. The loop assertion already prints
`part.name()`; the two message assertions print it too.

## Phases
- [x] Phase 1: name the parts and print the name: `src/skills.rs`

## Verification
- `cargo test skills::` passes, with the same test count as before.
  Observed: 12 passed, 0 failed; the diff adds and removes no test.
- Breaking one expected message locally prints the part's name in the failure;
  the break is not committed.
  Observed: breaking the `bad_agent` message panicked with `left == right failed: no-agent`; restored.

## Implementation review
implementation-review: approve-with-changes; phase ticked and results recorded, both fixed (22k, 12 s).
lang:rust: approve; no findings (16k, 8 s).

## Full reviews (reference)
backend, lang:rust, tui, unix: approve, no findings (15-19k tokens, 11-14 s each).
Codex: not run, usage limit.

<!-- panel: repos=grh adds= reviewers=backend,lang:rust,tui,unix body-sha=e9348dbbd15f -->
