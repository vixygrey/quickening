# ADR-0022: Every room lands pull requests with merge commits, and GitHub enforces the rules on main

**Status:** Accepted
**Date:** 2026-12-17, in UTC
**Refs:** [#82](https://github.com/vixygrey/quickening/issues/82), [#77](https://github.com/vixygrey/quickening/issues/77), supersedes [ADR-0020](0020-land-workflow.md)

## Context

[ADR-0020](0020-land-workflow.md) landed every pull request through a `Land` workflow, because GitHub's merge button couldn't give signed commits, atomic commits, and a linear history at once.
That workflow pushes with a deploy key that bypasses every rule on `main`, so `land-check` had to verify each of those rules again, and refused any it didn't know.

- A new rule stops landing until `land-check` learns it. Briarcrypt turned on `code_scanning` on 2026-12-14 and had to take it off again to land anything ([#77](https://github.com/vixygrey/quickening/issues/77)).
- Each room keeps a deploy key that can push anything to `main`, an environment that guards it, and a pin to a Quickening release.
- Each landing takes a manual start and an approval.

All of that pays for a linear history, the one thing a merge commit gives up.
A merge commit leaves the branch's commits as they are, with their hashes and signatures, and GitHub signs the merge commit it creates on github.com.
Malefica is making the same change in [vixygrey/malefica-mcp#124](https://github.com/vixygrey/malefica-mcp/pull/124).

## Decision

- Pull requests land with GitHub's merge commit and its default message, from a branch that is up to date with `main`. It is the only merge method a room allows.
- The ruleset on `main` requires pull requests, signed commits, and the `Checks` job on an up-to-date branch, where the room has one. It has no bypass actors, and doesn't require linear history, which would refuse merge commits.
- A branch stays current by rebasing, never by merging `main` into it. The `Checks` job of every kind with CI fails when a pull request contains a merge commit.
  It lists the merge commits that the head has and the current `main` doesn't, so the merge commits on `main` itself never count.
- Merge commits are the one exception to Conventional Commits.
- `land-check`, `landing.yml`, `land.yml`, and the code that pins a release into `land.yml` are removed. `base` has no workflow left, so its Dependabot configuration no longer watches `github-actions`.
- `quickening new` prints the new one-time setup: the merge setting and the ruleset.

## Consequences

GitHub enforces every rule on `main` itself, so a room can turn on any rule GitHub offers, and nothing holds a bypass.
Landing is one click, `quickening new` needs no network, and Quickening's tests no longer need `jq`.

- **History on `main` isn't linear.** `git log --first-parent` shows one line for each pull request, and `git bisect --first-parent` finds the pull request before the commit.
- **`main` gains commits signed by GitHub's key,** one for each pull request. The authors' own commits keep their signatures.
- **A room with no CI workflow doesn't check for merge commits in a pull request.** Only AGENTS.md asks for that there.
- **`Checks` fetches the whole history,** which is slower in a large repository.
- **The signatures are not yet measured here.** The first pull request each room lands this way shows whether its commits and its merge commit verify.
- **Existing rooms change one at a time.** Each needs its merge settings and ruleset changed, then a pull request that removes `land.yml`, then its `land` environment and deploy key deleted.
  Until then its `land.yml` keeps working, because it pins a commit that still has Landing.
  Quickening makes no release before the last room has changed, because Dependabot would move those pins to a commit without Landing.

## Alternatives considered

- **Keep `Land` and teach `land-check` each new rule:** keeps history linear, but every rule GitHub adds is work here before a room can use it. The `code_scanning` rule alone needed four new reads of GitHub's API.
- **Squash merge:** linear and signed, but by GitHub's key, and it loses the atomic commits.
- **Rebase merge without required signatures:** linear, but no commit on `main` would be verifiably the author's.
