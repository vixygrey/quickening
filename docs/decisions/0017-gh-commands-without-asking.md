# ADR-0017: A short, named list of gh commands runs without asking; every other gh command still needs approval

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [#65](https://github.com/vixygrey/quickening/issues/65), amends [ADR-0008](0008-jj-by-default.md)

## Context

[ADR-0008](0008-jj-by-default.md) made every `gh` command need the user's approval, each time, reads included.
In practice almost every step of the estate's workflow runs `gh`, and most of those runs read: listing and reading issues, and checking a pull request's status and checks.
Asking before each read turned the work into a stream of approvals, which the user granted every time.
ADR-0008 turned down approval only for commands that change something, because deciding what counts as a change is a judgment the rule is meant to remove.

On 2026-12-14 the owner listed the commands that may run without asking (#65), and then settled three details:
`gh issues *` means `gh issue *`, without `delete` and `transfer`, which can't be undone; and `gh pr checks`, `view`, and `list` join `gh pr status`, since they only read.

## Decision

- These `gh` commands run without asking first:
  - every `gh issue` command except `gh issue delete` and `gh issue transfer`;
  - `gh pr create`, `gh pr checkout`, `gh pr status`, `gh pr checks`, `gh pr view`, and `gh pr list`;
  - `gh run list`, `gh run watch`, and `gh run view`.
- Every other `gh` command still needs the user's approval, each time, before it runs: for example `gh pr merge`, `gh pr edit`, `gh pr comment`, `gh repo`, `gh release`, and `gh api`.
- The list names commands, not kinds of command, so no judgment about what changes something is needed; changing the list needs a new record.
- Quickening's AGENTS.md and the one it writes for every room carry the list.

## Consequences

Reading issues and checking pull requests no longer stops for approval, and creating, commenting on, and closing issues doesn't either.
An agent can still change what others see without asking: issue comments, new issues, closed issues, and opened pull requests are public, so a mistake there is visible until someone corrects it.
Merging, editing a pull request, deleting or moving an issue, and anything through `gh api` still stop for the user.
Every room picks the list up through its own alignment pull request; until then, its AGENTS.md still asks before every `gh` command.

## Alternatives considered

- **Keep ADR-0008 as it is:** the strictest, but every read stops for an approval that is always given.
- **Approval only for commands that change something:** ADR-0008's rejected alternative, still rejected: it needs a judgment call for each command.
- **All of `gh issue`, including `delete` and `transfer`:** matches the owner's first wording, but both can't be undone, so they keep their approval.
