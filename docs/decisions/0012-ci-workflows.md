# ADR-0012: Every kind with checks gets a CI workflow, and Quickening's own CI proves each kind's template

**Status:** Accepted
**Date:** 2026-12-13, in UTC
**Refs:** [#45](https://github.com/vixygrey/quickening/issues/45), [ADR-0005](0005-template-layout.md), [ADR-0006](0006-rust-toolchain-pin.md), [ADR-0010](0010-typescript-toolchain.md), [ADR-0011](0011-shared-layers.md)

## Context

Every AGENTS.md Quickening wrote said "CI, once it exists, runs the same commands", but no project got CI, and neither did Quickening.
Checks ran only when someone remembered, and Dependabot's update pull requests went unchecked: Quickening's own Dependabot proposed TypeScript 7.0.2 for the SvelteKit template (#43), which SvelteKit refuses, and nothing caught it.

Neither `act` nor Docker was available to run GitHub Actions locally (2026-12-13), so a workflow can only be tested on GitHub.
On 2026-12-13, `actions/checkout` v7.0.1 was commit `3d3c42e5aac5ba805825da76410c181273ba90b1` and `jdx/mise-action` v5.6.0 was `138657d3802327733c2c415677eb495ff96a46ca`.
`mise-action` trusts the mise configuration in the directory it starts in, and installs from its `working_directory` input.

## Decision

- Every kind with checks gets `.github/workflows/ci.yml`, run on every pull request and every push to `main`, with read-only permissions, that runs exactly the commands its AGENTS.md lists. `base` has no checks and gets no workflow.
- The Rust workflow installs the release `rust-toolchain.toml` pins with `rustup toolchain install`. The `node` layer's workflow installs Node and pnpm with `mise-action`, then `pnpm install --frozen-lockfile`, then each kind's commands from a `ci-checks` fragment.
- Actions are pinned to full commit SHAs, with the version in a comment, and each project's Dependabot updates them (`github-actions`, `ci(deps)` commit prefix).
- Quickening's own `ci.yml` is the one it writes for a Rust project, kept identical by the existing test.
- Quickening's `templates.yml` generates a project of every kind with checks, inside its checkout, and runs that kind's commands, installing packages without `--frozen-lockfile` because a fresh project has no lockfile.
- Tests keep the three in step: each workflow runs the commands its AGENTS.md lists, and `templates.yml` covers every kind with exactly those commands.
- The next steps `quickening new` prints ask for the `Checks` job to be required on `main`.

## Consequences

A project's checks run on every pull request from its first push, including Dependabot's.
Every Quickening pull request, including Dependabot's updates to a template, proves each kind's template installs and passes its own checks on GitHub's runners, so a change like #43 fails before it is merged.
`templates.yml` runs the same commands as each kind's workflow, not the generated workflow file itself, so a mistake in the workflow's setup steps shows only in a real project's first run.
`templates.yml` installs whatever versions the templates name and downloads them on every run, so it is slower than the other checks and depends on npm and the Rust toolchain servers being up.
A workflow template writes `${{{{` for each `${{` expression (ADR-0005).

## Alternatives considered

- **A temporary test repository for each kind's workflow:** tests the exact files, but once, and needs a repository created and deleted through `gh`.
- **Testing the Node workflows only on the first real project:** least work, but a broken workflow would show up in a real repository.
- **Actions pinned to version tags such as `@v7`:** easier to read, but a tag can be moved to different code; a SHA can't.
