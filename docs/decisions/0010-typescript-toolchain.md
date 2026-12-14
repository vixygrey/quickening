# ADR-0010: TypeScript projects use pnpm, take Node and pnpm from mise, and pin their compiler exactly

**Status:** Accepted, amended by [ADR-0014](0014-linting-and-formatting.md)
**Date:** 2026-12-13, in UTC
**Refs:** [#11](https://github.com/vixygrey/quickening/issues/11), [ADR-0006](0006-rust-toolchain-pin.md)

## Context

The TypeScript kind wrote a `package.json` with no dependencies and told the user to run `npm install --save-dev typescript @types/node`, so the compiler version depended on the day, and the AGENTS.md checks named npm.
The estate's owner manages packages with pnpm and tools with mise.
[ADR-0006](0006-rust-toolchain-pin.md) settled the Rust kind: an exact starting version, kept current by Dependabot.

Measured on 2026-12-13 with `npm view` and a generated project:

- The latest releases were TypeScript 7.0.2, the compiler rewritten in Go, and `@types/node` 26.6.12, matching Node 26, the long-term support release since October.
- TypeScript 7 loads no `@types` packages unless `types` lists them, so `node:test` failed to typecheck until `"types": ["node"]` was set.
- With pnpm 12.3.4, `pnpm install` wrote `pnpm-lock.yaml` with `lockfileVersion: '9.0'`; typecheck, build, `node --test`, and running a `.ts` file directly with Node all passed.
- `erasableSyntaxOnly` refused an `enum`, which Node's type stripping can't run, and `rewriteRelativeImportExtensions` let `.ts` imports both run under Node and build to `.js`.
- With `pnpm = "12"` in `mise.toml`, mise resolved pnpm 12.29.0.

## Decision

- The TypeScript kind uses pnpm: AGENTS.md's checks are `pnpm typecheck` and `pnpm test`, automation installs with `pnpm install --frozen-lockfile`, and `pnpm-lock.yaml` is committed and marked generated in `.gitattributes`.
- `package.json` lists `typescript` and `@types/node` at exact versions (7.0.2 and 26.6.12), and Dependabot's npm updater, which reads pnpm's lockfile, keeps them current in each project.
- Quickening's own Dependabot also watches `templates/typescript/`, so the versions new projects start on stay current, as Quickening's own Rust pin does under ADR-0006.
- A `mise.toml` pins Node and pnpm to major versions (`node = "26"`, `pnpm = "12"`); mise installs the newest release of each. Base and Rust projects get no `mise.toml`, because Rust's toolchain stays with rustup and `rust-toolchain.toml`.
- `tsconfig.json` adds `"types": ["node"]`, `verbatimModuleSyntax`, `erasableSyntaxOnly`, and `rewriteRelativeImportExtensions`, so the code also runs directly under Node. `verbatimModuleSyntax` already implies `isolatedModules`, so that option isn't listed.
- Quickening doesn't install anything: the next step tells the user to run `mise trust && mise install`, then `pnpm install`, so creating a project stays offline.

## Consequences

A new TypeScript project starts on a known compiler, and its dependencies, and Quickening's starting versions, get update pull requests.
Node and pnpm move within a major version without a bot, but not byte for byte: two machines can run different patch releases, and a new major version is a manual change to the template.
Dependabot can't read `mise.toml`, so nothing proposes those major-version changes.
`pnpm-lock.yaml` doesn't exist until the user runs `pnpm install`, so `pnpm install --frozen-lockfile` fails in a project that hasn't done that yet.
That Dependabot reads pnpm 12's lockfile, and that it updates the template's `package.json`, whose name is still a `{{name}}` marker, are expected from its documentation and the lockfile version, not yet observed; the first Dependabot runs will show it.
`tsc` also compiles test files into `dist/`, since `include` covers all of `src/`.

## Alternatives considered

- **npm, as before:** matches Hallow and Wychhollow today, but not how the owner works.
- **Exact versions in `mise.toml`:** fully reproducible, but Dependabot can't update them, so they would go stale.
- **A `packageManager` field naming an exact pnpm:** records the version in `package.json`, but pnpm then fetches that exact release, which needs the network and repeats what `mise.toml` already says.
- **Running `pnpm install` while creating the project:** writes the lockfile at once, but needs the network, which ADR-0007 keeps creating a project from needing.
