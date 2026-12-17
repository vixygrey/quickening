# ADR-0020: Every room lands pull requests with Quickening's Land workflow, so commits reach main with their authors' signatures

**Status:** Superseded by [ADR-0022](0022-merge-commits.md)
**Date:** 2026-12-14, in UTC
**Refs:** [#71](https://github.com/vixygrey/quickening/issues/71), [ADR-0005](0005-template-layout.md), [ADR-0008](0008-jj-by-default.md), [ADR-0012](0012-ci-workflows.md), [ADR-0013](0013-secret-scanning.md)

## Context

Every room's AGENTS.md says each commit is signed with a key on its author's GitHub account, and that each atomic commit reaches `main` through a pull request without squashing.
`quickening new` also tells every room to require signed commits on `main`.
GitHub's merge button can't do all three:

- "Rebase and merge" rewrites each commit and can't sign the result.
  Measured on 2026-12-14: signed commit `b910693` in vixygrey/briarcrypt landed through it as `0b66eca`, with no `gpgsig` header.
  With `required_signatures` on, GitHub refuses the rebase instead.
- "Squash and merge" signs with GitHub's key, not the author's, and lands one commit in place of the atomic ones.
- "Create a merge commit" breaks the linear history every room keeps.

Read on 2026-12-14: Quickening's last 12 commits on `main` are unsigned for this reason, and so are Briarcrypt's last three.

Malefica solved this for itself on 2026-12-12 with a `Land` workflow (its AGENTS.md, Pull requests, and its ADR-0008).
A `check` job runs `cargo xtask land-check <pull request>`, which reads every rule on the default branch from GitHub, verifies each rule it knows, and refuses any rule or setting it doesn't.
A `push` job then pushes the checked head commit to `main` as a plain fast-forward, with a deploy key that is the ruleset's only bypass actor, from a `land` environment that accepts jobs only from `main` and waits for the maintainer's approval.
Its commits on `main` verify as signed.

That check lives in Malefica's `xtask`, which only Rust projects with that crate can run, and a copy per room would drift.
The Node kinds have no Cargo at all.
Quickening has no dependencies and builds with no network (ADR-0005), and `gh` can filter any response through its built-in jq with `--jq`.
GitHub documents `job.workflow_repository` and `job.workflow_sha`, the repository and commit of the workflow file that defines the running job, which a reusable workflow can use to check out its own source; they are not available on GitHub Enterprise Server.
Dependabot moves an action or reusable workflow pinned by commit SHA, with its version in a comment, when the repository publishes a newer tag; Quickening has no tags today.

## Decision

### The check

- `quickening land-check <pull request>` decides whether a pull request may land on the repository's default branch, with the rules Malefica's check applies:
  the pull request is open, not a draft, and targets the default branch;
  its head is a fast-forward of the branch, with no more commits than GitHub's compare endpoint returns at once (250);
  and every rule on the branch holds for it, where `deletion` and `non_fast_forward` hold by how the push is made, `required_linear_history` means no merge commits, `required_signatures` means every commit's signature verifies, `required_status_checks` means each required check's most recent run from the required app passed on the head commit, and `pull_request` holds when no setting needs an approving review and, if threads must be resolved, none is unresolved.
- It refuses any rule, and any setting of a rule, that it doesn't know, so a rule added on GitHub can never be bypassed without being checked.
  Every refusal says what to do next.
- On success it prints the head commit's SHA and nothing else.
- It reads GitHub through `gh api`, with `--jq` filters that turn each response into tab-separated lines, so Quickening keeps no dependencies.
  A filter fails when a field is missing or has the wrong type, so a changed response is an error, not a default.
  The filters are tested with `jq` on recorded responses.

### The workflows

- Quickening hosts `.github/workflows/landing.yml`, a reusable workflow (`workflow_call`) taking the pull request number.
  - Its `check` job refuses to run from any branch but `main`, checks out `job.workflow_repository` at `job.workflow_sha` and fails if either is empty, builds Quickening with the Rust release Quickening pins, and runs `land-check` with read-only `GITHUB_TOKEN` permissions for contents, pull requests, and checks.
  - Its `push` job runs in the caller's `land` environment with no token permissions, fetches the pull request's head, refuses if the checked commit is no longer part of it, and pushes the checked commit to `main` with the environment's `LAND_DEPLOY_KEY` secret.
    It runs only tools that come with the runner, so no dependency's code runs where the key is.
- Every kind gets `.github/workflows/land.yml`, a workflow the maintainer starts by hand from `main` (`gh workflow run land.yml --ref main -f pull-request=<number>`), which calls `landing.yml` pinned by commit SHA with Quickening's version in a comment.
  Every kind's Dependabot configuration watches `github-actions`, so it proposes each new Quickening release after the usual 7-day cooldown.
- Quickening's own `land.yml` calls `./.github/workflows/landing.yml`, so Quickening lands its pull requests with the version on its `main`.

### Releases and the pin

- Quickening tags each release `vX.Y.Z`, matching `Cargo.toml`'s version, on the commit on `main` that sets it, with a tag signed by the maintainer.
- `quickening new` pins `land.yml` to the commit its own version's tag names, read with `git ls-remote https://github.com/vixygrey/quickening`.
  If it can't read the tag, because the network is down or the version isn't released, it still writes the project, and `land.yml` names the version but no commit, which GitHub rejects as an invalid workflow when it is started; the report says so and gives the command that finds the commit.

### Landing in every room

- The AGENTS.md and CONTRIBUTING.md templates say pull requests land through `Land`, why the merge button isn't used, and what landing costs.
- The next steps `quickening new` prints describe the one-time setup on GitHub: the `land` environment, limited to `main` with the maintainer as required reviewer; a deploy key with write access whose private half is only that environment's `LAND_DEPLOY_KEY` secret; and a ruleset on `main` that requires pull requests, signed commits, linear history, and the CI workflow's `Checks` job, with the deploy key as its only bypass actor.

## Consequences

Commits reach `main` as their authors signed them, with the hashes the pull request showed, in every room, through one check maintained in one place.
A room picks up a fix to the check or the workflows through Dependabot's update to its pin, which the maintainer reviews like any other.

- The deploy key bypasses every rule on `main`, so `land-check` stands in for each of them, and a new rule blocks landing until `land-check` verifies it.
  Anyone who can approve the `push` job, or add a deploy key, can still put a commit on `main`; both stay with the maintainer.
- Landing takes a manual start and an approval, where the merge button took one click.
- Settings that need approving reviews are refused, because nothing here verifies them yet; a room that wants required reviews needs `land-check` to learn them first.
- `land-check` reads at most 250 commits and 100 review threads, and refuses pull requests with more.
- Each `Land` run builds Quickening, which takes about a minute on GitHub's runners; the build needs no crates from the network.
- `job.workflow_sha` isn't available on GitHub Enterprise Server, so rooms there can't use `landing.yml`.
- `quickening new` now needs network access to pin `land.yml`, and fails soft without it.
- Quickening now has releases to cut: each change to `landing.yml` or `land-check` reaches rooms only once it is tagged.
- The filters run on gh's built-in jq in use and are tested with `jq`, two implementations that agree on what these filters use (`@tsv`, `tostring`, `type`, and `error`).
- The pull request that adds `landing.yml` can't land through it, because a manually started workflow runs only once it is on `main`.
  It lands by one fast-forward push from the maintainer, with a bypass held only for that push and removed after it; so does the pull request that adopts `Land` in each existing room.

## Alternatives considered

- **Keep the merge button and drop the signing rule:** least work, but no commit on `main` would be verifiably the author's.
- **Squash merge:** signed, but by GitHub's key, and each pull request lands as one commit, losing the atomic commits every room keeps for bisecting.
- **Copy Malefica's xtask into each room:** proven, but one copy per room to keep in step, and the Node kinds can't run it.
- **`land-check` as its own binary or repository:** a narrower scaffolding tool, but a second thing to build, release, and pin.
- **`serde_json` instead of `--jq`:** less new code, but Quickening would gain a dependency and stop building with no network.
- **Generate the whole `land.yml` into each room:** each room self-contained, but every fix needs a hand-made change in every room.
- **Pin rooms to a branch or tag name:** always current, but whatever lands on Quickening's `main` would run next to every room's deploy key unreviewed.
