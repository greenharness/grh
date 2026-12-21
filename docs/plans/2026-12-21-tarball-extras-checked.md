---
status: active
canonical: decisions:docs/programmes/follow-ups/f330-grh-tarball-extras-unchecked.md
branch: prog/follow-ups/f330-grh-tarball-extras-unchecked
ticket: decisions:follow-ups/f330-grh-tarball-extras-unchecked
---
# Fail on a tarball entry no part lists (f330)

## Goal

The catalog-against-tarball check is two-way: besides failing when a part
lists a skill or agent the pinned tarball lacks, it fails when the tarball
holds a `skills/<name>/` or `agents/<name>.md` that no part lists, so a skill
added upstream is not silently left uninstalled.

## Steps

1. `src/skills.rs`: add `Bundle::unlisted(&Catalog) -> Vec<String>`, naming
   each top-level `skills/<name>/` and `agents/<name>.md` the bundle holds that
   no part's `bundle_skills` / `bundle_agents` lists (sorted, one per entry).
2. Unit test in `src/skills.rs`: unlisted skill and agent are named; a fully
   listed bundle has none.
3. `tests/catalog_tarball.rs`: assert `unlisted` is empty for the pinned
   tarball, with a message to list it in a part or bump the pin. If the real
   pinned tarball holds a deliberately unshipped entry, record it in an
   explicit allow-list in that test with the reason.
4. Run `cargo test` and `cargo test --test catalog_tarball -- --ignored`.

## Verification

- `cargo test --locked` (whole suite): passed, including
  `a_tarball_entry_no_part_lists_is_named`.
- `cargo test --locked --test catalog_tarball -- --ignored`: passed against the
  pinned tarball; it holds no unlisted entry, so no allow-list was added.
