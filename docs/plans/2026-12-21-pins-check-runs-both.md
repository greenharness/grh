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

A stub `CARGO` (`/tmp/f328stub`) prints its arguments and exits 1 only for `run ...`:

- `make pins-check CARGO=/tmp/f328stub`: printed both `run run --locked --example pins -- check`
  and `run test --locked --test catalog_tarball -- --ignored`; make exited 2 (recipe exit 1). 
- `make pins-check CARGO=true`: exit 0.
- `make pins-check CARGO=false`: both ran, exit 2 (recipe exit 1).
