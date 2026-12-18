---
status: accepted
date: 2026-12-18
area: templates
scope: repo
---

# The Node kinds

Every Node kind shares one `node` layer for its setup, and creating a project installs nothing, rather than each kind keeping its own copy and installing at once. The setup is written once, and creating a project stays offline. The cost is that `pnpm-lock.yaml` exists only after the first `pnpm install`.

## Decision

- Every Node kind names the `node` layer, which writes `mise.toml`, `pnpm-workspace.yaml`, the CI workflow, Dependabot's npm updates, and the `.editorconfig`, `.gitattributes` and `.gitignore` additions.
- Creating a project installs nothing; the next steps say to run `mise trust && mise install`, then `pnpm install`.
- Quickening's own Dependabot watches each Node kind's template, so new projects start on current versions, and holds TypeScript at 6 where typescript-eslint doesn't yet support 7.

## Options considered

- **A shared layer, no install (chosen):** one copy, offline.
- **Running `pnpm install` while creating:** writes the lockfile, but needs the network.
- **The setup copied into each kind:** several copies to keep in step.

## Consequences

- `pnpm install --frozen-lockfile` fails in a project that hasn't run `pnpm install` yet.
- A file in `node` reaches every Node kind; anything only some want belongs in those kinds.

## History

- 2026-12-13: the TypeScript kind's toolchain and install ([ADR-0010](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0010-typescript-toolchain.md), [quickening#11](https://github.com/vixygrey/quickening/issues/11)).
- 2026-12-13: the shared `node` layer ([ADR-0011](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0011-shared-layers.md), [quickening#35](https://github.com/vixygrey/quickening/issues/35)).
- 2026-12-14: TypeScript held at 6 for the templates ([ADR-0014](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0014-linting-and-formatting.md), [quickening#54](https://github.com/vixygrey/quickening/issues/54)).
- 2026-12-18: consolidated into this topic file; the toolchain itself is Muniment's [toolchains](https://github.com/vixygrey/muniment/blob/main/docs/decisions/toolchains.md) (#85).
- 2026-12-18: the one-sentence decision becomes a decision paragraph (#104); [the old text](https://github.com/vixygrey/quickening/blob/be470b9f12a127c53dcfa06d23564e0d18b2e604/docs/decisions/node-kinds.md).
