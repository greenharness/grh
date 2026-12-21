---
status: active
canonical: decisions:docs/programmes/follow-ups/f328-grh-pins-check-stops-at-first-failure.md
branch: prog/follow-ups/f328-grh-pins-check-stops-at-first-failure
ticket: decisions:follow-ups/f328-grh-pins-check-stops-at-first-failure
---
# Make `make pins-check` run both checks before it exits (f328)

## Goal

A failed manifest check no longer hides the tarball check: one run reports both.

## Change

In `Makefile`, `pins-check` runs the manifest check and the tarball check in one
recipe shell, records a failure of either, and exits 1 at the end if any failed.
Both outputs are printed. No other target changes.

## Verification

`make -n pins-check` shows the recipe; with the first command replaced by `false`
(`make pins-check CARGO=...` stub) the second still runs and the target exits 1;
with both passing it exits 0.
