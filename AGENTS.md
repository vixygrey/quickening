# AGENTS.md

Guidance for AI coding agents working in this repository.
People should start with the [README](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), and the decision records in [docs/decisions/](docs/decisions/); this file is the short version for agents.

## What this project is

Quickening is a Rust command-line tool that scaffolds new projects for the estate.
It writes a general AGENTS.md, a starter brand guide, decision records, issue and pull request templates, and editor and git configuration, for every kind in `templates/`: language-agnostic, Rust, and Node projects, including static sites. `quickening kinds` lists them.
CI runs the Rust checks below, and generates a project of every kind and runs that kind's checks and lints its Markdown ([template-checks](docs/decisions/template-checks.md)).

**Current status: working.** The [README](README.md) says what works and what doesn't yet.

## Read before you change anything

| If you are changing... | Read first |
| :--- | :--- |
| Anything | The index in [docs/decisions/](docs/decisions/), and the estate-wide rules in [Muniment's decision records](https://github.com/vixygrey/muniment/tree/main/docs/decisions) |
| A design choice | The relevant record in [docs/decisions/](docs/decisions/) |
| Code under a spec's `paths`, once there are any | The spec in `docs/specs/` |
| Anything under `templates/`, or how files are rendered | [templates](docs/decisions/templates.md), and [Template rules](#template-rules) below |
| The Rust kind, or the Node kinds and the `node` layer | [rust-kind](docs/decisions/rust-kind.md), [node-kinds](docs/decisions/node-kinds.md) |
| The Rust kind's release workflow, `templates/rust/dot-github/workflows/release.yml` | [rust-releases](docs/decisions/rust-releases.md), and Muniment's [releases](https://github.com/vixygrey/muniment/blob/main/docs/decisions/releases.md) and [release-evidence](https://github.com/vixygrey/muniment/blob/main/docs/decisions/release-evidence.md) |
| `--audited`, or anything under `templates/_profiles/` | [audited-projects](docs/decisions/audited-projects.md), and Muniment's [audited-profile](https://github.com/vixygrey/muniment/blob/main/docs/decisions/audited-profile.md) |
| Markdown in any template, or `.markdownlint.jsonc` | Muniment's [linting-and-formatting](https://github.com/vixygrey/muniment/blob/main/docs/decisions/linting-and-formatting.md), and [template-checks](docs/decisions/template-checks.md) |
| Quickening's own Markdown, `.markdownlintignore`, or `templates.yml` | [template-checks](docs/decisions/template-checks.md) |
| How pull requests land, or the CI step that refuses merge commits | Muniment's [landing](https://github.com/vixygrey/muniment/blob/main/docs/decisions/landing.md) |
| The version control rules in CONTRIBUTING.md, or how `quickening new` creates a repository | Muniment's [version-control](https://github.com/vixygrey/muniment/blob/main/docs/decisions/version-control.md) |
| Any user-facing text, command output, or wording a model reads | The [Theme rules](#theme-rules) below and [.assets/BRAND.md](.assets/BRAND.md) |
| Commits, branches, or pull requests | [CONTRIBUTING.md](CONTRIBUTING.md#version-control) |

Add a row whenever a decision record governs a specific area of the code.

## Document hierarchy

Documents are layered, and a derived document never contradicts its source.

1. `docs/decisions/<topic>.md`, and the estate-wide records in Muniment: the decisions, recorded only above the threshold in Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md), and rewritten in place with a dated History line once the issue approves the new text.
2. `docs/specs/<spec>.md`, once part of the code needs written requirements: each requirement with the test or check that shows it, in Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) format.
3. Everything else, the code included.

Change the source first, and every derived document in the same change.
Write as [CONTRIBUTING.md](CONTRIBUTING.md#writing-style) says, with one sentence per line.

## What a change needs

| Change | What it needs |
| :--- | :--- |
| Wording that changes no meaning, or a dependency or tool update | A pull request |
| A fix or refactor that keeps the intended behavior | A pull request, after an issue only if it needs discussion |
| A new or changed requirement or decision record | An issue, its text approved there, then the pull request |

This is Muniment's [approval](https://github.com/vixygrey/muniment/blob/main/docs/decisions/approval.md) record.
File an issue with the form that fits: Grievance (bug report), Petition (feature request), or Writ (planned work), and put proposed record or requirement text in its "Proposed decision and requirement changes" field.
Start no code before an approval the change needs.

## Theme rules

Quickening is a room in the estate, the shared theme across [vixygrey](https://github.com/vixygrey)'s repositories; each repository is a room in it.
Where the theme may and may not appear is set once for every room, in the [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules) of the estate's master guide, which Muniment keeps (Muniment's [brand-guide](https://github.com/vixygrey/muniment/blob/main/docs/decisions/brand-guide.md)).
Follow them, and change them in the master guide, never with a copy here.
Quickening adopts no stricter rules of its own.

## Do it right the first time

The correct solution is the only acceptable one, however much work it takes.

- Fix the root cause. No hacks, workarounds, or `TODO` that papers over a known problem; out-of-scope work gets its own issue.
- Never silence a signal: no skipped or weakened tests, lints, CI checks, or compiler warnings. A suppressed lint says why the lint is wrong in that place.
- Never swallow an error.
- Code never detects or bends around a test.
- If the right fix conflicts with a decision record, stop, propose the record's new text in the issue, and wait for approval.
- If the right fix is bigger than the task, say so and get agreement, rather than ship a smaller workaround.

## Version control

[CONTRIBUTING.md](CONTRIBUTING.md#version-control) has the full rules. The ones agents break most:

- Branch from the latest `origin/main` as `<type>/<issue-number>-<short-slug>`, and rebase on it; never merge `main` into a branch, or use GitHub's **Update branch** button.
- Sign every commit, and never skip the hooks with `--no-verify`.
- One logical change per commit, each one building and passing on its own, as a [Conventional Commit](https://www.conventionalcommits.org/en/v1.0.0/) with a `Refs: #N` footer when there is an issue.
- Never commit secrets, credentials, or build output.
- A pull request's body follows the template, with "None." under a heading rather than deleting it. The maintainer merges.

## GitHub CLI

These `gh` commands run without asking first:

- every `gh issue` command except `gh issue delete` and `gh issue transfer`;
- `gh pr create`, `gh pr checkout`, `gh pr status`, `gh pr checks`, `gh pr view`, and `gh pr list`;
- `gh run list`, `gh run watch`, and `gh run view`.

Every other `gh` command needs the user's approval, each time, before it runs: for example `gh pr merge`, `gh pr edit`, `gh pr comment`, `gh issue delete`, `gh repo`, `gh release`, and `gh api`.
Say what the command will do and wait for a yes; approval for one command never covers the next.

## Rust checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked -- --list | hedgewitch tend --tests -
```

Run all four before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.
The `Markdown` job in `.github/workflows/templates.yml` also lints Quickening's own Markdown with `rumdl check .` ([template-checks](docs/decisions/template-checks.md)); run it too if you change any, with the rumdl release that job names.

- Rust 2024 edition. `rust-toolchain.toml` pins the Rust release the project builds with, and Dependabot moves it to each new stable release. `Cargo.toml`'s `rust-version` is the oldest Rust the project supports; raise it only when the code needs a newer release. New Rust projects start on the release pinned here ([rust-kind](docs/decisions/rust-kind.md)).
- Every error is typed and carries what happened, why, and what to do next.
- No `unwrap()` or `expect()` outside tests, except for invariants documented in a comment.
- An `#[allow(...)]` needs a comment explaining why the lint is wrong in that exact place.
- Where the project works with git, shell out to `git` for anything git decides, so it agrees with the user's git.

## Template rules

- The templates are the product. A change to a convention that every room shares goes into `templates/base/`, and into the rooms that already exist through their own pull requests.
- Templates stay general. Nothing project-specific, such as one repository's product rules or workflows, goes into a template.
- Every template renders with no `{{...}}` marker left over; the tests check every kind. Write `{{{{` for a literal `{{`.
- Every generated Markdown file passes rumdl with the rules in `base`'s `.markdownlint.jsonc`; the `Markdown` job in `.github/workflows/templates.yml` checks every kind ([template-checks](docs/decisions/template-checks.md)).
- A new kind is a folder under `templates/` with a one-line `_kind.md`; no list in the code needs changing.
- Every kind with checks has a CI workflow that runs exactly the commands its AGENTS.md lists, and `.github/workflows/templates.yml` runs them on a generated project of that kind; a test keeps all three in step. Actions are pinned to full commit SHAs, with the version in a comment, and Dependabot updates them.
- Every kind's CI workflow refuses a pull request that contains a merge commit; a test runs that step's script against a real repository (Muniment's [landing](https://github.com/vixygrey/muniment/blob/main/docs/decisions/landing.md)).
- Files several kinds share go in a shared layer under `templates/_layers/`, which each kind names in its one-line `_layers.md`. The `node` layer holds the pnpm and mise setup every Node kind shares.
- A version set by hand in a template is at least 7 days old, the same cooldown Dependabot waits. The `node` layer's `pnpm-workspace.yaml` makes pnpm refuse anything younger, so a too-young pin fails `templates.yml` (Muniment's [dependency-cooldown](https://github.com/vixygrey/muniment/blob/main/docs/decisions/dependency-cooldown.md)).
- Quickening has no dependencies, so it builds from a fresh checkout with no network. Adding one changes [templates](docs/decisions/templates.md).

## When you're unsure

- If a request conflicts with an accepted decision, stop and say so instead of quietly diverging.
- If a feature might fall outside the project's scope, ask before building it.
- Prefer a smaller, complete change over a larger, partial one, but never a smaller incorrect one.
