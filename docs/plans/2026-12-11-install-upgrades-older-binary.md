---
status: active
branch: prog/blue-factory/t84-grh-reinstall-upgrades-part
ticket: blue-factory:blue-factory/t84-grh-reinstall-upgrades-part
---
# grh install upgrades a part whose placed binary is older (t84)

`grh install beacon-sender` kept the placed 0.1.1 binary though the catalog
pinned 0.1.2, and only uninstall then install replaced it (dropping the
sender's unsent queue) and left the machine step undone.

## Decision

- The receipt's `binary-placed` row records the release `version` it was
  fetched at (optional, skipped when empty; rows from older grh have none).
- `Run::binary`: a row grh placed, at its recorded name, whose version is
  older than the pin (or unrecorded) is fetched again over itself, skipping
  the PATH adoption that would otherwise take the old file. A recorded version
  equal to or newer than the pin, an adopted binary, stays.
- The machine and repo integrations then run their install again (the
  existing `refresh_integration` path), so the part is complete without an
  uninstall.

## Verification

Tests: an install over a placed binary recorded at 0.9.0 replaces it, reruns
the tool install, never uninstalls, records 1.0.0; one recorded at 2.0.0 is
left; a unit test of the version order.

## Code review

- grh: lang:rust
