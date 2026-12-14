# Contributing to Quickening

Thank you for helping.
This page is the short version for people; [AGENTS.md](AGENTS.md) has the full rules, which apply to people and agents alike.

## Before you start

- Read the [README](README.md), then the decision records in [docs/decisions/](docs/decisions/): they say why Quickening works the way it does.
- Every change starts with an issue. Use the form that fits: **Grievance** (bug report), **Petition** (feature request), or **Writ** (planned work).
- Report security problems privately, through [private vulnerability reporting](https://github.com/vixygrey/quickening/security/advisories/new), never in a public issue.

## Making a change

1. Agree on the approach in the issue when the change involves a design choice.
2. Branch from the latest `main` as `<type>/<issue-number>-<short-slug>`, for example `feat/12-config-loader`.
3. Make atomic [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), each signed and with a `Refs: #N` footer. AGENTS.md gives each step with jj, the default, and with git.
4. Run the Rust checks AGENTS.md lists, and `rumdl check .` if you change any Markdown, then open a pull request that closes the issue.
5. Once every required check passes, the maintainer lands it with the `Land` workflow, which pushes your branch's commits to `main` unchanged, with your signatures.
   GitHub's merge button isn't used, because it can't keep them signed.

The templates are the product: a change under `templates/` follows the template rules in AGENTS.md, and CI generates a project of every kind and runs its checks.
A change to a design decision starts with a new decision record, never an edit to an accepted one.

## Releasing

Rooms pin Quickening's Landing workflow to a release, and Dependabot proposes each new one ([ADR-0020](docs/decisions/0020-land-workflow.md)), so a change to Landing or `land-check` reaches rooms only once it is released.
The maintainer releases:

1. Set the new version in `Cargo.toml` and run `cargo check` so `Cargo.lock` follows, in a `chore: release X.Y.Z` commit, and land it.
2. Tag that commit on `main` with a signed tag, with git, since jj doesn't sign tags: `git fetch`, then `git tag -s vX.Y.Z -m "Quickening X.Y.Z" origin/main`, then `git push origin vX.Y.Z`.

`quickening new` pins new rooms to the release whose version it was built with, so build it from the tagged commit.
