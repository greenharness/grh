# Changelog

What an upgrader gets, in sentences. The release workflow refuses a tag whose
section is missing here.

## Unreleased

## v0.16.23

- The skills pin moves to v0.41.0 (was v0.40.0), and `retro-weekly` moves to
  0.41.0. Run `grh install greengate workflow` to place them.
- `merge-when-green` merges in turn: a green PR whose base moved waits in a
  line kept on the remote, without CI, then rebases once and merges. The line's
  push needs greengate 6.27.0 or later, and grh still pins an older one:
  upgrade greengate first. Without it the skill works as before.

## v0.16.22

- The skills pin moves to v0.40.0 (was v0.39.0), and `retro-weekly` moves to
  0.40.0. Run `grh install greengate workflow` to place them.
- `plan-review` calls `greenbelay plan-panel --write-comment`, `--seats` and
  `plan-review section` instead of hand-assembled comments and prompts; it
  needs greenbelay 6.34.0 or later, and grh still pins 6.2.0: upgrade
  greenbelay first.
- `merge-when-green` no longer merges through `greengate ship`, and caps how
  often it restarts when the head moves.

## v0.16.21

- The skills pin moves to v0.39.0 (was v0.38.4), and `retro-weekly` moves to
  0.39.0 (was 0.37.0). Run `grh install greengate workflow` to place them.
- `worktree-sweep` and `retro-weekly` read greenlift's names beside relais's
  (the state directories and the command), ahead of relais's rename.
- `worktree-sweep` now keeps a worktree when `greenbelay board` or relais
  cannot say whether a session holds its ticket.
- `retro-weekly` stops a session's review after 20 minutes, and its
  notification counts the sessions that failed. `RETRO_SESSION_TIMEOUT`, in
  seconds, changes the limit for a `retro-weekly run` from a shell; the Monday
  job does not read your shell's variables.
- A `retro-weekly` that grh did not place (reported as `adopted`), or that
  changed since grh placed it, is left as it is: update or remove that copy
  first.
- `tag-release` says which commit to tag: the pull request's merge commit.

## v0.16.20

- `grh install` and `grh uninstall` now leave alone a skill or agent file that
  holds a `greenlift:begin` line, as they already do for `relais:begin`. They
  report it as `carries the mark greenlift:begin, so it belongs to another
  tool`, and `--replace` does not override this. relais will be renamed to
  greenlift; there is nothing to run after upgrading.

## v0.16.19

- The skills pin moves to v0.38.4 (was v0.38.3). When a pull request falls behind
  its base, the merge-when-green skill no longer counts a rebase where only the
  base moved toward its 3 rounds: it retries, and after 10 such rounds it stops
  with a `WAIT:` line. It and tag-release now wait for checks with
  `greengate ci wait`. Run `grh install greengate` to place them.
  `greengate ci wait` needs greengate 6.22.0 or later, and grh still pins
  4.11.0: upgrade greengate first.
- In the `workflow` part, browser-check says what to do with a page behind a
  login, and worktree-task compares screenshots before opening them. Run
  `grh install workflow` to place them.

## v0.16.18

- No change to the installed parts or commands. The project's own CI now
  fails when the pinned skills tarball holds a skill or agent the catalog
  does not list.

## v0.16.17

- The skills pin moves to v0.38.3 (was v0.38.2). The merge-when-green skill reads a
  draft PR with no checks: it runs `gh pr ready` and reads the checks again, or
  reports the draft. Run `grh install greengate` to place it.

## v0.16.16

- The `workflow` part now pins the skills release v0.38.2 (was v0.38.1). The
  worktree-sweep skill reads the forge client certificate from
  `SSL_CLIENT_CERT` instead of `SWEEP_FORGEJO_CERT` and `SWEEP_FORGEJO_KEY`.
  Run `grh install workflow` to place it. Set `SSL_CLIENT_CERT` to the PEM
  holding the certificate and key, and drop the two old variables.

## v0.16.15

- Updates the `beacon-sender` part to v0.2.0. It now installs on Linux: the
  collector runs as a systemd user unit, and `grh install beacon-sender` works
  there as it does on macOS. It needs a systemd user session. Run
  `grh install beacon-sender` again to get it.

## v0.16.14

- The `workflow` part (0.2.0) now carries the weekly retro as its tool, from
  the skills release v0.37.0: `grh install workflow` places `retro-weekly` and
  runs its `install`, which writes a Monday 08:57 launchd job on macOS (elsewhere
  it writes nothing and succeeds). It replaces the retro script and job that
  lived in your dotfiles: remove those, or two retros run on Monday. The skills
  pin moves from 0.31.1 to 0.38.1.
