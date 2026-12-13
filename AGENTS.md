# AGENTS.md

Guidance for AI coding agents working in this repository.
Humans should start with the decision records in [docs/decisions/](docs/decisions/); this file is the short version for agents.

## What this project is

Quickening is a Rust command-line tool that scaffolds new projects for the estate.
It writes a general AGENTS.md, a starter brand guide, decision records, and editor and git configuration, for language-agnostic, Rust, and TypeScript projects.

**Current status: working, unreleased.**
`quickening new` scaffolds the `base`, `rust`, and `typescript` kinds, and the tests cover every kind.
Nothing is published to crates.io or Homebrew yet, and there is no CI.

## Read before you change anything

| If you are changing... | Read first |
| :--- | :--- |
| Anything | The index in [docs/decisions/](docs/decisions/) |
| A design choice | The relevant record in [docs/decisions/](docs/decisions/) |
| Anything under `templates/`, or how files are rendered | [ADR-0002](docs/decisions/0002-template-layout.md) and [Template rules](#template-rules) below |
| Any user-facing text, command output, or wording a model reads | The [Identity rules](#identity-rules) below and [.assets/BRAND.md](.assets/BRAND.md) |

Add a row whenever a decision record governs a specific area of the code.

## Document hierarchy

Documents are layered; derived documents must never contradict their sources.

1. `docs/decisions/NNNN-*.md`: design decisions. **Never edit an accepted decision's substance.** Write a new record that supersedes it, and mark the old one `Superseded by ADR-NNNN`.
2. Everything else: the other documents and the code.

Behavior changes start in the documents. Code follows.
When you change a source document, update every derived document **in the same change**.

## Writing style

- **One sentence per line** in prose, so diffs stay readable.
- State targets as targets and measurements as measurements. Never present an unmeasured figure as a result.
- Put costs and limitations next to the feature they belong to. Be candid about weak spots.
- Plain, direct language. Avoid "magic", "seamless", "simply", "just", and "AI-powered".
- Every themed word has a plain meaning nearby, and the [Identity rules](#identity-rules) below decide where the theme may appear.

## Identity rules

Quickening is a room in the estate, the shared theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Every room shares these rules; change them across the estate together.

1. Identifiers stay plain. Package, crate, executable, file, and directory names, configuration keys, environment variables, tool names, JSON fields, and error codes use the project name or a plain word, never a themed word.
2. Model-facing text stays plain. Tool names, tool descriptions, input schemas, tool results, resource contents, prompts, and hook messages contain no themed word.
3. Plain command names are primary. Help text, shell completions, and documents lead with the plain name, and a themed name is only an alias that works the same way.
4. Install and setup instructions use only the plain command name, because people copy them from registries and documentation.
5. Commands that other programs call have no themed alias.
6. Labels are plain. Use the GitHub default name where one exists, so `good first issue` and `help wanted` keep working.
7. Text that asks a person to act is plain in every voice. Errors, approval prompts, and safety notices contain no themed word. A glyph may stay when it has an ASCII fallback and states nothing the text does not also state.
8. The theme lives where a person is informed rather than asked: status, feeds, recaps, idle messages, document titles, issue template names, and release names.
9. Every themed word has a plain meaning, shown near its first use on a page.
10. A themed word has one meaning across the estate, or appears in only one room.
11. The theme never makes light of real people who were persecuted, tortured, or executed.

## Do it right the first time

Quality is not traded for speed or effort in this repository.
The correct solution is the only acceptable solution, however much work it takes.

- **No hacks, workarounds, or shortcuts.** Fix the root cause, not the symptom.
- **No deferred correctness.** Do not leave `TODO`, `FIXME`, or "temporary" code that papers over a known problem. If something is out of scope, it gets its own issue, and the current change stays correct without it.
- **Never silence a signal.** Do not disable, skip, or weaken tests, lints, CI checks, or compiler warnings to get a change through. A suppressed lint needs a comment explaining why the lint is wrong in that exact place.
- **Never swallow errors.** No ignored results, empty catch-alls, or fallbacks that hide a failure.
- **No special cases to pass a test.** Tests verify behavior; code never detects or bends around them.
- **Fix the design when the design is wrong.** If the right solution conflicts with a decision record, stop, write a new record first, then implement.
- **If the right fix is bigger than the task, say so.** Stop, explain what the correct solution requires, and get agreement to widen the scope. Do not ship a smaller workaround in its place.
- Effort, time, and the size of a diff are never reasons to choose a lesser solution. When in doubt, ask rather than compromise.

## Git workflow

### Trunk-based development

- `main` is the trunk. It is always releasable: it builds, every test passes, and the docs are consistent.
- All work happens on short-lived branches cut from the latest `main`, merged back within a day or two.
- Name branches `<type>/<issue-number>-<short-slug>`, for example `feat/12-config-loader` or `docs/15-install-guide`.
- Rebase on `main` to stay current; never merge `main` into a branch.
- Every change lands through a pull request, without squashing, so each atomic commit reaches `main` intact.
- Every commit is signed with a key on its author's GitHub account.
- Unfinished capabilities stay unwired from user-facing surfaces (not registered as commands, tools, or config keys) until they are done.

### Issue before code

Every change, including documentation, starts with a GitHub issue.

1. **Open or find the issue first.** It states the problem, why it matters, the acceptance criteria, and the decision records it touches.
2. **Agree on the approach** in the issue when the change involves a design choice, before writing code.
3. **Branch from `main`** using the issue number in the branch name.
4. **Link everything back:** commits reference the issue in a `Refs: #N` footer, and the pull request closes it with `Closes #N`.

If you cannot create or find an issue, stop and ask a human to create one. Do not start the work without it.

### Atomic commits

- One logical change per commit. Every commit builds, passes lint, and passes all tests on its own, so `git bisect` always works.
- Documents and the code that implements them go in the same commit when they change together.
- Separate refactors from behavior changes: the refactor commit first, then the change.
- Fold fixes into the commit they belong to before opening a pull request, so no `wip` or `address review` commits reach `main`.
- Never commit secrets, credentials, or generated build output.

### Conventional Commits

Follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<optional scope>): <imperative summary, lowercase, no period>

<body: what changed and why, wrapped at 72 columns>

Refs: #<issue>
```

- **Types:** `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`.
- **Scopes:** a package or component, or a document area such as `adr` or `docs`.
- **Breaking changes:** add `!` after the type or scope, and a `BREAKING CHANGE:` footer describing the migration.

### Pull requests

- **Title:** a Conventional Commit summary.
- **Body:** `Closes #N`; what changed and why; the decision records affected; how it was verified (tests, lint, manual checks); any follow-up issues opened.
- **Size:** small enough to review in one sitting.

## Rust checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Run all three before every pull request; CI, once it exists, runs the same commands.

- Rust 2024 edition. The toolchain, which is also the MSRV, is pinned in `rust-toolchain.toml` at the latest stable release.
- Every error is typed and carries what happened, why, and what to do next.
- No `unwrap()` or `expect()` outside tests, except for invariants documented in a comment.
- An `#[allow(...)]` needs a comment explaining why the lint is wrong in that exact place.
- Where the project works with git, shell out to `git` for anything git decides, so it agrees with the user's git.

## Template rules

- The templates are the product. A change to a convention that every room shares goes into `templates/base/`, and into the rooms that already exist through their own pull requests.
- Templates stay general. Nothing project-specific, such as one repository's product rules or workflows, goes into a template.
- Every template renders with no `{{...}}` marker left over; the tests check every kind.
- Quickening has no dependencies, so it builds from a fresh checkout with no network. Adding one needs a decision record.

## When you're unsure

- If a request conflicts with an accepted decision, stop and say so instead of quietly diverging.
- If a feature might fall outside the project's scope, ask before building it.
- Prefer a smaller, complete change over a larger, partial one, but never a smaller incorrect one.
