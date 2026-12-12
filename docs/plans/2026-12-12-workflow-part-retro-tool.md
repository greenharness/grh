---
status: done
branch: prog/scheduled-retro/t04-move-the-retro
repos: [grh]
adrs: [ADR-0107]
ticket: decisions:scheduled-retro/t04-move-the-retro
plan-id: p-01M9M0YAXTPD7XBAFBSD2V8WFE
---
# The workflow part gains the retro tool

## Review panel

👉 **Decide:** none — approve if the workflow part should carry the retro tool at skills v0.37.0.
📍 grh · 1 phase · 1 PR · next: Phase 1. Panel: backend (sonnet); codex: skipped in a programme run.
**Changed by review:** the Linux outcome, the re-run and uninstall checks and the version are stated.
**Verdicts:** approve-with-changes in rounds 1 and 2; 3 carried; words 226 → 332 (×1.47); remove 0, merge 0.

📄 Full reviews: [workflow-part-retro-tool.reviews.md](2026-12-12-workflow-part-retro-tool.reviews.md)

## Picture

```
catalog.toml  workflow 0.2.0
  [part.tool] retro-weekly, released by skills v0.37.0
  grh install workflow
    -> fetch retro-weekly-0.37.0-<target>.tar.gz, check its sha256
    -> run `retro-weekly install` (writes the Monday launchd job)
skills pin: 0.31.1 -> 0.37.0 (same release, same sha256 check)
```

The picture shows what `grh install workflow` now does beyond placing files.

## Goal

`grh install workflow` installs the weekly retro and its schedule from the
skills release, with no dotfiles copy.

## Non-goals

- A grh release (a separate step) and the dotfiles removal (its own PR).
- A grh manifest format change: the existing `[tool]` entry is enough.

## Code review

- grh: none — the change is catalog data and a changelog note, no code.

## Behaviour

- The `workflow` part's version is 0.2.0 and it carries `[part.tool]`
  `retro-weekly`, pinned by the sha256 of each target's tarball from the
  skills v0.37.0 release; its `[part.tool.machine]` runs `install`,
  `uninstall` and `status` (JSON `state`) and requires `jq`.
- On Linux the tool's `install` writes nothing and exits 0, and its `status` stays `present` (skills v0.37.0), so `grh install workflow` completes with the bundle placed and no schedule.
- The part stays at 0.2.0, which no grh release has carried yet.
- `skills_version`/`skills_sha256` move to v0.37.0, so the retro skill and
  the tool come from one release.

## Phases

- [x] Phase 1 — the pin: `catalog.toml`, `CHANGELOG.md`

## Implementation review

- implementation-review (opus): approve-with-changes, one low finding: say in the catalog comment that the four per-target sha256 agree because one script is packed (deliberate: the skills release notes and `SHA256SUMS` already show it, and a comment edit would change the reviewed tree).

## Verification

- `cargo test` → exit 0, all suites pass, including the catalog-against-tarball test on the
  0.37.0 bundle (observed twice; a first run during a full disk failed on "No space left").
- Scratch-HOME `grh install workflow --yes` with the built binary → exit 0; it placed
  `~/.local/bin/retro-weekly`, ran its install, wrote the plist; `status` → `{"state":"present"}`.
  A second install → exit 0, plist byte-identical. `retro-weekly uninstall` → `status` →
  `{"state":"absent"}`. `RETRO_OS=Linux retro-weekly install` → exit 0, nothing written;
  `status` → `{"state":"present","scheduled":false}`.
- Not run: `grh install workflow --yes` on a Linux host (none at hand).

<!-- panel: repos=grh reviewers=backend body-sha=e85be1accd03 -->
