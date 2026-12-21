## TypeScript checks

```sh
pnpm typecheck
pnpm lint
pnpm test
hedgewitch tend
```

Run all four before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.
`hedgewitch tend` checks the decision records and requirement areas against Muniment's formats ([ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)); install the Hedgewitch release the workflow names from Hedgewitch's [Releases](https://github.com/vixygrey/hedgewitch/releases) page.

- mise installs Node and pnpm at the major versions in `mise.toml`: run `mise trust && mise install` once after cloning.
- `strict` stays on in `tsconfig.json`. Never loosen a compiler option to get a change through.
- `pnpm lint` runs Prettier, which owns formatting (`pnpm format` fixes it), and ESLint with typescript-eslint's strict type-checked rules, which catch mistakes the type checker allows, such as an unhandled promise. Never disable a rule to get a change through; a disabled line needs a comment saying why the rule is wrong there.
- TypeScript stays on 6.x until typescript-eslint accepts TypeScript 7: today it accepts `>=4.8.4 <6.1.0`, so a Dependabot update to 7 fails `pnpm lint` and should be closed.
- The code also runs directly under Node, which strips types: import local files with their `.ts` extension, and use only syntax Node can strip (`erasableSyntaxOnly` refuses the rest, such as `enum`).
- No `any`. Use `unknown` and narrow it.
- Every error carries what happened, why, and what to do next. Never leave a promise rejection unhandled.
- Commit `pnpm-lock.yaml`, and install with `pnpm install --frozen-lockfile` in automation.
