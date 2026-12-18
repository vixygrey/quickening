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
3. Make atomic [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), each signed and with a `Refs: #N` footer. AGENTS.md gives the command for each step, and the hooks to install first.
4. Run the Rust checks AGENTS.md lists, and `rumdl check .` if you change any Markdown, then open a pull request that closes the issue.
5. Once every required check passes on a branch that is up to date with `main`, the maintainer lands it with a merge commit.
   Your commits land unchanged, with your signatures, and GitHub signs the merge commit.
   Keep the branch current by rebasing it, never by merging `main` into it.

The templates are the product: a change under `templates/` follows the template rules in AGENTS.md, and CI generates a project of every kind and runs its checks.
A change to a design decision starts in its issue: once the maintainer approves the one-sentence decision there, the record is rewritten in place with a History line.

## Releasing

The maintainer releases:

1. Set the new version in `Cargo.toml` and run `cargo check` so `Cargo.lock` follows, in a `chore: release X.Y.Z` commit, and land it.
2. Tag that commit on `main` with a signed tag: `git fetch`, then `git tag -s vX.Y.Z -m "Quickening X.Y.Z" origin/main`, then `git push origin vX.Y.Z`.

Don't release until every room has dropped its `land.yml`: those files pin Quickening's old Landing workflow, and Dependabot would move them to a release that no longer has it (Muniment's [landing](https://github.com/vixygrey/muniment/blob/main/docs/decisions/landing.md)).
