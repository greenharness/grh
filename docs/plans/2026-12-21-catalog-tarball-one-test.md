---
status: done
branch: prog/follow-ups/f327-grh-remove-var-single-test
repos: grh
ticket: decisions:follow-ups/f327-grh-remove-var-single-test
plan-id: p-01MAC5Z1GX1X0RN839B3RN3H7R
---
# Record the one-test constraint on the tarball test (f327)

## Review panel

👉 **Decide:** none — approve if a comment is the right answer to the ticket (the env-safety alternative is larger and needs an API change in `src/fetch.rs`).
📍 grh · 2 phases · 1 PR · next: add the comment, then the compile check. Panel: backend (sonnet), tui (sonnet), unix (sonnet), language rust (sonnet), codex (gpt-6-astra).
**Changed by review:** the comment text is now given verbatim; the verification checks the comment's presence and the file scope; the claim is stated as compile-only.
**Verdicts:** round 1: 2 approve-with-changes, 2 approve; round 2: backend approve-with-changes; codex approve-with-changes; carried 4; words 192 → 282 (×1.47), the growth is verification fixes the panel called unverifiable; remove 0, merge 0.

## Goal

`tests/catalog_tarball.rs` calls `std::env::remove_var("GRH_RELEASE_BASE")`.
Rust test threads share the process environment, so a second test added to
that file could race the call. The file must say, where the next author
reads it, that it holds exactly one test, and why.

Chosen over making the env handling safe: `GRH_RELEASE_BASE` is read inside
`src/fetch.rs` (`Bundle::fetch` takes only a catalog), so removing the
mutation needs an API change beyond this follow-up.

## Phases

1. Comment only: in `tests/catalog_tarball.rs`, add a comment above the
   `#[test]` that states: the file must hold exactly one test;
   `remove_var` is process-wide and test threads share the environment; a
   second test here would race it. Suggested text, above the `#[test]`:
   `// NOTE: keep exactly one #[test] in this binary. remove_var mutates the process-wide environment and test threads run concurrently, so another test here that reads or writes env would race it. Moving to edition 2024 makes remove_var unsafe: revisit then.`
2. Verify: run `cargo test --test catalog_tarball --no-run` to confirm the
   file still compiles. Do not run the ignored test (it needs the network).

## Verification

- After `git fetch origin`, `git diff --name-only origin/main` and
  `git ls-files --others --exclude-standard` together list only
  `tests/catalog_tarball.rs` and this plan. Observed: both paths, nothing else.
- `cargo test --test catalog_tarball --no-run` exits 0 (run bare, no pipe, and
  read the exit code). Observed: exit 0. This is a compile-only check: the
  comment is documentation and no test enforces it.
- `rg -U -c 'exactly one #\[test\][\s\S]*remove_var[\s\S]*#\[test\]' tests/catalog_tarball.rs`
  prints 1. Observed: 1 (the NOTE says "exactly one #[test]"; that phrase is
  the one to match).

## Non-goals

- No change to `src/fetch.rs` or `Bundle::fetch`.
- No change to the test's behaviour.

## Code review
- grh: backend, lang:rust (no other profile: a one-comment change)

## Implementation review

- implementation-review (opus), tree fcb343cf: approve-with-changes; its medium (Verification named a phrase the comment lacks) fixed, the low findings kept as documentation.
- code-review-backend (sonnet): approve; its low (a comment enforces nothing) named deliberate, as the plan states.
- code-review-language rust (sonnet): approve; confirmed `Cargo.toml` edition 2021, so the 2024 remark is current.

## Full reviews (reference)

- backend (sonnet), round 1: approve-with-changes; 3 low findings, 1 accepted, 2 rejected (one superseded). Round 2 delta: approve-with-changes; 3 low findings carried into implementation.
- language rust (sonnet), round 1: approve-with-changes; 4 findings (2 medium, 2 low), all accepted. Edition 2021 checked in `Cargo.toml:7`.
- tui (sonnet), round 1: approve; no findings.
- unix (sonnet), round 1: approve; 2 low findings, both accepted.
- codex (gpt-6-astra), final read-only review: approve-with-changes; 1 low finding carried into implementation (scope check misses untracked files, so it inspects `git ls-files --others --exclude-standard` as well).
- Carried into implementation: rg check is weak (use a multiline match); wrap the comment over several `//` lines; confirm the crate edition before keeping the 2024 sentence; scope check covers untracked files.

<!-- panel: repos=grh adds=lang:rust reviewers=backend,language:rust,tui,unix,codex body-sha=d1ed265602b8 -->
