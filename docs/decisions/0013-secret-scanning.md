# ADR-0013: Every project scans for secrets with gitleaks through pre-commit, at commit time with git and at push time with jj

**Status:** Accepted, amended by [ADR-0018](0018-push-scan-always-runs.md) and [ADR-0021](0021-git-alone.md)
**Date:** 2026-12-14, in UTC
**Refs:** [#56](https://github.com/vixygrey/quickening/issues/56), [vixygrey/hallow#232](https://github.com/vixygrey/hallow/issues/232), [ADR-0008](0008-jj-by-default.md)

## Context

Most of the estate's repositories are public, so a secret that reaches GitHub is exposed even if it is removed later.
The owner scans for secrets with pre-commit hooks, but jj, the estate's default since [ADR-0008](0008-jj-by-default.md), never runs git hooks and has no hook system of its own (jj 0.48).
GitHub's push protection catches only known secret formats, at GitHub, after the secret is already in local history, and doesn't know custom rules such as private hostnames.

Measured on 2026-12-13 and 2026-12-14 with gitleaks 8.30.1 and pre-commit 4.7.0, in jj repositories with a fake AWS key committed:

- gitleaks' published pre-commit hook runs `gitleaks git --pre-commit --staged`, so run over a range of commits it scanned the empty staging area and passed. `gitleaks git --log-opts="<base>..<head>"` over the same commits found the key.
- The same hook, with its `entry` overridden to scan `$PRE_COMMIT_FROM_REF..$PRE_COMMIT_TO_REF` at the `pre-push` stage, refused the leaking commit and passed a clean one, while the unchanged hook at the `pre-commit` stage refused a staged secret with git and passed a clean commit.
- pre-commit skips a hook when the range changes no files, which can't hide a secret, since adding one changes a file.

GitHub's documentation (read 2026-12-14) says Dependabot updates pre-commit hook revisions (`package-ecosystem: pre-commit`), and tracks releases for a SHA-pinned `rev` only through a `# frozen: <version>` comment; without one it moves to the default branch's newest commit.

## Decision

- Every kind writes a `.pre-commit-config.yaml` with gitleaks' own hook, pinned by full commit SHA with a `# frozen:` comment, twice:
  - at the `pre-commit` stage, unchanged, scanning staged changes before a git commit;
  - at the `pre-push` stage, its `entry` overridden to scan the commits being pushed.
- With jj, push with `jj push`, the estate's alias from Hallow's jj configuration, which runs the `pre-push` stage over the outgoing commits and then `jj git push`. AGENTS.md says never to push with plain `jj git push`.
- With git, install both hooks once: `pre-commit install --hook-type pre-commit --hook-type pre-push`.
- Every kind's Dependabot configuration updates the pre-commit revision weekly with the 7-day cooldown; `base` gets a Dependabot configuration for this alone.
- Quickening's own repository has the same file, kept identical to the template by a test.

## Consequences

A secret is refused on the machine, before it leaves, whichever tool made the commit, as long as the push goes through `jj push` or git's installed hooks.
Plain `jj git push`, or a git clone without the hooks installed, skips the scan; that is the same gap as `--no-verify`, closed only by the written rule and by GitHub's push protection where it is on.
The `jj push` alias lives in Hallow, so a machine Hallow doesn't manage needs it copied by hand.
pre-commit builds gitleaks from source on first use, which needs the network and Go's toolchain download the first time.
The scan uses gitleaks' default rules; a room with private terms, such as hostnames, adds its own rules or hooks to the same file.

## Alternatives considered

- **gitleaks' published hook alone:** simplest, but it scans nothing at push time under jj, as measured.
- **The `jj push` alias calling gitleaks directly, with no pre-commit file:** works for jj, but git users get nothing, and a room's own hooks would need a second place to live.
- **Relying on GitHub's push protection:** no setup, but it knows only partner secret formats, acts after the secret is in history, and needs a paid plan for private repositories.
