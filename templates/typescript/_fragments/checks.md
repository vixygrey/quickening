## TypeScript checks

```sh
npm run typecheck
npm test
```

Run both before every pull request; CI, once it exists, runs the same commands.

- `strict` stays on in `tsconfig.json`. Never loosen a compiler option to get a change through.
- No `any`. Use `unknown` and narrow it.
- Every error carries what happened, why, and what to do next. Never leave a promise rejection unhandled.
- Commit `package-lock.json`, and install with `npm ci` in automation.
