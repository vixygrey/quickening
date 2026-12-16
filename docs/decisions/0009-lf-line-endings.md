# ADR-0009: Every room stores text with LF line endings, through .gitattributes and jj's EOL setting

**Status:** Accepted, amended by [ADR-0021](0021-git-alone.md)
**Date:** 2026-12-13, in UTC
**Refs:** [#30](https://github.com/vixygrey/quickening/issues/30), [ADR-0008](0008-jj-by-default.md), [malefica-mcp#41](https://github.com/vixygrey/malefica-mcp/issues/41)

## Context

No room had a `.gitattributes`, so whether a file with CRLF line endings was stored with CRLF or LF depended on each person's settings.
Every room's `.editorconfig` asks for `end_of_line = lf`, but only editors enforce it.

Since [ADR-0008](0008-jj-by-default.md) the estate uses jj by default, and jj doesn't read git's settings.
malefica-mcp#41 measured, with git 2.56.1 and jj 0.48.0, that jj and git store a CRLF text file the same way only when both normalize line endings: `* text=auto eol=lf` for git, and `working-copy.eol-conversion = "input"` for jj.
When they disagree, Malefica's pull request check refuses a file that a passing run observed.
On 2026-12-13, in a project Quickening created, a CRLF file committed by git was stored as LF, and the same file in jj with `input` was stored as the same blob that `git hash-object --path` reports.

## Decision

- Every new project gets a `.gitattributes` containing `* text=auto eol=lf`, and Quickening has the same file, which a test keeps identical to the template.
- jj users set `working-copy.eol-conversion = "input"`, which AGENTS.md's jj configuration block includes, before creating or cloning a repository.
- A room that already has CRLF committed renormalizes it once (`git add --renormalize .`) when it adds the file.

## Consequences

git stores every text file with LF line endings on every machine, whatever `core.autocrlf` says, and jj does the same, so git, jj, and Malefica agree on every text file.
`eol-conversion` applies only to files jj reads after it is set; a CRLF file already in a jj working copy keeps its bytes until it is rewritten.
A file that must keep CRLF, such as a Windows batch file, needs its own `-text` or `eol=crlf` line, and jj's `input` would still convert it, because jj doesn't read `.gitattributes`.
jj never runs git's clean filters, so a room that needs LFS or git-crypt can't commit those files with jj.
jj decides a file is binary by finding a NUL byte, which differs from git's check, so a file that only one of them treats as text could still be stored differently.

## Alternatives considered

- **`core.autocrlf = input` for everyone:** has the same effect for git, but it lives in each person's configuration, so a new contributor or machine can miss it.
- **Rely on `.editorconfig`:** already asks for LF, but only editors read it, not git or jj.
- **No normalization, with `eol-conversion` off in jj:** jj and git agree when no setting converts anything, but CRLF can then reach a room's history.
