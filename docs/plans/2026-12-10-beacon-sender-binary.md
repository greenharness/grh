---
status: active
canonical: blue-factory:docs/plans/2026-12-10-beacon-sender-binary.md
phases: [2]
branch: feat/beacon-sender-part
ticket: blue-factory:blue-factory/t74-beacon-sender-binary
canonical-plan-id: p-01M9GRHXSS4R8T5NA6FNZZRB7S
---
# Build the beacon-sender binary, ship it in grh (t74), Phase 2

This repository carries Phase 2 of the canonical plan in blue-factory. It
adds the experimental `beacon-sender` part to `catalog.toml`, pinned to
`greenharness/beacon-sender` v0.1.1 (see the canonical Decision log for
why not v0.1.0). It also adds two tests that prove
`install --all` never reaches an experimental part, which ADR-0101 relies
on.

## Code review

- grh: lang:rust (backend, platform, unix, tui, architect left out: one catalog entry and two tests, no code path changes)
