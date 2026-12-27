---
canonical: skills:docs/plans/2026-12-27-plan-review-calls-the-verbs.md
canonical-plan-id: p-01MAV18YW74Y11ENXJ0NFNNGMA
phases: [1]
status: done
branch: chore/pin-skills-0.40.0
repos: [grh]
ticket: decisions:mechanical-verbs/t15-seat-prompt-prose-cut
---
# Pin skills 0.40.0 so the plan-review verbs install

This repository's slice of the canonical plan: grh places the skills release it
pins, so installing v0.40.0 needs grh 0.16.22 with the version, the checksums
and the changelog section.

## Verification

- `make pins-check` → every pin and the tarball listing match → exit 0.

## Code review

- grh: none — version, checksum and changelog lines, no code
