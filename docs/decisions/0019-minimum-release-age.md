# ADR-0019: Node projects refuse package versions younger than Dependabot's 7-day cooldown

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [#69](https://github.com/vixygrey/quickening/issues/69), [ADR-0010](0010-typescript-toolchain.md), [ADR-0014](0014-linting-and-formatting.md)

## Context

Every Dependabot configuration Quickening writes waits 7 days before proposing a version, so a release isn't adopted the day it's published.
A version set by hand in a template skipped that wait: on 2026-12-14, 10 of the templates' pinned packages were under 7 days old, html-validate 11.29.0 under one.

Measured on 2026-12-14 with pnpm 12.3.4:

- With pnpm's defaults, `pnpm install` of a version under a day old doesn't fail. pnpm writes a `minimumReleaseAgeExclude` entry for it into `pnpm-workspace.yaml` and installs it. Committing that entry turns pnpm's guard off for the package. Only `--frozen-lockfile` refused it.
- With `minimumReleaseAge: 10080` (7 days) in `pnpm-workspace.yaml`, the same install refuses with `ERR_PNPM_NO_MATURE_MATCHING_VERSION`, and writes no exception.
- With that setting, every Node kind installed and passed its checks once each young pin moved to its newest release at least 7 days old, and pinning html-validate 11.29.0 again was refused.

## Decision

- The `node` layer writes `pnpm-workspace.yaml` with `minimumReleaseAge: 10080`, so every Node project refuses package versions younger than Dependabot's cooldown.
- That makes `templates.yml`, which installs every kind's packages, the check: a template pinned to a too-young version fails it.
- A version set by hand in a template is at least 7 days old; AGENTS.md says so.
- A test keeps pnpm's minimum equal to Dependabot's cooldown in every Node kind.
- The 10 young pins move to their newest release at least 7 days old, within the same major version.

## Consequences

A release has a week to be found broken or malicious before any Node project or template installs it.
Adding a brand-new package, or a security fix published in the last week, needs the minimum lowered for that install, deliberately; Dependabot's security updates ignore the cooldown, so such a fix arrives as a pull request whose install pnpm refuses until the week passes.
Templates start new projects on versions up to a week behind the newest.
Some template versions moved back a patch or minor release, such as Astro 7.5.1 to 7.4.14.

## Alternatives considered

- **A separate CI script comparing each pin's publish date:** works for any ecosystem, but is new code to maintain, and generated projects would still install too-young versions.
- **Leave pnpm's default:** a too-young pin installs with an exception that quietly turns the guard off.
- **Wait a week for the current pins to age:** the same end state, but nothing stops the next hand-set pin.
