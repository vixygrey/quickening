## Web checks

```sh
pnpm check
hedgewitch tend
```

Run both before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.
`hedgewitch tend` checks the decision records and requirement areas against Muniment's formats ([ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)); install the Hedgewitch release the workflow names from Hedgewitch's [Releases](https://github.com/vixygrey/hedgewitch/releases) page.
It checks formatting with Prettier, the HTML with html-validate, the CSS with stylelint, and the JavaScript with ESLint for mistakes and TypeScript, through its JSDoc comments, for types.
`pnpm format` fixes formatting.

- The site is the `site/` folder, served as it is: there is no build step. Preview it with any static server, for example `python3 -m http.server -d site`; browsers don't load JavaScript modules from `file://` pages.
- mise installs Node and pnpm at the major versions in `mise.toml`: run `mise trust && mise install` once after cloning.
- Type JavaScript with JSDoc comments, and never loosen `tsconfig.json` to get a change through.
- Every error carries what happened, why, and what to do next. Never leave a promise rejection unhandled.
- Commit `pnpm-lock.yaml`, and install with `pnpm install --frozen-lockfile` in automation.
