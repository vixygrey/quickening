---
status: accepted
area: templates
scope: repo
---

# Audited projects

`quickening new --audited` starts a project of any kind under Muniment's [audited profile](https://github.com/vixygrey/muniment/blob/main/docs/decisions/audited-profile.md), with the profile's documents drafted for a person to finish, rather than leaving it to adopt the profile later.
A project that may face audits keeps its proof from the first commit.
The cost is a new project whose `tend` fails until its drafts are finished.

## Decision

- `--audited` writes `docs/decisions/audited.md` as a proposed record, `docs/data-inventory.md`, `docs/threat-model.md`, and `AI-DECLARATION.md`, drafted as `hedgewitch tend --adopt audited` drafts them, with each part a person decides marked as unwritten.
- It adds `## AI assistance` right after `## Verification` in the pull request template, and a Requirements affected field to the Grievance form.
- Rust projects also get a `deny.toml` allowing exactly Muniment's [licence allow-list](https://github.com/vixygrey/muniment/blob/main/docs/decisions/licence-policy.md), checked by `cargo deny check licenses` in AGENTS.md's checks and the `Checks` job.
- The Rust kind's release workflow, and the release evidence it uploads, are #145's.

## Options considered

- **Drafts at creation (chosen):** the documents exist from the start, unfinished only where a person must decide.
- **Drafts without placeholders:** `tend` passes, though nothing in them is decided.
- **No flag, adopting later with `tend --adopt audited`:** the documents are written after the work they describe.

## Consequences

- A new audited project's CI fails on its drafts until they are finished, and the next steps say so.
- The drafts follow Hedgewitch's `--adopt`, and change when it does.

## History

- 2026-12-29: first recorded (#113).
