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
- A Rust project's release workflow also uploads the release evidence ([rust-releases](rust-releases.md)).

## Options considered

- **Drafts at creation (chosen):** the documents exist from the start, unfinished only where a person must decide.
- **Drafts without placeholders:** `tend` passes, though nothing in them is decided.
- **No flag, adopting later with `tend --adopt audited`:** the documents are written after the work they describe.

## Consequences

- A new audited project's CI fails on its drafts until they are finished, and the next steps say so.
- The drafts follow Hedgewitch's `--adopt`, and change when it does.

## History

- 2026-12-29: first recorded (#113).
- 2026-12-29: a Rust project's release workflow uploads the release evidence, because the Rust kind now writes one (#145); [the old text](https://github.com/vixygrey/quickening/blob/565efa89ec283de7f0b280b85531eae1f6958036/docs/decisions/audited-projects.md).
