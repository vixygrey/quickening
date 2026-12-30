---
status: accepted
area: templates
scope: repo
---

# Templates

Quickening's templates are plain files embedded when it is built, layered from `base` through shared layers to the kind, rather than written in a template engine. Quickening has no dependencies and builds offline. The cost is templates without conditionals or loops.

## Decision

- Templates are files under `templates/<kind>/`, which `build.rs` embeds; each kind's folder has a one-line `_kind.md`, and `base` is listed first.
- Shared layers live in `templates/_layers/<name>/`; a kind names its layers, in order, in a one-line `_layers.md`, and a project gets `base`, those layers, then the kind.
- `--audited` adds the `audited` profile layer, `templates/_profiles/audited/`, after the kind, then `templates/_profiles/audited-<kind>/` when it exists ([audited-projects](audited-projects.md)).
- A `dot-` path component becomes `.`, an `.append` file adds to an earlier layer's file, and `_fragments/<key>.md` fills `{{fragment:<key>}}`.
- `{{<key>}}` markers are filled in one pass; `{{{{` writes `{{`, and any other `{{` stops the run before anything is written.
- `build.rs` fails, naming the path and the fix, on a malformed kind or layer.
- Quickening uses only the Rust standard library.

## Options considered

- **Embedded layered files (chosen):** no dependencies.
- **A template engine such as `cargo-generate`:** more features, but dependencies and a syntax to learn.
- **Kinds built on other kinds:** no new folder, but files that can't be removed.

## Consequences

- A new kind is a folder; a mistake in it stops the build.
- A shared layer can't remove a file.
- Workflow templates write `${{{{` for each `${{`.
- Argument parsing and help text are written by hand.

## History

- 2026-12-13: first recorded, from [ADR-0002](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0002-template-layout.md), with embedded layered files (#85).
- 2026-12-13: kinds read from their folders, and `{{{{` ([ADR-0005](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0005-template-layout.md), [quickening#2](https://github.com/vixygrey/quickening/issues/2)).
- 2026-12-13: shared layers ([ADR-0011](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0011-shared-layers.md), [quickening#35](https://github.com/vixygrey/quickening/issues/35)).
- 2026-12-18: consolidated into this topic file (#85).
- 2026-12-18: the one-sentence decision becomes a decision paragraph (#104); [the old text](https://github.com/vixygrey/quickening/blob/be470b9f12a127c53dcfa06d23564e0d18b2e604/docs/decisions/templates.md).
- 2026-12-29: `--audited` adds profile layers after the kind, because audited projects need files and fragments every kind shares (#113); [the old text](https://github.com/vixygrey/quickening/blob/da8e172c5a4fb1aa02ed7896d4b33d6c7e1ddb4e/docs/decisions/templates.md).
