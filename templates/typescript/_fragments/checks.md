## TypeScript checks

```sh
pnpm typecheck
pnpm test
```

Run both before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.

- mise installs Node and pnpm at the major versions in `mise.toml`: run `mise trust && mise install` once after cloning.
- `strict` stays on in `tsconfig.json`. Never loosen a compiler option to get a change through.
- The code also runs directly under Node, which strips types: import local files with their `.ts` extension, and use only syntax Node can strip (`erasableSyntaxOnly` refuses the rest, such as `enum`).
- No `any`. Use `unknown` and narrow it.
- Every error carries what happened, why, and what to do next. Never leave a promise rejection unhandled.
- Commit `pnpm-lock.yaml`, and install with `pnpm install --frozen-lockfile` in automation.
