# ADR-0018: The push-time gitleaks scan always runs, because a secret added and removed within one push changes no file

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [#67](https://github.com/vixygrey/quickening/issues/67), amends [ADR-0013](0013-secret-scanning.md)

## Context

[ADR-0013](0013-secret-scanning.md) added a `pre-push` gitleaks hook that scans `$PRE_COMMIT_FROM_REF..$PRE_COMMIT_TO_REF`, the commits being pushed.
It recorded that "pre-commit skips a hook when the range changes no files, which can't hide a secret, since adding one changes a file".
That is wrong for one case: a secret added in one commit and removed in a later commit of the same push changes no file across the range, though both commits, and the secret, are pushed.

Measured on 2026-12-14 with pre-commit 4.7.0 and gitleaks 8.30.1, in a repository with Quickening's `.pre-commit-config.yaml`, pushing a commit that added a fake GitHub token and a commit that removed it:

- The push-stage hook printed "(no files to check) Skipped", and the push would have gone ahead.
- With `always_run: true` and `pass_filenames: false` on that hook, the same range failed with gitleaks' `github-pat` finding in the commit that added the token, and a clean range passed.

The gap was found while moving vixentec-site's own hooks to push time (vixygrey/vixentec-site#33).

## Decision

- The push-stage gitleaks hook has `always_run: true`, so pre-commit runs it whatever files the range changes, and `pass_filenames: false`, since it scans commits, not files.
- A test keeps both on that hook in every kind's `.pre-commit-config.yaml`, and Quickening's own copy stays identical to the template's.
- ADR-0013's other decisions are unchanged.
- Any other hook that checks the commits being pushed, rather than the files they change, needs the same two settings; a room adding one follows this record.

## Consequences

A secret is refused at push time even when a later commit in the same push removes it.
The hook now runs on every push, including pushes that change no file, which costs a gitleaks scan of the outgoing commits each time; for a branch of a few commits that is well under a second.
Every room that already has the file needs the same two lines, through its own issue.

## Alternatives considered

- **Leave the hook as it is:** GitHub's push protection still refuses known token formats at GitHub, but it knows fewer rules than gitleaks, acts after the secret is in local history, and needs a paid plan for private repositories.
- **Scan every commit on the branch instead of the range:** catches the case too, but rescans commits that are already pushed, on every push.
