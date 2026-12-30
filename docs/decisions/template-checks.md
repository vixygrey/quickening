---
status: accepted
area: ci
scope: repo
---

# Template checks

Quickening's CI generates a project of every kind, runs that kind's own checks, and lints its Markdown and Quickening's own, rather than checking only Quickening's code. A broken template fails before it merges. The cost is slower CI that downloads packages on every run.

## Decision

- `templates.yml` generates a project of every kind, checks its workflows with actionlint, and runs exactly the commands its AGENTS.md and CI workflow list; tests keep all three in step.
- It also generates every kind with `--audited`, and requires `tend` to fail there on the drafts' placeholders and nothing else ([audited-projects](audited-projects.md)).
- Its `Markdown` job runs `rumdl check .` on Quickening, then on each generated kind, with and without every brand value given, under its own configuration.
- rumdl's action, pinned by SHA, names the same release in its `version` input, which a test checks.
- `.markdownlintignore` leaves out `templates/`, linted rendered, and `generated/`.
- Tests keep Quickening's `ci.yml`, `.markdownlint.jsonc`, `.gitattributes` and `.pre-commit-config.yaml` identical to what it writes for a Rust project.
- pnpm's minimum release age makes `templates.yml` fail on a template version younger than 7 days.

## Options considered

- **Generate and check every kind (chosen):** every template proven per pull request.
- **A test repository per kind:** tests exact workflow files, but once.
- **Lint `templates/` raw:** fragments would carry lint comments out.

## Consequences

- Each kind's commands run, not its generated workflow, so a setup-step mistake shows only in a real project.
- Runs depend on npm, Rust's servers, and GitHub releases.
- Each rumdl update needs its `version` input moved by hand.

## History

- 2026-12-13: first recorded, from [ADR-0012](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0012-ci-workflows.md), with CI proving each kind (#45).
- 2026-12-14: the `Markdown` job ([ADR-0015](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0015-markdown-lint.md), [quickening#60](https://github.com/vixygrey/quickening/issues/60)).
- 2026-12-14: Quickening lints its own Markdown ([ADR-0016](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0016-lint-own-markdown.md), [quickening#62](https://github.com/vixygrey/quickening/issues/62)).
- 2026-12-14: too-young template versions fail ([ADR-0019](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0019-minimum-release-age.md), [quickening#69](https://github.com/vixygrey/quickening/issues/69)).
- 2026-12-18: consolidated into this topic file (#85).
- 2026-12-18: each kind is also linted with every brand value given, after a filled-in room broke MD049 (#88).
- 2026-12-18: the one-sentence decision becomes a decision paragraph (#104); [the old text](https://github.com/vixygrey/quickening/blob/be470b9f12a127c53dcfa06d23564e0d18b2e604/docs/decisions/template-checks.md).
- 2026-12-29: every kind is also generated with `--audited`, whose drafts fail `tend` until finished (#113); [the old text](https://github.com/vixygrey/quickening/blob/da8e172c5a4fb1aa02ed7896d4b33d6c7e1ddb4e/docs/decisions/template-checks.md).
- 2026-12-29: every generated project's workflows are checked with actionlint, because the Rust kind's release workflow runs only on a tag (#145); [the old text](https://github.com/vixygrey/quickening/blob/565efa89ec283de7f0b280b85531eae1f6958036/docs/decisions/template-checks.md).
