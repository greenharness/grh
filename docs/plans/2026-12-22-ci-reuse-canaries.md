---
status: active
branch: prog/follow-ups/f343-github-template-families-canaries
canonical: decisions:docs/plans/2026-12-22-ci-reuse-canaries.md
canonical-plan-id: p-01MAE7C587QCGNPDAFTN5JEDMD
phases: [1, 3]
ticket: decisions:follow-ups/f343-github-template-families-canaries
---
# CI reuse canaries, Rust and Go (grh)

grh is the Rust CLI canary: main signs `ci-main-rust`, and a version-only
bump reuses it through greensummit's version form. The plan is in decisions.

## Code review
- grh: platform (backend, lang:rust, unix, tui left out: only CI YAML, a signer line and a spec change, no Rust or CLI output)

## Release (phase 3)
v0.16.18, version-only: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` (and this note, whose content the version form leaves out). Base `0b733a8` carries a `ci-main-rust` note with `canon-version`.
- release bump: implementation-review approve-with-changes (changelog wording fixed), delta approve. 64k, 82 s.
