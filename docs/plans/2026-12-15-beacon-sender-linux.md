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

`cargo test`; a Linux CI run of `grh install beacon-sender` is the next step
after the release.
