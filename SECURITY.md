# Security policy

Quickening is a room on the estate: a small command-line tool that scaffolds new projects and decides whether a pull request may land.

## Status and supported versions

Quickening is released as signed tags on GitHub, and is not yet published to crates.io or Homebrew.
Only the latest release receives security fixes.

## Reporting a vulnerability

Report vulnerabilities privately, through GitHub's [private vulnerability reporting](https://github.com/vixygrey/quickening/security/advisories/new).
Do not open a public issue, pull request, or discussion for a suspected vulnerability.

A useful report says what the problem is, which version or commit it affects, how to reproduce it, and what an attacker gains.
If an AI tool helped you find or write it up, confirm the problem yourself first and include a working reproduction.

## What to expect

Quickening is maintained by one person, so these are targets, not guarantees:

- an acknowledgement within 7 days;
- a fix prepared privately, released, then published as a GitHub security advisory that credits you unless you prefer otherwise.

If you hear nothing after 7 days, follow up on the advisory.

## Scope

In scope is anything that breaks the promises Quickening makes about what it does:

- a project name, option, or `--into` directory that makes Quickening write files outside the target directory it refuses to enter unless empty;
- generated output that leaks a secret, or leaves credentials in a scaffolded project;
- `land-check` verifying the wrong thing when it reads a pull request through `gh` and `jq`, and so allowing a rule-breaking pull request to land;
- a crafted `git ls-remote` response that makes a generated project pin the wrong commit in its `land.yml`.

Out of scope: vulnerabilities in `git`, `jj`, `gh`, or `jq` themselves, which go to their own projects; and anything that needs control of your machine or GitHub account already.

## Dependencies and scanning

Quickening has no crate dependencies, so it builds from a fresh checkout with no network access, and has no dependency advisories to track.
Dependabot keeps its GitHub Actions and Rust toolchain pins current, and gitleaks scans for secrets at commit time and at push time ([ADR-0013](docs/decisions/0013-secret-scanning.md), [ADR-0018](docs/decisions/0018-push-scan-always-runs.md)), with GitHub's secret scanning and push protection on as a backstop.
