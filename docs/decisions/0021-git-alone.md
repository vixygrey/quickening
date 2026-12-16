# ADR-0021: Every room uses git alone, and Quickening creates git repositories

**Status:** Accepted
**Date:** 2026-12-16, in UTC
**Refs:** [#80](https://github.com/vixygrey/quickening/issues/80), supersedes [ADR-0008](0008-jj-by-default.md), amends [ADR-0009](0009-lf-line-endings.md) and [ADR-0013](0013-secret-scanning.md), [ADR-0017](0017-gh-commands-without-asking.md), [ADR-0018](0018-push-scan-always-runs.md)

## Context

[ADR-0008](0008-jj-by-default.md) made Jujutsu (`jj`) the estate's default tool, colocated with git, and gave every workflow step in both.
On 2026-12-16 the owner decided to drop jj from the estate completely: from every room, and from every new project (#80).

Three other rules lean on jj or on ADR-0008:

- [ADR-0009](0009-lf-line-endings.md) asks jj users to set `working-copy.eol-conversion`, because jj doesn't read `.gitattributes`.
- [ADR-0013](0013-secret-scanning.md) runs the push-time secret scan through the `jj push` alias, because jj runs no git hooks.
- ADR-0008 also holds the rule that `gh` commands need approval, which [ADR-0017](0017-gh-commands-without-asking.md) amended.

git runs hooks only in a clone where they are installed, and cloning doesn't install them.
Read on 2026-12-16: of the owner's 12 local clones of estate repositories, 9 had a `.pre-commit-config.yaml` and no hook installed, so a plain `git push` from any of those 9 would have skipped the scan.

## Decision

- git is the only version control tool in every room. No room's workflow asks for jj or describes it.
- `quickening new` runs `git init` with `main` as the first branch, and never runs jj. If git is missing or fails, that is an error that says what to run.
- `--no-vcs` skips the repository, and `--no-git` stays as its alias.
- AGENTS.md gives the git commands for each workflow step, the settings that make git sign commits and tags, and the command that installs the hooks, to run once in each clone.
- The secret scan runs through git's installed `pre-commit` and `pre-push` hooks, and no longer through `jj push`. The rest of ADR-0013, and ADR-0018, stand.
- Line endings are set by `.gitattributes` alone. The rest of ADR-0009 stands.
- The `gh` approval rule stands as ADR-0017 states it: the commands it lists run without asking, and every other `gh` command needs the user's approval, each time.
- A test refuses any mention of jj in what any kind generates. Accepted decision records keep their text, because they are history.

## Consequences

There is one way to do each step, so AGENTS.md is shorter, and no second tool's releases need following.

- The secret scan now depends on each clone having its hooks installed. A clone without them commits and pushes unscanned, and only GitHub's push protection, where it is on, is left.
- git signs each commit as it is made and again as it is rebased, so a signing key that asks for a touch or a passphrase asks more often than signing at push did.
- Rewriting a pushed branch takes `git push --force-with-lease`, which jj's push did by itself.
- jj's operation log, which could undo any step, is gone; git's reflog covers commits, but not uncommitted changes.
- A project created by an earlier release keeps its `.jj/` directory until someone deletes it, and commits that only jj knew need a git branch first.
- Each existing room changes through its own issue and pull request, so rooms differ until the last one lands.

## Alternatives considered

- **Keep jj as an optional second tool:** no change for anyone who likes it, but every step stays documented twice and the secret scan keeps two paths.
- **Have `quickening new` install the hooks itself:** closes the gap for the first clone, but needs pre-commit on the machine and does nothing for later clones, which the written step covers.
- **Edit ADR-0008 in place:** accepted records change only through a new one.
