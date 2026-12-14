# ADR-0008: Every room uses jj by default, colocated with git, and asks before every gh command

**Status:** Accepted, amended by [ADR-0017](0017-gh-commands-without-asking.md)
**Date:** 2026-12-13, in UTC
**Refs:** [#25](https://github.com/vixygrey/quickening/issues/25)

## Context

AGENTS.md and its template assumed git: the workflow was headed "Git workflow" and used git's words, and Quickening ran `git init` for every new project.
The estate's owner uses Jujutsu (`jj`) day to day, and Hallow configures it.
GitHub only understands git, so every repository must stay an ordinary git repository on GitHub.
jj doesn't sign commits unless it is configured to, but every commit must be signed.
Agents also ran `gh` commands, which read from and act on GitHub, without asking first.

On 2026-12-13, with jj 0.48.0, `jj git init --colocate` created `.jj/` and `.git/` side by side, and jj's rebase flag was `-o`/`--onto`.

## Decision

- jj is the default tool, and git is the fallback for what jj can't do. Every repository is colocated, so GitHub and git tools see an ordinary git repository.
- AGENTS.md's workflow section is "Version control". It gives each step in both tools, and how to make jj sign commits. The workflow rules (trunk, branches, atomic commits, signing, pull requests) hold whichever tool makes the commit.
- Every `gh` command needs the user's approval, each time, before it runs, reads included. Approval for one command never covers the next.
- `quickening new` runs `jj git init --colocate` when jj is installed, and `git init -b main` when it isn't, saying so with the command to add jj later.
- If jj is installed but fails, that is an error, not a switch to git, which would hide the failure.
- `--no-vcs` skips the repository; `--no-git`, its old name, stays as an alias.

## Consequences

A new room works with jj from its first command, and stays usable by anyone with only git.
AGENTS.md is longer, because every workflow step appears twice.
An agent can't use `gh` without stopping for the user each time, so work that touches GitHub is slower and needs the user present.
A repository created on a machine without jj is git alone until someone runs `jj git init --colocate` in it.
jj's commands and flags change between releases, so the table in AGENTS.md needs checking against new jj releases.

## Alternatives considered

- **git only, as before:** nothing to change, but it doesn't describe how the estate works.
- **Always run jj, and stop without it:** consistent, but Quickening would need jj on every machine.
- **jj without colocation:** keeps `.git/` out of the working tree, but git tools and editors would no longer see the repository.
- **Approval only for `gh` commands that change something:** fewer stops, but deciding what counts as a change is a judgment the rule is meant to remove.