- Skills 0.38.1: `worktree-sweep` removes a clean worktree whose work is
  already on origin/main once its HEAD has been still for 30 minutes, not
  24 hours (greenharness/skills#82), and keeps a worktree whose programme
  ticket holds a live relais claim (greenharness/skills#77) in every repo:
  a board row with no path no longer switches that check off for the whole
  repo (greenharness/skills#83).

## v0.16.13

- `grh install <part>` now upgrades a part whose binary grh placed at an older
  release than the catalog pins: it fetches the pinned binary over the old one
  and runs the part's machine step again, with no uninstall, so a sender's
  unsent queue survives. A binary you edited, or one at a newer release, is
  left alone and reported. A part installed by an older grh is fetched once
  to record its version.

## v0.16.12

- Updates the `beacon-sender` part to v0.1.2. When the beacon endpoint is on
  your LAN, macOS Local Network privacy stopped the launchd collector from
  reaching it ("no route to host"). Installing now also loads a small relay
  agent, `com.greenharness.beacon-relay`, which forwards through Apple's `nc`;
  TLS stays end to end. Run `grh install beacon-sender` again to get it.

## v0.16.11

- Adds the experimental `beacon-sender` part (greenharness/beacon-sender
  v0.1.1). `grh install beacon-sender` installs it by name only. It sends
  greenbelay's beacons to the endpoint in `BEACON_SENDER_ENDPOINT`, which is
  ADR-0101's opt-in route. `grh install --all` leaves it out, and two new
  tests check that `--all` never reaches an experimental part.

## v0.16.10

- Pins skills 0.31.1 (was 0.31.0). In a programme, the worktree-task Handoff,
  merge-when-green and tag-release end a driver with the drive line
  `resume <repo> <slug> drive: <ids>` instead of claiming one ticket with
  `relais programme next --claim`; a session a driver started reports and
  skips the claim (greenharness/skills#70).

## v0.16.9

- Pins skills 0.31.0 (was 0.30.0). Rules that lived only in memory notes now
  ship in the skills: tag-release lints at the version CI uses and keeps
  dependency checks at release; worktree-task leaves a worktree's directory
  before removing it, forbids `cp -r` of a worktree, stops builder forks at
  F4 and keeps plan code spans on one line; code-review-language flags
  blanket lint suppressions; code-review-react checks that tests select by
  role; merge-when-green may delete a stale untracked `AGENTS.md` that blocks
  a fast-forward (greenharness/skills#65, #66).

## v0.16.8

- Pins skills 0.30.0 (was 0.29.0). worktree-sweep no longer kills
  `git worktree remove` at 120 s (which left large worktrees half-deleted),
  finishes a removal a killed git interrupted, never acts on a worktree that
  lost its own `.git`, and handles watchman cookie files
  (greenharness/skills#64).

## v0.16.7

- Pins skills 0.29.0 (was 0.28.0). worktree-task reads `greenbelay board`
  whole, a plan that resolves a programme ticket carries
  `ticket: <map-repo>:<programme>/<id>`, and Land the plan claims that
  ticket before the plan commit (greenharness/skills#63).

## v0.16.6

- Pins skills 0.28.0 (was 0.27.1). The plan-review and code-review seats
  prefer sonnet and their launchers pass it; implementation-review and
  interface-review stay on opus. browser-check prefers sonnet too. Every
  agent still says `model: inherit`, so a root on another provider runs them.

## v0.16.5

- Pins skills 0.27.1 (was 0.27.0). merge-when-green reads mergeStateStatus
  when a PR lists no checks, so a conflicting PR is named instead of waited
  on for a runner that never starts.

## v0.16.4

- Pins skills 0.27.0 (was 0.26.0). merge-when-green has a docs-only
  exemption: a PR that changes only docs/ or root *.md, in a repository with
  no CI, merges without a check poll. An agent merges with a merge commit,
  not a squash.

## v0.16.3

- Pins skills 0.26.0 (was 0.25.0). worktree-task now says a rebase starts no
  new implementation review: the push decides whether the earlier pass
  carries, and a refusal naming the review sends the session back to it.

## v0.16.2

- Pins skills 0.25.0 (was 0.24.0). worktree-task's "File the inbox" step
  numbers a filed ticket from the highest id on fetched `origin/main` plus
  one, and renumbers on a refused or warned number before the push.

## v0.16.1

- Pins skills 0.24.0 (was 0.22.0). worktree-task's Handoff gains step 0:
  the session stops the agents, background shells and Monitors it left
  running before it prints the clear line, since a `/clear` leaves them
  running; the size boundary sweeps too. Skills 0.23.0 names greentopo and
  greenspotter, the tools' new names.

## v0.16.0

- The `decisions` part installs greentopo 2.0.0 from `greenharness/greentopo`
  (was aval 1.12.0 from `fredericrous/aval`), and the `conform` part installs
  greenspotter 0.20.1 from `greenharness/greenspotter` (was adr-lint 0.17.0).
  `grh audit` reports the `greentopo` binary and its MCP server, with no
  fallback to the old names (ADR-0072, ADR-0074).

## v0.15.0

- `grh audit` no longer reads the retired `@duro-app/` scope: a repository
  whose `package.json` depends only on `@duro-app/*` audits as "no greenrack
  dependency", and the `design` part is not recommended for it. The
  `@greenharness/greenrack-*` rule is unchanged. `grh audit --json` no longer
  emits the `dep:@duro-app/` key in `signals`.

## v0.14.5

- Pins skills 0.22.0 (was 0.21.0). The review agents keep `model: inherit`
  and declare `preferred-model: opus`; `agent-model-fallback` marks a
  fallback launch of such an agent with a `model-fallback:` first line.

## v0.14.4

- Pins skills 0.21.0 (was 0.20.0). worktree-task gains a programme-run case
  (ADR-0080): a ticket agent started by a programme driver plans and reviews
  in its own transcript with no ExitPlanMode, runs F4b itself (greenbelay
  6.7.0 counts a review from a side transcript at the push), and holds a UI
  ticket that has no `evidence:` preview.
- `url` 2.5.9 (was 2.5.8, through `ureq`) for RUSTSEC-2026-0592, a stack
  overflow in `Url::origin()` on nested `blob:` URLs.

## v0.14.3

- Pins skills 0.20.0 (was 0.19.0). `retro` gives each candidate one `Cause:`
  from a fixed list (greenbelay rule names, `relais:` causes copied from
  relais's cause query, nine agent-behaviour causes, or `unlisted`) and a
  `Target:` line with the cause's count, denominator and recount command.
  Step 4 appends a deduplicated tally to `~/.claude/retro/causes.tsv`, with a
  `__reviewed__` line per session read.

## v0.14.2

- Pins skills 0.19.0 (was 0.18.1). The `browser-check` agent's brief may carry
  the `<<<TREE repo=… sha=…>>>` line that `greenbelay tree-sha --block` prints;
  its report keeps `browser:` first and `url:` second, and an unreachable page
  is the one line `unreachable: <url>`. greenbelay 6.6.0's `push-browser-check`
  rule reads that report as the proof that a UI push's tree was checked.
  `worktree-task` F2 passes the block and runs the check again when the tree
  changes; F7 takes one tree block at its start so a commit's screenshots and
  its browser-check share one `attestations/<sha>/` directory.

## v0.14.1

- Pins skills 0.18.1 (was 0.18.0). The Handoff step of `worktree-task`,
  `merge-when-green` and `tag-release` now says that the backticks around the
  prompt in ``safe to /clear; next: `<prompt>` `` are part of the line, and it
  shows the whole programme line with them. A session that dropped them ended
  with a line clear-relay could not read, so it never cleared.

## v0.14.0

- Pins skills 0.18.0 (was 0.17.0). The `browser-check` agent no longer stops
  when chrome-devtools MCP is missing: it falls back to Playwright through the
  new `browser-check-runner` skill (a committed Node runner, pinned
  `playwright@1.60.0`, one JSON report), then to Claude in Chrome for pages on
  this machine only. The workflow part installs `browser-check-runner`. Its
  report's first line names the browser and whether it ran in your profile.

## v0.13.0

- Pins skills 0.17.0 (was 0.16.0). In a programme, the Handoff step of
  `worktree-task`, `merge-when-green` and `tag-release` names one ticket that
  no other session holds: it runs `relais programme next --from
  <repo>:<programme> --claim` (relais 0.71.0) and prompts
  `resume <repo> <programme> <ticket>: <gist>`. When nothing is left the
  session parks with `safe to /clear; parked: next due <date>`, which the
  clear-relay plugin does not submit. Without relais it names the map's own
  next ticket, or parks.

## v0.12.0

- Pins skills 0.16.0 (was 0.15.0) and adds `create-verify-skill` to the
  `workflow` part: it writes a repository's own `verify-<app>` skill by
  investigating how the app starts and is driven, then runs it once.
  `worktree-task` F2 follows a repository's `verify-*` skill when it has
  one, and the preview guide's first step carries a `Sign in:` line.

## v0.11.1

- Pins skills 0.15.0 (was 0.14.0): `worktree-task` F7 cold-loads the
  preview in an isolated browser context before asking for approval, fixes
  a login wall on the running preview, and asks the person only when it
  cannot; the guide's "Try it" step names the sign-in the page needs.

## v0.11.0

- The part `design` is now the greenrack design system: `grh audit`
  recommends it for a `package.json` that depends on
  `@greenharness/greenrack-*`, and still on the old `@duro-app/` scope
  (which names itself as old). It installs from an unpacked manifest.
- `grh uninstall` restores a backup whose parent directory was pruned: it
  recreates the directory, copies through a temporary file and renames it,
  and keeps the backup, naming the command to run, when that fails.

## v0.10.1

- Pins skills 0.14.0 (was 0.13.0): `merge-when-green` gains step 7, the
  handoff after the merge that ends the work, also when no `worktree-task`
  finish ran.

## v0.10.0

- The part `attest` is now `greensummit` (ADR-0073): git-attest became
  greensummit in `greenharness/greensummit`. `attest` stays an alias, so
  `grh install attest` installs greensummit with a notice, and its CI file
  uses `greenharness/greensummit@v2` (part version 0.2.0, for the new file
  content). The file stays `workflows/attest.yml`.
- Pins greengate 4.11.0 (was 4.10.0): it signs and reads its attestations
  under greensummit 2.0.0's names (`refs/notes/greensummit`).
- Pins greenbelay 6.2.0 (was 6.1.0): its readers follow the same names.

## v0.9.0

- Pins greengate 4.10.0 (was 4.0.0): among the releases between,
  `greengate land --detach` runs a land as a worker that writes a receipt and
  returns at once, and `greengate land --wait <receipt>` follows it to its
  verdict.
- Pins greenbelay 6.1.0: the land guard reads the detached land and its wait,
  the retry check defers a running receipt, and the new `land-detached` rule
  (advise) points a foreground land near the Bash tool's timeout to
  `--detach` and Monitor.

## v0.8.1

- Pins skills 0.13.0: worktree-task gains a Handoff section. At a boundary,
  with nothing of the session in flight, the agent files its follow-ups from
  the repository's inbox as tickets, writes the handoff into the plan or the
  programme map, and ends with ``safe to /clear; next: `<prompt>` ``, which the
  clear-relay plugin reads. tag-release hands off after its sweep.
- The greenbelay pack is vendored.

## v0.8.0

- **greenpiste is now greenbelay** (ADR-0071). The part is named
  `greenbelay` (`grh install greenbelay`; `guardrails` still answers), and
  grh pins greenbelay 6.0.0, which installs one binary: no `greenpiste` or
  `amont-agent` copy. A receipt naming the part greenpiste is not matched:
  machines that had it are switched once outside grh.
- Pins skills 0.12.0: the skills name greenbelay's commands, paths, keys and
  environment variables, with the greenpiste version gates removed.

## v0.7.2

- Pins greenpiste 5.1.0: a plan's `### 🧑 Your steps` block under `## Phases` lists the actions only the person can run, and `plan-panel` counts them as `steps:N` (after `words`, before `merge-candidates`).
- Pins skills 0.11.0: the plan template carries the `🧑 Your steps` block, `worktree-task`'s finish ends its report with those steps, and `plan-review` reads `steps:` apart from `person:`.

## v0.7.1

- Pins greenpiste 5.0.1: after the 5.0.0 migration `migrate`, `install` and `doctor` name the `claude plugin` commands that bring Claude Code's own plugin registry onto `clear-relay@greenpiste` (greenpiste never writes the registry or runs `claude`), and `doctor` reports a stale registry as a failing finding.

## v0.7.0

- Pins greenpiste 5.0.0: it writes only its own data names (`~/.claude/greenpiste`, `GREENPISTE_*` variables, `greenpiste.*` git keys, `clear-relay@greenpiste`) and migrates a machine once, the first time any command runs after the upgrade, without ever blocking a hook. `greenpiste migrate --dry-run` says what it would do and `greenpiste migrate --reverse` undoes it. Claude Code's own plugin registry is not migrated yet: if `claude plugin list` still shows `clear-relay@amont-agent`, run `claude plugin marketplace add ~/.local/state/greenpiste/claude-marketplace` and `claude plugin install clear-relay@greenpiste`, or `greenpiste install --write` after that.
- Pins skills 0.10.0: worktree-task, plan-review, retro and browser-check name `~/.claude/greenpiste`, `GREENPISTE_PLAN_ROOT` and the `greenpiste.*` git keys. Run `grh install workflow` once after upgrading.

## v0.6.2

- Pins skills 0.9.0: plan-review names the plan id that greenpiste 4.3.0 writes into each plan, reads the `counts=` field on its first line, and carries the counts on the 📍 line; worktree-task copies `plan-id:` into the landed plan. Run `grh install workflow` once after upgrading.

## v0.6.1

- Pins skills 0.8.0: the plan panel's backend seat asks which phases and safeguards to remove or merge, and a review round that grows the plan past ×1.25 turns its additions into one decision for the person. Run `grh install workflow` once after upgrading.

## v0.6.0

### Changed

- Pins skills 0.7.0: commands, hook messages and version notes name greenpiste (it was amont-agent until 4.0.0). Run `grh install workflow` once after upgrading.
- Pins greenpiste 4.0.1 from its shipped manifest (was the catalog's
  amont-agent 3.23.1 entry). The binary is `greenpiste`; the manifest's
  `bin_aliases` has grh place `amont-agent` beside it as a copy, so hook
  entries written for the old name keep firing. On a machine where grh placed
  `amont-agent` before, `grh install greenpiste` fetches greenpiste, refreshes
  the hook integration to the new path and rewrites its recorded undo.
- **greengate is pinned at 4.0.0.** grh reads greengate's own published
  manifest instead of a copy in its catalog, so `grh install greengate` places
  the `greengate` binary (it placed `amont` 2.3.1 before). Run
  `grh install greengate` once after upgrading.

### Added

- A manifest may declare `[tool] bin_aliases`: grh places a byte-identical copy
  of the binary under each alias beside it, records it in the receipt,
  refreshes a copy it placed, keeps and reports a file of that name it did not
  place, and removes its copies on uninstall.
- A placed binary whose file name is no longer the part's `bin` is replaced on
  the next install, and a grh-owned integration that recorded the old path is
  run again and its recorded install and undo commands rewritten. An adopted
  integration is left alone and the command is reported.

### Fixed

- A pinned part keeps its place in the catalog: `grh audit` and the install
  checklist list parts in the order the catalog declares them, so pinning a
  part no longer moves it to the end of the list.
- A catalog with pinned copies builds: the generated table of copies used a
  slice that a `const` refuses.

## v0.5.0

### Added

- **Pinned manifests.** A part whose repository ships its own
  `greenharness.toml` can be a `[[pinned]]` entry in the catalog (repo, tag,
  sha256); its copy is built into grh and checked at load, with no network.
  No part is pinned yet, so grh behaves as 0.4.0. Maintainers pin a release
  with `cargo run --example pins -- pin`, and CI re-checks every pin.

### Changed

- Pins skills 0.6.0: the workflow part gains the `browser-check` agent. It runs one browser check (Chrome DevTools) on haiku and returns measured facts and screenshot paths filed under `attestations/<sha>/`, so screenshots stay out of the calling session; `worktree-task` F2 routes UI verification through it. Run `grh install workflow` once after upgrading.
- **`Catalog` no longer implements `Deserialize`.** Build a catalog with
  `Catalog::parse` or `Catalog::parse_with`, which resolve pins and run the
  catalog's checks.

## v0.4.0

### Added

- **A bare `grh install` opens a checklist** on a terminal (stdin, stdout and
  stderr all terminals, `TERM` not `dumb`), pre-ticked with what `grh audit`
  recommends, plus a line to also set up this repository. `enter` prints the
  equivalent `grh install …` command, then the usual plan and
  `Proceed? [y/N]`. Off a terminal, or on one under 8 rows or 40 columns,
  it lists the parts and exits 2 as before.
- **Experimental parts.** `[extension] experimental = true` (needs
  `harness = ">=0.4"`) marks a part as an experiment: never pre-ticked, left
  out of `grh install --all` and of audit's install line (its row keeps its
  verdict; `--json` lists it under `experimental`). It installs by name or
  ticked. router (relais) is the first.
- Exit codes 129 and 143: the terminal hung up, or grh was terminated, while
  the checklist was open.

### Changed

- **`grh install --all` no longer installs router**; it names what it left
  out. Install it with `grh install router`.
- **grh answers to harness 0.4.** A manifest whose requirement excludes 0.4
  (`harness = "^0.3"` or `"0.3"`) is now refused; `>=0.3` still matches. A
  part may not need an experimental one.
- Audit's warnings for a status query with no answer and a failing
  `git config --get` name the command to run.

To go back: `GRH_VERSION=v0.3.0 sh install.sh`; receipts are unchanged.

## v0.3.0

### Changed

- **Breaking: `grh audit --json` has a new shape.** It carries `"schema": 2`,
  `signals` and `install` (a command string, or `null` when nothing is
  recommended). `profile`, `profile_parts`, `extras`, `claude` and `duro` are
  gone. Rows use the catalog's part names (`greengate`, `greenpiste`).
- **Audit is data.** Each part's manifest carries `[[recommend]]` and
  `[[conflict]]` rules and `catalog.toml` carries the path lists, so audit
  names no tool. These keys need `harness = ">=0.3"`; grh's harness is 0.3.
- **Profiles are removed.** `grh install solo` (or `team`, `full`) exits 2
  with a hint naming the parts it used to install. `grh install --all`
  installs every published part (off a terminal it needs `--yes`); a part
  whose `needs` failed is skipped and named, and the run exits 1.
- **Skills are placed only when the part's binary is present.**
- `grh audit | head -1` ends quietly with exit 0.
- The test that grh names no tool now scans every source file, and CI runs it
  as its own step.

Receipts are unchanged, so 0.2.0 reads what 0.3.0 wrote. To go back:
`GRH_VERSION=v0.2.0 sh install.sh`.

## v0.2.0

### Changed

- **Every part is a manifest.** `greenharness.toml` v2 (harness 0.2) is the
  catalog's part type and what `grh install --extension <dir>` reads. It adds
  `[tool]`, `[tool.release]`, `[tool.machine]` and `[tool.repo_level]` (with
  `install`, `uninstall`, `requires` and a `status` query), `[tool.keep_binary]`,
  `[[repo_file]]` and `[bundle]`, and `needs`, `enhances`, `aliases`, `hint`
  and `published` in `[extension]`. A v1 manifest (Duro's) still installs;
  v2 sections need a `harness` that 0.1 does not satisfy. See
  `docs/extension-manifest.md`.
- **grh's install path names no tool.** Status queries, the keep-binary rule
  and attest's CI workflow come from the manifests; a level whose `requires`
  command is missing is skipped with a gap that names it. The catalog refuses
  unknown `needs`/`enhances`, cycles, alias collisions, parts missing from its
  `order` and edges that point up it.
- **Extensions use the same path.** An extension may carry a tool; its status
  and keep-binary commands are recorded at install, so uninstall works after
  its directory is gone. A manifest the catalog does not pin lists, on stderr
  and before asking, the binary it would download and every command and repo
  file path it would use.
- The part `gate` is now `greengate`, and `guardrails` is now `greenpiste`. `grh install gate`, `grh uninstall gate` and `grh gate ...` still work: each resolves to `greengate` through its alias and prints one warning on stderr naming the command to use instead, e.g. `gate is now greengate: run grh uninstall greengate`. For `grh gate ...` the warning comes before the part runs, so stdout stays the tool's alone.
- The receipt is version 2. The first command that holds the receipt lock (install, uninstall) copies `receipt.json` to `receipt.json.pre-0.2` (rewritten from the current file whenever that file is older than version 2, so it always holds the receipt a downgrade needs), rewrites entries recorded under `gate` or `guardrails` to the new names, and says so on stderr, even under `--quiet`. `grh status` and `grh audit` never write the receipt: they read an alias in memory. A version 1 receipt still loads. A save that changes nothing no longer touches the file.
- The keep-binary check reads a tool's state with the same words as every status query (`installed` counts as present, like `present` and `partial`), so it keeps a binary in more cases, never fewer.
- Uninstalling a tool whose binary is already gone keeps its receipt entry and says so, instead of running an undo whose result grh cannot check. Reinstall the part, then `grh uninstall` it again.
- `grh audit` still names the parts `gate`, `guardrails` and so on in its rows; they move to the new names with the profiles.

### Downgrading to 0.1.19

grh 0.1.19 refuses a version 2 receipt. To go back: `grh uninstall` each part that `receipt.json.pre-0.2` does not list (installed under 0.2.0), install grh 0.1.19, then restore `receipt.json.pre-0.2` over `receipt.json` (both in `$XDG_STATE_HOME/grh`, else `~/.local/state/grh`).

## v0.1.19

### Changed

- gate and guardrails download from their new homes, `greenharness/greengate`
  and `greenharness/greenpiste` (Green Harness ADR-0064), and the catalog pins
  their first releases from there. That is gate's amont 2.3.1 (from 1.64.0;
  amont 2.0 changed how a push runs its gates, see its CHANGELOG) and
  guardrails' amont-agent 3.23.1 (from 3.22.0). The binaries keep their names,
  `amont` and `amont-agent`. Run `grh install gate guardrails` to upgrade.

## v0.1.18

### Changed

- Pins skills 0.5.0: the workflow part gains the `plan-picture` skill. A plan carries a `## Picture` section: an ASCII drawing of the mechanism it builds, or an SVG page beside the plan with a short-hash link when ASCII is too small, or `none: <why>`. `plan-review` runs its checker before seating the panel, the backend reviewer holds the picture to the phases, and `worktree-task` copies a linked picture beside the landed plan; each step is skipped when the skill is not installed. Run `grh install workflow` once after upgrading.

### Fixed

- Release downloads survive a failing GitHub route: a release URL is retried up to 3 times (about 1 s, then 4 s apart) on a 5xx, 429 or network error, then fetched from the other route (the web URL or the API asset endpoint). With `GH_TOKEN` or `GITHUB_TOKEN` set the API route goes first and the token is sent to the API host only, never to the host an asset redirects to; without one the web URL goes first. `GRH_API_BASE` points the API route at another host. Each URL is downloaded once per process, and the failure message names the URL once with the last status and the routes tried.

## v0.1.17

### Changed

- Pins skills 0.4.0: the workflow part gains generic `plan-review-ui-design` and `plan-review-react` seats, and `plan-review` fills their design-system lookup slot from an installed `design-system-lookup` agent (the `design` extension ships one). Run `grh install workflow` once after upgrading.
- Pins adr-lint 0.17.0 for `conform`: its TypeScript sync targets `@aval-adr/eslint-config` (0.16.0 or later), which now also ships the `base`, `effect` and `tests` presets.

## v0.1.16

### Changed

- Pins skills 0.3.11: the plan-review skill binds a seat that a file type earned to its slice of the plan. It runs `plan-sha --block` with the `--slice <role>` that `plan-panel` prints, pastes both stdout lines, re-runs every seat the hook names stale, and knows amont-agent 3.23.0's slice refusals. With an older amont-agent it runs the plain block. Run `grh install workflow` once after upgrading.

## v0.1.15

### Changed

- Pins skills 0.3.10: the backend plan reviewer checks a plan's declarations first. When the panel's classes (`areas=`) have no `contract` and the plan adds a module, crate or repository, or changes a contract another repository consumes, it raises a blocking "add `adds=contract`"; for a new screen or flow without `screen`, "add `adds=screen`". It names only values amont-agent accepts. Run `grh install workflow` once after upgrading.

## v0.1.14

### Changed

- Pins amont-agent 3.22.0 (from 3.16.1): a plan's review panel is seated from the file types of the files each phase names, when every phase names one, and from the repositories' areas otherwise, with advice to name them; `adds=` takes `screen` and `contract`. A fresh install with the earlier pin got an amont-agent that refuses those values.
- Pins skills 0.3.9 (and 0.3.8, never pinned): the plan template asks each phase for the files it touches and for `adds=screen` / `adds=contract` where no file shows them; `plan-review` seats by file type, with the area table as the fallback and the case of an older amont-agent first; the backend reviewer holds a plan seated from its files to both declarations; `worktree-task` builds a Delta brief from the reviewed head (0.3.8). Run `grh install guardrails workflow` once after upgrading.

## v0.1.13

### Changed

- Pins skills 0.3.7: `relais-verified-push`, `worktree-task` (F6) and `tag-release` push with `amont land` from amont 2.0, which refuses a bare `git push` whose push gates have not run ("push refused: … have not run on") and runs them before git connects. A `v*` tag lands with `amont land --tag`. With an older amont, or none, the skills keep their earlier paths. Run `grh install gate workflow` once after upgrading.

## v0.1.12

### Fixed

- The workflow part now lists the `agent-model-fallback` skill that skills 0.3.6 added. Without it `grh install workflow` placed the reviewer agents on `model: inherit` but left out the policy and helper their launchers cite. Run `grh install workflow` once after upgrading.

## v0.1.11

### Changed

- Pins skills 0.3.6: every first-party reviewer agent now inherits the root session model, and the plan-review and worktree-task skills pass `model: "opus"` and retry a reviewer once on the root model when the preferred one is unavailable (new `agent-model-fallback` skill). Run `grh install workflow` once after upgrading.

## v0.1.10

### Changed

- Pins amont-agent 3.16.1: a plan-review reviewer resumed with `SendMessage` counts once its message starts with the new `<<<PLAN …>>>` block, so round 2 and a delta can resume a reviewer instead of launching a fresh one.
- Pins skills 0.3.5: the plan-review skill says so. Run `grh install workflow` once after upgrading.

## v0.1.9

### Changed

- Pins amont-agent 3.16.0: `amont-agent open <url|path>` opens a page through the machine's opener (`amont.agent.opener`), and the `ask-unopened-page` rule refuses a question that names a local page nobody opened (ADR-0058).
- Pins skills 0.3.4: worktree-task F7 opens the app with `amont-agent open`. Run `grh install workflow` once after upgrading.

## v0.1.8

### Changed

- Pins amont-agent 3.15.1: `push-preview` no longer diffs from a stale remote-tracking ref (merged, squash-merged, or on a rewritten branch), and an identical before/after pair is approved as `unchanged` with no question (ADR-0057).
- Pins skills 0.3.3: worktree-task F7 skips the question for an `unchanged` preview, with a fallback when the hook does not approve it. Run `grh install workflow` once after upgrading.

## v0.1.7

### Changed

- Pins amont-agent 3.14.0: a branch that changes only its plan needs no code-review profile (implementation-review still checks the record), and a pointer plan declares through its own `## Code review` line, so an approval from the session carries for cross-repository plans. It also carries pulldown-cmark 0.13.6 (RUSTSEC-2026-0433).
- Pins skills 0.3.2: the worktree-task pointer template carries this repository's `## Code review` line, copied from the canonical plan. Run `grh install workflow` once after upgrading.

## v0.1.6

### Changed

- Pins amont-agent 3.13.0: a code-review profile's `approve` given earlier in the session carries to a fix commit without a re-run, and implementation-review's review block is read from the prompt's header only.
- Pins skills 0.3.1: the code-review agents and worktree-task say the brief goes by path because it is long, and that the prompt's own lines come first. Run `grh install workflow` once after upgrading.

## v0.1.5

### Changed

- Pins amont-agent 3.12.0. `amont-agent board` reads a squash-merged branch as merged instead of in flight, `work-overlap` names the plan the other session's branch added, the hook costs less on every write, and a `git patch-id` that exits early no longer kills the hook. Run `grh install guardrails` after upgrading.

## v0.1.4

### Changed

- Pins skills 0.3.0 and amont-agent 3.11.0. A plan can name, in a `## Code review` section, the expert profiles that review its code before the push. The workflow part now installs their seven `code-review-<role>` agents, and amont-agent's push hook waits for each declared profile's review. Run `grh install workflow` once after upgrading, so the new agents are placed.

### Fixed

- `grh --bogus --help` prints the help and exits 0: help wins over an unknown
  flag (cli.help.help-and-version), and `grh install --bogus --help` prints
  install's help. An unknown flag alone still exits 2, and a part's own
  arguments (`grh decisions --help`) still reach the part.

## v0.1.3

### Changed

- **workflow places skills 0.2.0**: `worktree-task`, `diagnosing-bugs` and
  `tag-release` first check what other sessions are doing in the repository
  (`amont-agent board`, amont-agent 3.10.0 or later) and what just landed,
  so a session messages the session that already works a change instead of
  redoing it. Without the board, each runs its git check alone. Run
  `grh install workflow` once after upgrading.
- **guardrails pins amont-agent 3.10.0**, which adds `amont-agent board`,
  the session activity record and the advisory `work-overlap` rule.

## v0.1.2

### Changed

- **workflow places skills 0.1.1**, whose `worktree-sweep` stops what still
  runs in a deleted worktree, not only language servers: test browsers, dev
  servers, shells, and orphaned `chrome-devtools-mcp` servers. A live Claude
  Code session and its own tools are never touched, and a worktree a session
  works in is held. Run `grh install workflow` once after upgrading.

## v0.1.1

### Changed

- **router pins relais 0.39.0**, whose `doctor --json` reports its Claude
  Code integration, so grh adopts or installs it instead of reporting it
  unknown.
- relais 0.39.0 stops writing `relais-verified-push` and
  `relais-architecture-conflict`; grh now places them with gate and
  decisions. After upgrading relais, run `grh install gate decisions` once.
- `grh audit --json` and `grh status --json` share one output switch.

## v0.1.0

### Added

- **`grh install <part|profile>…`** installs any subset of the Green Harness
  parts (decisions, gate, guardrails, router, conform, attest, workflow) and
  the profiles solo, team and full, with what each part needs. It runs each
  tool's own install command, places the published skills and agents, adopts
  what is already installed, and arms a repository only with `--repo`.
- **`grh uninstall [part…]`** removes exactly what grh placed, through the
  tool that placed it, and never what it adopted.
- **`grh audit`** reads a repository and recommends parts and a profile.
- **`grh status`**, and **`grh <part> …`**, which runs the part's own command.
- **Extensions** (`greenharness.toml`, `docs/extension-manifest.md`) and
  `grh install --extension <dir>`.
