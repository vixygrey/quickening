# ADR-0014: Node kinds lint with ESLint and format with Prettier, so the TypeScript kinds stay on TypeScript 6

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [#54](https://github.com/vixygrey/quickening/issues/54), amends [ADR-0010](0010-typescript-toolchain.md)

## Context

The Node kinds checked types (TypeScript, `svelte-check`, `astro check`), and the `web` kind formatting, HTML, and CSS, but nothing linted the code itself.
AGENTS.md says to leave no promise rejection unhandled and to use no `any`, and no tool enforced either.
Only the `web` kind had a formatter.

Measured on 2026-12-14 with `npm view` and generated projects:

- The current releases were ESLint 10.17.0, typescript-eslint 8.75.0, eslint-plugin-svelte 3.24.1, eslint-plugin-astro 3.2.3, Prettier 3.10.2, prettier-plugin-svelte 4.2.0, and prettier-plugin-astro 1.1.2.
- typescript-eslint, whose type-checked rules catch an unhandled promise, accepts TypeScript `>=4.8.4 <6.1.0`. TypeScript 7.0.2's package exports only its version and an unstable API, not the compiler API typescript-eslint uses.
- With TypeScript 6.0.3, typescript-eslint's strict type-checked rules reported `no-floating-promises` and `no-explicit-any` in a `.ts` file of the `typescript`, `sveltekit`, and `astro` kinds and in a `.svelte` component; ESLint's recommended rules reported an undefined variable in the `web` kind's JavaScript. Prettier refused badly formatted code, and `pnpm format` fixed it.
- `svelte-check` type-checks `eslint.config.js` with SvelteKit's `checkJs`, which needs Node's types for `import.meta.dirname`.

## Decision

- Every Node kind lints with ESLint and formats with Prettier. ESLint checks only for mistakes; Prettier owns formatting, so the two don't overlap.
  - `typescript`, `sveltekit`, and `astro` run typescript-eslint's strict type-checked rules (for `astro`, on `.ts` files, with eslint-plugin-astro's rules on `.astro` files), plus eslint-plugin-svelte for `sveltekit`.
  - `web` runs ESLint's recommended rules on its browser JavaScript, and keeps TypeScript 7 for `checkJs`, which typescript-eslint doesn't touch.
- `typescript`, `sveltekit`, and `astro` run `pnpm lint` (Prettier, then ESLint) and `pnpm format`; `web` adds ESLint to `pnpm check`. AGENTS.md, CI, and Quickening's templates workflow run the same commands.
- The `typescript` kind moves from TypeScript 7.0.2 to 6.0.3, as `sveltekit` and `astro` already use, so every TypeScript kind gets the type-checked rules. Quickening's own Dependabot ignores TypeScript 7 for those three templates until typescript-eslint accepts it.
- The `node` layer's `.prettierignore` leaves out lockfiles, build output, and Markdown, which follows the estate's writing rules, such as one sentence per line, not Prettier's.
- SvelteKit's `eslint.config.js` references Node's types itself, and the kind adds `@types/node`, since the file runs in Node.

## Consequences

An unhandled promise, an `any`, or code Prettier didn't format fails the checks in every Node kind, locally and in CI.
The TypeScript kinds give up TypeScript 7's faster compiler until typescript-eslint supports it; projects' own Dependabot can't hold TypeScript back per kind, so their update pull requests to 7 fail the checks and are closed, as their AGENTS.md says.
Type-checked rules don't reach the TypeScript inside `.astro` files' frontmatter.
Every Node project installs more packages, and `pnpm lint` adds to each check run.

## Alternatives considered

- **Keep TypeScript 7 and lint without type information:** keeps the faster compiler, but loses the unhandled-promise check, the main reason for adding ESLint.
- **Prettier only where it was, in `web`:** a smaller change, but three kinds would stay unformatted by any tool.
- **ESLint formats too, with ESLint Stylistic:** one tool, but it doesn't format HTML, CSS, Svelte markup, or Astro templates the way Prettier does.
