# ADR-0003: The estate's theme rules live in the master guide, and rooms link to them

**Status:** Accepted
**Date:** 2026-12-13
**Refs:** [#1](https://github.com/vixygrey/quickening/issues/1), [vixygrey/vixygrey#4](https://github.com/vixygrey/vixygrey/issues/4), [ADR-0001](0001-record-decisions.md)

## Context

Quickening's AGENTS.md, and the AGENTS.md template it writes into every new project, carried eleven "Identity rules" that said every room on the estate shares them.
"The estate" is the shared theme across the owner's repositories, and each repository is a "room" in it.
The rules were copied from Hexward ADR-0031 and Malefica ADR-0005, which were written for two MCP servers whose identifiers are read by models and copied from registries.
The other rooms never adopted them: Hallow names directories and files `estate`, Wychhollow names its host and binary `wych`, and Quickening's own `--room` option broke rule 1, which kept identifiers free of themed words.
The copy had also drifted from its source: Quickening dropped a sentence from rule 7 and added a word to rule 2.

## Decision

- The estate's shared rules for where the theme may appear live in one place: the [Theme rules](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#theme-rules) section of the master guide in `vixygrey/vixygrey`.
- A room's AGENTS.md links to that section instead of carrying a copy, and its brand guide's Voice section does the same.
- A room may adopt stricter rules of its own, recorded in that room; Hexward and Malefica do.
- Quickening adopts no stricter rules. Under the shared rules a name may be themed, so the `--room` option and the `{{room}}` template variable stay.
- The AGENTS.md template links to `https://github.com/{{owner}}/{{owner}}/blob/main/.assets/BRAND.md#theme-rules`, the same master guide its brand guide already points to.

## Consequences

The rules cannot drift between copies, and a change to them is one pull request to the master guide.
An agent working offline, or one that does not follow links, no longer sees the rules in AGENTS.md; it sees only the link and the instruction to follow it.
A project generated with `--owner` set to someone without a `<owner>/<owner>` repository containing that section gets a link that does not resolve until they write one.

## Alternatives considered

- **A copy of the rules in every AGENTS.md, as before:** readable offline, but every room must change together, and the copies had already drifted.
- **Keeping the eleven rules with an exception for `--room`:** fixes Quickening only, and still describes rules most rooms do not follow.
