---
status: active
canonical: blue-factory:docs/programmes/blue-factory/t92-beacon-sender-linux.md
branch: prog/blue-factory/t92-beacon-sender-linux
ticket: blue-factory:blue-factory/t92-beacon-sender-linux
---
# Pin beacon-sender 0.2.0, which installs on Linux (t92)

## Goal

G2: beacons from every machine that sends events, Linux included.

## Change

Release grh 0.16.15 with the `beacon-sender` part at v0.2.0 (greenharness/beacon-sender
PR 4, tag v0.2.0): the four sha256s of its release tarballs, and the catalog
comment that said "macOS only" now says systemd on Linux. Still experimental,
so `grh install --all` leaves it out.

## Verification

- Input: `shasum -a 256` of the four v0.2.0 release tarballs, downloaded with
  `gh release download`. Expected: the four values in `catalog.toml`. Actual:
  aarch64-apple-darwin 0230073f, x86_64-apple-darwin ac7d80a3,
  aarch64-unknown-linux-gnu 00c38d29, x86_64-unknown-linux-gnu f4e6ad32
  (first eight hex digits; each equals its catalog entry).
- Input: `cargo test` at the release commit (the catalog tests that every tool
  part pins its four targets and that `beacon-sender` stays experimental).
  Expected: all pass. Actual: all pass (greengate run, exit 0).
- After the release: a Linux CI run of `grh install beacon-sender`.
