# ADR-0016: Quickening lints its own Markdown with the rules it gives every room, leaving the raw templates to the rendered check

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [#62](https://github.com/vixygrey/quickening/issues/62), [ADR-0015](0015-markdown-lint.md)

## Context

[ADR-0015](0015-markdown-lint.md) gives every room a `.markdownlint.jsonc` with line length off, and lints the Markdown each kind generates, but left Quickening's own Markdown unchecked.

Measured on 2026-12-14 with rumdl 0.4.2 and those rules, across Quickening's repository: 29 reports.

- 24 were in `templates/`: MD041 on `_kind.md`, `_layers.md`, and `_fragments/*.md`, which are one-line metadata and pieces of other files, not documents; and MD057 on links in `templates/base/AGENTS.md` and `README.md` to files only a generated project has.
- MD033 and MD041 on `README.md`, which centers its masthead and title in a `<div>`.
- MD076 five times on ADR-0004, whose list spaced one item, holding a table, with blank lines and the others without.

rumdl and markdownlint-cli both skip the paths a `.markdownlintignore` file lists.
markdownlint-cli 0.43.0 also reports MD038 on ADR-0004's `` `grievance: ` `` and the two like it, whose trailing space is the title prefix the record specifies; rumdl doesn't.

## Decision

- Quickening's repository has the same `.markdownlint.jsonc` as `base`, kept identical by the test that already compares its other shared files.
- `.markdownlintignore` leaves out `templates/`, which the `Markdown` job lints rendered, and `generated/`, where that job writes its projects.
- `README.md` turns MD033 and MD041 off in a first-line comment that says why.
- ADR-0004's list gets blank lines between its items. Its wording is unchanged.
- The `Markdown` job in `templates.yml` runs `rumdl check` on Quickening's own Markdown before it generates any project. It lives there, not in `ci.yml`, because `ci.yml` stays identical to the workflow Quickening writes for a Rust project.

## Consequences

Quickening's documents follow the same rules as every room's, and a change that breaks them fails CI.
Quickening's checks now include a tool its build doesn't need; it stays out of the Rust checks, and the build still needs no network.
The raw templates are checked only through what they render to, so a problem in a fragment shows up in the file that includes it.
markdownlint-cli still reports MD038 on ADR-0004; rumdl is the linter Quickening's CI runs, and an accepted record's wording isn't changed to satisfy a second linter.

## Alternatives considered

- **Lint `templates/` too, with per-file comments:** every fragment and metadata file would carry lint comments that end up in, or must be stripped from, rendered output.
- **Add the lint to `ci.yml`:** where Quickening's checks usually run, but `ci.yml` must match the workflow Rust projects get, and they don't need it.
- **Reword ADR-0004 so markdownlint-cli passes too:** both linters would agree, but it edits an accepted record to suit a tool the estate's CI doesn't run.
