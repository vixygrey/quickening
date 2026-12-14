<!-- markdownlint-disable MD033 MD041 -->
<!-- MD033 and MD041 are off: the masthead and title are centered with HTML, which Markdown can't do, so the file starts with a <div>, not a heading. -->
<div align="center">

<!-- masthead: painted by Gildframe once it can hold a brush -->

# 🌱 Quickening

**Every room on the estate begins as a seedling.**

*The nursery of the estate.*

</div>

---

"Quickening" is an old word for the first stirring of new life.
Quickening the tool scaffolds a new project with the conventions every room on the estate shares, so it starts life already knowing the house rules.

## What it writes

| File | What it is |
| --- | --- |
| `AGENTS.md` | General guidance for AI coding agents: writing style, a link to the estate's theme rules, "do it right the first time", jj by default with git as the fallback, issue-first trunk-based work, approval for every `gh` command outside a short, named list, atomic Conventional Commits, and the checks to run |
| `.assets/BRAND.md` | A starter brand guide: name, room, glyph, hook, motif, and asset slots, pointing to the estate's master guide for palette and type |
| `README.md` | A starter README: the masthead slot, the glyph and name, the hook, the description, and links to AGENTS.md, the decision records, and the brand guide. A glyph or hook left out is left out of the README too |
| `CONTRIBUTING.md` | A short guide for people: the issue forms, private security reports, branching, signed Conventional Commits, and pull requests, pointing to AGENTS.md for the full rules |
| `docs/decisions/` | A decision record index, a template, and ADR-0001 |
| `.github/` | Issue forms (Grievance for bug reports, Petition for feature requests, Writ for planned work), a private security-report link, a pull request template, a `Land` workflow that lands pull requests with their commits' signatures intact, calling Quickening's Landing workflow pinned to this release ([ADR-0020](docs/decisions/0020-land-workflow.md)), and, for every kind but `base`, a CI workflow that runs the kind's checks |
| `.pre-commit-config.yaml` | A gitleaks secret scan, of staged changes before a git commit and of the commits being pushed before a push, which jj users run through the estate's `jj push` alias |
| `.gitattributes` | Stores every text file with LF line endings, whatever each person's git settings are; labels `git diff` changes by Markdown heading (and, for Rust, by function); marks images, fonts, and PDFs as binary; and has GitHub collapse lockfiles in pull request diffs |
| `.gitignore`, `.editorconfig` | Shared defaults, plus additions for the project's language |
| `.markdownlint.jsonc` | Markdown lint rules for markdownlint and rumdl: every rule on except line length, since prose is written one sentence per line. Node kinds' `.prettierrc.json` keeps Prettier from adding a trailing comma rumdl can't parse |

Each kind adds its own files:

| Kind | Adds |
| --- | --- |
| `base` | Nothing: the shared files only |
| `astro` | An Astro 7 site built to static files, Astro's default: `astro.config.mjs`, one page, and a library module with a Vitest test, checked by `astro check`, Prettier, ESLint, Vitest, and `astro build`, with the same `mise.toml` and Dependabot configuration as `typescript` |
| `rust` | `Cargo.toml`, `Cargo.lock` (written by Cargo, offline), `src/main.rs`, `rust-toolchain.toml` pinned to the Rust release Quickening itself pins, and a Dependabot configuration that keeps it and the crates current, plus Rust checks in `AGENTS.md` |
| `sveltekit` | A SvelteKit 3 site built to static files with `adapter-static`: `vite.config.ts`, one prerendered page, and a library module with a Vitest test, checked by `svelte-check`, Prettier, ESLint, Vitest, and `vite build`, with the same `mise.toml` and Dependabot configuration as `typescript` |
| `typescript` | `package.json` with exact versions (TypeScript 6, `@types/node`, ESLint, typescript-eslint, Prettier), a strict `tsconfig.json` that also suits Node's type stripping, `eslint.config.js` with strict type-checked rules, `src/index.ts`, a `mise.toml` for Node and pnpm, and a Dependabot configuration for pnpm's lockfile, plus checks in `AGENTS.md`: typecheck, lint (Prettier and ESLint), and test |
| `web` | A no-build static site in `site/` (`index.html`, `styles.css`, and `main.js`, loaded as a module), checked by Prettier, html-validate, stylelint, ESLint, and TypeScript through JSDoc, with the same `mise.toml` and Dependabot configuration as `typescript` |

The Node kinds share `mise.toml`, which installs Node and pnpm, and `pnpm-workspace.yaml`, which makes pnpm refuse any package version younger than Dependabot's 7-day cooldown.

## Usage

```sh
quickening new hedgewitch --kind rust \
  --glyph 🌿 --room "the grounds" \
  --hook "Tend what grows. Prune what's dead. Press what mattered." \
  --description "Hedgewitch walks your repositories and prunes what has withered."
```

| Option | Meaning |
| --- | --- |
| `--kind` | Any kind in the table above, which `quickening kinds` also lists (default `base`) |
| `--display-name` | The name as written in prose (default: the project name with its first letter capitalized). Package names, file names, and links keep the project name |
| `--glyph`, `--room`, `--hook` | The project's place on the estate. Anything left out is marked "to be decided" in the brand guide |
| `--description` | One or two sentences for `AGENTS.md` |
| `--owner` | GitHub owner for links (default `vixygrey`) |
| `--repo` | GitHub repository name for links, when it differs from the project name (default `<name>`) |
| `--into` | Target directory (default `./<name>`) |
| `--no-vcs` | Don't create a repository (`--no-git` also works). Otherwise the project is a colocated jj and git repository, or a git repository when jj isn't installed |

`quickening kinds` lists the kinds.

`quickening land-check <pull request>` decides whether a pull request may land on the repository's default branch, and prints the commit to push.
It checks every rule on the branch through the GitHub CLI, refuses any rule it can't verify, and says what to do next for each refusal.
The Land workflow runs it before pushing the commit with a deploy key ([ADR-0020](docs/decisions/0020-land-workflow.md)).
Quickening refuses to write into a directory that isn't empty, and writes nothing if any template fails to render.
It reads which commit its release's tag names from GitHub with `git ls-remote`, to pin `land.yml`; without network access it still writes the project, and its report says how to pin `land.yml` by hand.

## Building

```sh
cargo build --release
```

Quickening has no dependencies, so it builds with no network access.
How the templates work is in [ADR-0005](docs/decisions/0005-template-layout.md), and how kinds share files is in [ADR-0011](docs/decisions/0011-shared-layers.md).

## Part of the estate

Quickening keeps the nursery.
Elsewhere on the estate: [Hedgewitch](https://github.com/vixygrey/hedgewitch) 🌿 tends the grounds, [Gildframe](https://github.com/vixygrey/gildframe) 🖼️ paints the portraits, and [Wyrdleaf](https://github.com/vixygrey/wyrdleaf) 📖 keeps the library.

## Licence

[MIT](LICENSE).
