# Agent guide

**The Mortal Estate** is an original game about a family line, a land where
death stopped working, and a world that remembers. It's building its first
playable slice: [docs/DESIGN.md](docs/DESIGN.md) is the spec everything here
builds toward.

<!-- house:rules v1 begin. Copied from FieldmouseWorks/burrow house/rules.md, verbatim. Change it there, not here: burrow's house sync rewrites everything between these markers. -->
## House rules

Repo-specific sections add to these and win where they are more specific.

- Fix root causes, not symptoms: avoid shims, silent fallbacks, or untracked half-migrations, and delete replaced paths in the same change.
- Extend existing shared code and docs instead of duplicating them; link to a fact's single home rather than restating it.
- Prefer making mistakes impossible in code, types, tests, or checks over adding more prose rules.
- Report only checks you actually ran and their results; keep local and CI results separate. New checks should be proven to fail on the bug they target.
- Keep going on authorized work without re-asking for what was already asked.
- Never commit secrets, tokens, personal data, or anything listed under this file's `Private` section.
- Use `Closes #N` only when an issue is fully done; otherwise `Refs #N`.

Preferences enforced by CI's house check (if a PR needs an exception, CI will ask for the matching `Why ...:` line in the PR body):
- Rust by default for durable tools, scripts, and services unless the platform picks the language.
- Event-driven over timers/cron; keep code files modular (1,000 non-test lines backstop) and `AGENTS.md` concise as a map (100 own lines backstop).
- No model names in tracked files.

### Commits

Use `area: plain sentence` (lowercase after the colon, no trailing period, no `feat:`/`fix:`). PR titles use the same format. Keep the machine's git identity so commits stay verified.
<!-- house:rules end -->

## Working here

- **The design doc is the spec.** A change to the design edits
  [docs/DESIGN.md](docs/DESIGN.md) in the same pull request. Its
  [decisions table](docs/DESIGN.md#decisions) records the owner's calls; reversing
  or bending one waits for the owner. Everything else in the doc is a proposal
  that a playtest or a better argument can change.
- **Original only.** The repository is public. Nothing comes from another game:
  no names, text, maps, numbers or art. Describe the game on its own terms, never
  by comparison to another game. Third-party assets come only from openly
  licensed kits, with their licenses beside them.
- **Keep it small.** One design doc, this file and the README. No status
  ledgers, receipts or indexes of other docs: Git history and the pull requests
  are the record.

## Build and test

One Cargo workspace in `crates/`: `sim` is the rules and the world they run
(plain Rust, no engine in it), `content` compiles `content/` into what the
simulation runs on, `wire` is what the server and its clients say to each
other, `server` hosts a world, `link` is a client's side of the
connection, `bots` measures a hosted world under headless players, `client`
is the game a player runs (Bevy, pinned to one release) and `models` writes
the generated models into `assets/models/generated/` (a test fails when the
committed ones are stale; `cargo run -p tme-models` writes them). The client
links udev and Wayland: on a distro, their development packages and
pkg-config. `nix flake check` is the gate, the same locally and in CI:
rustfmt, clippy on all targets with warnings as errors, and the workspace's
tests, on the toolchain `rust-toolchain.toml` pins; and lychee, offline, over
every Markdown file, so every local link and `#fragment` must resolve. Plain
cargo runs the same Rust checks (`cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`).
`nix develop` has the toolchain and lychee.

## What needs the owner

- Changing a call in the [decisions table](docs/DESIGN.md#decisions).
- Publishing anything outside this repository (a build, a release, a hosted
  world, a public API, a content snapshot, a store page) or opening a world to
  people outside the owner's circle.
- Putting a hidden-world answer, the truth behind one of the world's
  mysteries, in this repository or anywhere else public.
- Spending money.

Everything else follows the house rules above.

<!-- house:prs v1 begin. Copied from FieldmouseWorks/burrow house/prs.md, verbatim. Change it there, not here: burrow's house sync rewrites everything between these markers. -->
## Pull requests

- One task, one PR: finish the task and open one ready-for-review PR (never draft, no stacks). Pipeline or rule changes land in their own PR first.
- Leave merging to the steward (or `conaryd` where configured): once review is clean, all threads are resolved, and CI is green, it merges automatically. Answer every finding, push fixes or explain why not, and resolve the thread.
- Leave a red default branch to the steward unless the pipeline's stuck issue says its jobs gave up (then fix from `autoland/red-<commit>`).
<!-- house:prs end -->

## Code Review Rules

<!-- house:review v1 begin. Copied from FieldmouseWorks/burrow house/review.md, verbatim. Change it there, not here: burrow's house sync rewrites everything between these markers. -->
For reviewers, the review bot included. Flag as P1:

- a change that makes a check pass without fixing the thing it checks
- tests or checks weakened, skipped or deleted to get green
- secrets, tokens or personal data in the diff or the logs it adds
- behavior changed beyond what the PR says it does
<!-- house:review end -->
- a call in the design doc's decisions table changed or contradicted without
  the owner's recorded say-so
- another game's names, text, maps, numbers or art, or the game described by
  comparison to another game
- a third-party asset without its license beside it
- a hidden-world answer (the truth behind one of the world's mysteries) in the
  diff without the owner's recorded say-so

## Private

Never committed, never quoted in issues, PRs or logs:

- Credentials of any kind.
