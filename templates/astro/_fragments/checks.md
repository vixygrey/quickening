## Astro checks

```sh
pnpm check
pnpm test
pnpm build
```

Run all three before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.
`pnpm check` runs `astro check` on the Astro and TypeScript, `pnpm test` runs Vitest, and `pnpm build` writes the static site to `dist/`.

- The site builds to static files, Astro's default: every page is rendered at build time, so it needs no server. Server rendering is a per-project decision, with its own decision record.
- `pnpm dev` runs the development server; `pnpm preview` serves the built site.
- mise installs Node and pnpm at the major versions in `mise.toml`: run `mise trust && mise install` once after cloning.
- `strict` stays on in `tsconfig.json`. Never loosen a compiler option to get a change through.
- TypeScript stays on 6.x until `@astrojs/check` accepts TypeScript 7: today it accepts `^5.0.0 || ^6.0.0`, so a Dependabot update to 7 fails `pnpm check` and should be closed.
- No `any`. Use `unknown` and narrow it.
- Every error carries what happened, why, and what to do next. Never leave a promise rejection unhandled.
- Commit `pnpm-lock.yaml`, and install with `pnpm install --frozen-lockfile` in automation.
