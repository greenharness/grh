---
status: done
branch: prog/rnd-ci-rollout/hilly-chick-grh-second-half
repos: [grh, decisions]
adrs: [ADR-0094, ADR-0110, ADR-0111]
ticket: decisions:rnd-ci-rollout/hilly-chick-grh-second-half
plan-id: p-01MARKB78JWECDWMFGKZZ7VPE7
---
# grh's pull requests run mode alone; main posts one main-tests

## Review panel

👉 **Decide:** none — approve if relais's pinned main-tests action may own grh's main status, as it does for six repositories.
📍 grh, decisions · 2 phases · next: Phase 1, grh's `ci.yaml`. Panel: backend, platform (sonnet), codex.
**Changed by review:** `main-tests` also runs on a manual main run; the `rust` job loses `statuses: write`; local `join.py` fixtures cover the failure paths.
**Verdicts:** round 1 two approve-with-changes; round 2 backend approve, platform 1 carried; Codex 1 high applied; words 917 → 1069 (×1.17); remove 0, merge 0.

## Picture

```
 pull request (rnd)              push to main (rnd)
 ------------------              ------------------
 mode: verifies the push         mode: full=true
   gate's signed note            rust (ubuntu, macOS), deny, pinned
   -> push-gate status             manifests, msrv, e2e: the full set
 rust, deny, pinned-manifests,     each rust leg --test.log--> artifact
 msrv, e2e: skipped              main-tests (relais's shared action)
                                   legs + job results -> one status
```

A pull request now runs only `mode`; main runs every job on both platforms,
and one shared job turns the legs and job results into a single status.

## Goal

grh has the `mode` job and posts `greensummit/push-gate`, but every build and
test job still runs on a pull request (`DEFERRED_TO_MAIN` says "nothing"), and
its `greensummit/main-tests` is posted from the ubuntu leg alone: a red macOS
leg, `deny`, `msrv` or `e2e` leaves it green. After this plan a grh pull
request runs only `mode`, and each push to main runs the full set and posts one
`main-tests` that covers every job and both platforms, through the shared
action t03 built (`fredericrous/relais/.github/actions/main-tests`), as the
seven other Rust repositories now do.

Goals served (decisions `docs/programmes/rnd-ci-rollout/map.md`):

- G1: each `rnd` repository's pull requests get `greensummit/push-gate`
  from CI and run no build or test step.
- G2: each `rnd` repository's main runs the full set on every platform and
  posts `greensummit/main-tests`.

## Non-goals

- No mode change (N1); ADR-0111 and `ci.project-mode` are not reopened (N2).
- No `greengate.conf` edit, so no `greengate trust`.
- `sign`, `ci-main-rust` and the release workflow keep their behaviour
  (release `evidence` is f421). The scheduled run keeps running
  `pinned-manifests` alone, and `macos-arm64-weekly.yaml` is untouched.
- No change to the shared action; grh pins the commit the other six callers
  pin, `1d7f0fc`.

## Code review

- grh: backend, platform (unix, tui left out: CI only, no command a person types)
- decisions: none — markdown only: the pointer plan and the ticket's Resolution

## Stock option

The shared action t03 built for the Rust repositories, pinned at the commit
the six other callers pin; greengate's Rust template covers one leg only.

## Behaviour

- `mode`: unchanged but its `DEFERRED_TO_MAIN`, which now names
  `rust (Linux and macOS), deny, pinned-manifests, msrv, e2e`.
- `rust`, `deny`, `msrv`, `e2e`: `needs: mode` and
  `if: needs.mode.outputs.full == 'true' && github.event_name != 'schedule'`;
  `pinned-manifests`: `needs: mode`, `if: needs.mode.outputs.full == 'true'`
  (a scheduled run is full, so the nightly check stays). A maintenance pull
  request still runs everything. The old `!cancelled()` (run the tests even
  when `mode` failed) goes: on an rnd pull request a failed `mode` is the
  answer, and a maintenance one has no step in `mode` that fails.
