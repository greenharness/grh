---
canonical: skills:docs/plans/2026-12-28-merge-in-turn.md
canonical-plan-id: p-01MAXT5P4XRJ041QQ92M2N2NGA
phases: [2]
status: done
branch: prog/follow-ups/nice-pearl-a-small-pr-starves-while-main-keeps-moving
repos: [grh]
ticket: homelab:follow-ups/nice-pearl-a-small-pr-starves-while-main-keeps-moving
---
# Pin skills 0.41.0 so merge in turn installs

This repository's slice of the canonical plan: grh places the skills release it
pins, so installing v0.41.0 needs grh 0.16.23.

## Code review

- grh: none — a version pin and release notes

## Implementation review

- implementation-review: approve, round 1, no findings. `catalog_tarball` passes: the pinned tarball matches its sha256 and the catalog.
