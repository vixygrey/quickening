## SvelteKit checks

```sh
pnpm check
pnpm lint
pnpm test
pnpm build
pnpm exec vitest list | hedgewitch tend --tests -
```

Run all five before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.
`hedgewitch tend` checks the decision records and specs against Muniment's formats ([ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)); install the Hedgewitch release the workflow names from Hedgewitch's [Releases](https://github.com/vixygrey/hedgewitch/releases) page.
`pnpm check` runs `svelte-check` on the Svelte and TypeScript, `pnpm lint` runs Prettier, which owns formatting (`pnpm format` fixes it), and ESLint, which catches mistakes the type checker allows, such as an unhandled promise, `pnpm test` runs Vitest, and `pnpm build` writes the static site to `build/`.

- The site builds to static files with `adapter-static`: every page is prerendered, so it needs no server. Server rendering is a per-project decision, with its own decision record.
- `pnpm dev` runs the development server; `pnpm preview` serves the built site.
- mise installs Node and pnpm at the major versions in `mise.toml`: run `mise trust && mise install` once after cloning.
- `strict` stays on in `tsconfig.json`. Never loosen a compiler option to get a change through.
- TypeScript stays on 6.x until SvelteKit, `svelte-check`, and typescript-eslint all accept the TypeScript 7 release on offer: today SvelteKit and `svelte-check` accept `^6.0.0 || ^7.1.0` and typescript-eslint `>=4.8.4 <6.1.0`, so a Dependabot update to 7 fails the checks and should be closed.
- Import from `src/lib/` with `#lib`, including the file extension: `import { greeting } from "#lib/greeting.ts"`.
- No `any`. Use `unknown` and narrow it.
- Every error carries what happened, why, and what to do next. Never leave a promise rejection unhandled.
- Commit `pnpm-lock.yaml`, and install with `pnpm install --frozen-lockfile` in automation.
