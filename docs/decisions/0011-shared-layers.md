# ADR-0011: Kinds build on shared layers that live in templates/_layers/

**Status:** Accepted
**Date:** 2026-12-13, in UTC
**Refs:** [#35](https://github.com/vixygrey/quickening/issues/35), amends [ADR-0005](0005-template-layout.md)

## Context

[ADR-0005](0005-template-layout.md) gives every project the `base` layer, then its kind's layer, and says every entry in `templates/` is a kind.
The `typescript` kind carries the estate's pnpm and mise setup ([ADR-0010](0010-typescript-toolchain.md)), and the planned `web`, `sveltekit`, and `astro` kinds ([#36](https://github.com/vixygrey/quickening/issues/36), [#37](https://github.com/vixygrey/quickening/issues/37), [#38](https://github.com/vixygrey/quickening/issues/38)) need the same setup.
Copying it into each kind would mean changing it in four places.
Building one kind on another doesn't work either: a layer can add or replace files but never remove them, so a SvelteKit project built on `typescript` would carry that kind's `src/index.ts`.

## Decision

- Shared layers live in `templates/_layers/<name>/` and follow the same rules as any layer: `dot-` paths, `.append` files, and `_fragments/`.
- A shared layer is never a kind: `quickening kinds` doesn't list it, and `--kind` can't name it. It has no `_kind.md`, and it builds on no other layer.
- A kind names the shared layers it builds on, in order, separated by spaces, in a one-line `_layers.md`. A kind without one builds on `base` alone, and `base` can't have one.
- A project gets `base`, then each shared layer its kind names, then the kind's own layer.
- `build.rs` records each kind's layers. The build fails, naming the path and the fix, when `_layers.md` names a layer that doesn't exist, names one twice, or isn't one line, or when a shared layer has a `_kind.md` or `_layers.md`.
- The `node` layer holds the pnpm and mise setup that every Node kind shares: `mise.toml`, Dependabot's npm updates, and the `.editorconfig`, `.gitattributes`, and `.gitignore` additions. The `typescript` kind builds on it.

## Consequences

A change to the shared Node setup is made once, and a new Node kind gets it by naming `node`.
Moving the files into `node` left the `typescript` kind's output byte for byte the same, compared on 2026-12-13.
A shared layer still can't remove a file, so a file in `node` reaches every kind that names it; anything only some Node kinds want belongs in those kinds.
Shared layers don't build on each other, so a kind that needs two of them names both, in order.

## Alternatives considered

- **Copy the shared files into each kind:** no new rule, but four copies of the same setup to keep in step.
- **Let a kind build on another kind:** no new folder, but the kind it builds on brings files that can't be removed, such as `src/index.ts`.
- **Let a layer delete a lower layer's file:** makes building on kinds work, but every reader of a kind would have to trace which files a later layer takes away.
