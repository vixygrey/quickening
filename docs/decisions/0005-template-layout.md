# ADR-0005: Templates are embedded files layered by kind, with kinds read from their folders and an escape for `{{`

**Status:** Accepted, amended by [ADR-0011](0011-shared-layers.md)
**Date:** 2026-12-13
**Refs:** [#2](https://github.com/vixygrey/quickening/issues/2), supersedes [ADR-0002](0002-template-layout.md)

## Context

[ADR-0002](0002-template-layout.md) set how templates are laid out and rendered, and two parts of it no longer hold.

- It said adding a kind means adding a folder, but the kinds were also listed by hand in `src/main.rs`, and nothing checked that the list and the folders agreed.
- Any `{{` left after rendering was an error, so a template could not contain a literal `{{`. That ruled out GitHub Actions workflows (`${{ }}`), Rust format strings, and Handlebars.

Rendering also replaced each marker with a plain find-and-replace, which cannot support an escape: in `{{{{name}}` the `{{name}}` inside would be filled before the escape was seen.

## Decision

- Templates live as plain files under `templates/<kind>/`, and `build.rs` embeds all of them into the binary.
- Every entry in `templates/` is a kind's folder. Each holds `_kind.md`, one line summarizing the kind for `quickening kinds`, which is read at build time and never written into a project.
- `build.rs` builds the list of kinds from those folders, `base` first and the rest sorted. The build fails, naming the path and the fix, if `base` is missing, a kind's folder has no `_kind.md` or more than one line in it, a kind's name is not lowercase letters, digits, and hyphens, or a file sits directly in `templates/`.
- A new project gets the `base` layer first, then its kind's layer on top.
- A path component starting with `dot-` is written with a leading `.`, so `dot-gitignore` becomes `.gitignore`.
- A file ending in `.append` is added to the end of the same file from an earlier layer.
- `_fragments/<key>.md` fills `{{fragment:<key>}}`; a later layer's fragment replaces an earlier one's. A fragment can't contain another fragment.
- `{{<key>}}` is filled from the command's options and from values Quickening works out, such as the date.
- Markers are filled in one pass from left to right. `{{{{` writes a literal `{{`. Filled text is never scanned again, so a value can't form a marker.
- Any other `{{`, including one with no closing `}}`, is an error, and nothing is written.
- Quickening uses only the Rust standard library. The rules for reading `templates/` live in `src/layout.rs`, which `build.rs` and the tests share.

## Consequences

Adding a kind means adding a folder with a `_kind.md`, and a mistake in the folder stops the build instead of shipping.
A kind that needs a new variable or a step after creating still needs code, as the Rust toolchain pin and the TypeScript install note do today.
A template that wants a literal `{{` writes `{{{{`, which is noisy in files with many, such as a GitHub Actions workflow.
There are still no conditionals or loops in templates; a kind that needs real logic would need a new decision.
Argument parsing is written by hand, so help text and errors are maintained manually.

## Alternatives considered

- **Kinds listed by hand, with a test that the list matches the folders:** catches drift, but adding a kind still means editing code, which ADR-0002 meant to avoid.
- **A `.verbatim` suffix that copies a file without filling it:** keeps workflow files clean, but such a file could never use a variable such as the project name.
- **Namespaced markers such as `{{q:name}}`, with any other `{{` passed through:** no escaping needed, but every template changes, and a marker that loses its prefix by mistake is no longer caught.
- **Kind settings in KDL (`kind.kdl`):** room for structured settings such as notes and required tools, but it needs a dependency and its own decision, and a one-line summary does not need it yet.
- **`cargo-generate` or another template engine, `include_dir`, `clap`, or a GitHub template repository:** rejected for the reasons in [ADR-0002](0002-template-layout.md), which still hold.
