# ADR-0002: Templates are embedded files layered by kind, with no template engine or dependencies

**Status:** Superseded by [ADR-0005](0005-template-layout.md)
**Date:** 2026-12-13
**Refs:** [ADR-0001](0001-record-decisions.md)

## Context

Quickening writes the same shared files for every project and adds language-specific files for some kinds.
Some shared files, such as `.gitignore`, `.editorconfig`, and the checks section of `AGENTS.md`, need different content per kind.
Templates kept as dotfiles inside the repository would take effect on the repository itself: a template `.gitignore` would ignore files in `templates/`.
A template engine or an embedding crate would add dependencies to keep current, and the tool needs to build from a fresh checkout with no network.

## Decision

- Templates live as plain files under `templates/<kind>/`, and `build.rs` embeds all of them into the binary.
- A new project gets the `base` layer first, then its kind's layer on top.
- A path component starting with `dot-` is written with a leading `.`, so `dot-gitignore` becomes `.gitignore`.
- A file ending in `.append` is added to the end of the same file from an earlier layer.
- `_fragments/<key>.md` fills `{{fragment:<key>}}`; a later layer's fragment replaces an earlier one's.
- `{{name}}`-style markers are filled from the command's options. A marker left over after rendering is an error, and nothing is written.
- Quickening uses only the Rust standard library.

## Consequences

Adding a kind means adding a folder; no code changes unless the kind needs a new variable.
The rules are simple enough to explain in one list, but there are no conditionals or loops in templates.
A kind that needs real logic would push against that limit, and would need a new decision.
Argument parsing is written by hand, so help text and errors are maintained manually.

## Alternatives considered

- **`cargo-generate` or another template engine:** more features, but an outside tool or several dependencies, and its own template syntax to learn.
- **`include_dir` and `clap`:** less code, but dependencies to keep current for little gain at this size.
- **A GitHub template repository:** no tool needed, but one template only, and no per-kind layering or values.