- `rust` legs: `fail-fast: false`, so one red platform does not cancel the
  other's report. The per-ref `concurrency` group goes: it existed for the
  baseline race, and a replaced pending run left its commit with no status
  (t03's decision). Accepted limit: overlapping main runs that finish out of
  order can leave an older baseline, which skews `new since` / `still failing`
  labels but not the state. Off rnd main, `cargo test` runs as today, keeping the
  `ci-main-rust` skip. On rnd main, every leg runs
  `CARGO_TERM_COLOR=never cargo test --no-fail-fast 2>&1 | tee
  "$RUNNER_TEMP/main-tests/test.log"` under `pipefail`, even after a red fmt
  or clippy, except the ubuntu leg of a tree `ci-main-rust` already signed
  (ADR-0110, a version-only bump): there the leg's `result` says
  `tests=success`, because the signed note is main's own proof that this
  tree's ubuntu suite passed. The macOS leg is never covered by that note and
  always runs. Each leg, under `if: always()`, writes `result` (`tests=`, `job=`) and uploads
  `main-tests-rust-<os>` (`overwrite: true`, 7 days).
- The old in-job labeller (`baseline`, `label`, cache save, POST) goes; the
  `suite_ran` output that `sign` reads stays, set by the ubuntu leg when its
  suite ran and passed. The `rust` job's `permissions` override, with its
  `statuses: write`, goes too: no job that runs tests can post a status.
- `main-tests`: a new last job, `needs: [mode, rust, deny, pinned-manifests,
  msrv, e2e]`, `if: always()` on a push or `workflow_dispatch` on main unless `mode` said
  `maintenance`, `statuses: write`, one step: the shared action with
  `toJSON(needs)` and the legs `rust-ubuntu-latest`, `rust-macos-15-intel`.
  A failed `deny`, `msrv`, `e2e` or `pinned-manifests` shows as
  `<job>: failure` in the status. The first run reads the old
  `failures.json` baseline as none, so its red tests read `new (no baseline)`
  once.

## Phases

- [x] Phase 1 — grh: `.github/workflows/ci.yaml`, `AGENTS.md` (generated block, `greengate agents-md`), this plan
- [x] Phase 2 — decisions: pointer plan, the ticket's Resolution
  (`docs/programmes/rnd-ci-rollout/hilly-chick-grh-second-half.md`)

Rollback: revert grh's pull request.

## Decision log

- 2026-12-26 — The shared action, not grh's own node labeller kept and gated:
  the in-job labeller cannot see the macOS leg or the other jobs, and G2 asks
  for every platform. decided-by: agent (ADR-0080).
- 2026-12-26 — Keep the `ci-main-rust` reuse on the ubuntu leg: it is main's
  own signature of this tree, not the laptop's `pre-push-cargo-test` that t01
  dropped. decided-by: agent (ADR-0080).

## Verification

- `actionlint .github/workflows/ci.yaml` → clean.
- `greengate ci-snippets --check` (6.26.0) → the two `mode` blocks match.
- The grh pull request: its head's `greensummit/push-gate` is `success` and
  `rust`, `deny`, `pinned-manifests`, `msrv`, `e2e` read `skipped`.
- Before the push: run the pinned action's `join.py` locally on fixture
  legs and `needs` payloads shaped as grh's: a macOS-only test failure, a
  failed `deny` with both legs green, a missing leg report, a failed `mode`,
  and the ubuntu leg's `ci-main-rust` reuse (`tests=success`, no log). Each
  failure case lists the leg or job; only the all-green and reuse cases list
  nothing.
- After the merge: main's commit has `greensummit/main-tests` from the new
  job, read from the statuses API with its state, and the run's job
  conclusions read explicitly; `main green` only when every needed job
  passed. A success over a failed, cancelled or skipped needed job, a
  passing main that posts a failure, or a main commit with no status
  reverts the pull request (t02's rollback trigger, extended).
- That main run's artifacts, downloaded: `main-tests-rust-macos-15-intel` and
  `main-tests-rust-ubuntu-latest` each hold `tests=success`, `job=success` and
  a `test.log` with `test result: ok` lines (ubuntu has no log only when its
  job log shows `ci-main-rust` reused; macOS always has one).
- The ticket's acceptance: the pull request runs its own head's workflow,
  and base and head both declare `rnd`, so it is itself the grh pull request
  that shows `push-gate` `success` and no build or test job; the main run
  after it shows `main-tests`.


## Outcome

Checks made before the push. What CI shows after the merge is in the ticket's
Resolution.

| Check | Expected | Actual |
|---|---|---|
| `actionlint .github/workflows/ci.yaml` | clean | clean |
| greengate 6.26.0 `ci-snippets --check` | no difference | 2 blocks match |
| relais run `run-663845ebe9dc5-4509`: grh's `relais.toml` checks (`amont run --stamp cargo-test` among them) on the candidate | every check passes | every check passed; the run's outcome read `accepted` |
| `join.py` at `1d7f0fc`, both legs green | nothing listed, success | 0 ids, success |
| macOS-only test failure | the macOS leg and test | `rust-macos-15-intel:owner::tests::x`, failure |
| `deny` failed, both legs green | `deny` | `deny: failure`, failure |
| macOS leg left no report | the macOS leg, not saved | `rust-macos-15-intel: no report`, cancelled |
| `mode` failed | `mode` and the skipped jobs | both legs `no report`, `mode: failure`, four `skipped`, cancelled |
| ubuntu leg reused `ci-main-rust` (`tests=success`, no log) | nothing listed | 0 ids, success |
| after the merge, grh#104 head `1f6b859`: `greensummit/push-gate` | `success`, no build or test job | `success`; every job but `mode` skipped (run 51919699794) |
| main `110a955`: `greensummit/main-tests` | posted by the new job, read from the statuses API | `success`, "main green"; run 51919782914 concluded `success`, every job `success` |
| that run's leg artifacts | `tests=success`, `job=success`, a `test.log` each | both, 9 `test result: ok` lines each |

Carried into implementation (platform, round 2, low): a manual run on an
already-pushed commit shares the push run's cache key (attempt 1), so its
baseline is not saved; accepted as a limit, as the old labeller had it.
Both limits are named in a `holds-until:` comment above the `main-tests` job.

Accepted (implementation review): a host outage (exit 3) in
`pinned-manifests` on a push to main now shows as `pinned-manifests:
failure` in `main-tests`; the job's comment says a re-run of the failed jobs
posts it again.

## Implementation review

- implementation-review (opus): approve-with-changes, 4 findings fixed (pinned-manifests outage comment, holds-until note, AGENTS.md in Phase 1, Outcome row); deltas approve. 61k, 40k, 15k tokens.
- code-review platform (sonnet): approve, no findings; 47k tokens, 47 s.
- code-review backend (sonnet): approve-with-changes, 1 low fixed (stale labels last until main is green); delta approve. 44k, 13k tokens.

## Full reviews (reference)

- backend (sonnet), round 1: approve-with-changes, 48k, 54 s. 1 dispatch on main stops posting (accepted); 2 verify both legs' artifacts (accepted); 3 concurrency reason wrong (accepted via platform#3); 4 `result`/upload under `always()` (accepted). Round 2: approve, 47k, 10 s. After Codex: approve, 49k, 14 s.
- platform (sonnet), round 1: approve-with-changes, 41k, 64 s. 1 drop the `rust` job's `statuses: write` (accepted); 2 dispatch change unstated (rejected: superseded by backend#1); 3 baseline race is an accepted limit (accepted). Round 2: approve-with-changes, 44k, 17 s; 4 [low] a manual run on a pushed commit shares the push run's cache key (attempt 1), so its baseline is not saved: carried into implementation as an accepted limit.
- codex (high effort): approve-with-changes. 1 [high] verification covered only the happy path: applied as local `join.py` fixtures and an extended rollback trigger.

<!-- panel: repos=grh,decisions adds= reviewers=backend,platform,codex body-sha=861ebbe4d5b8 -->
