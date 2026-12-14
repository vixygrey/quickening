# ADR-0015: Every room shares one Markdown lint configuration with line length off, and Quickening's CI lints what each kind generates

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [#60](https://github.com/vixygrey/quickening/issues/60), [#59](https://github.com/vixygrey/quickening/issues/59), [ADR-0012](0012-ci-workflows.md)

## Context

The estate writes prose one sentence per line, so many lines in the Markdown Quickening generates are longer than 80 characters.
markdownlint and rumdl, the Markdown linters rooms use, turn every rule on by default, including MD013 (line length, 80 characters).

Measured on 2026-12-14 with rumdl 0.3.11 and 0.4.2 and markdownlint-cli 0.43.0, on projects of every kind:

- With the linters' defaults, every kind's generated Markdown failed MD013: 62 reports for `base`, in `AGENTS.md`, `.assets/BRAND.md`, `README.md`, and ADR-0001.
- With only MD013 off, every kind's generated Markdown passed both linters, with no other rule reported.
- Both linters read `.markdownlint.jsonc`, which allows comments, from the project's root: without it rumdl 0.4.2 reported MD013, and with it nothing.
- rumdl's GitHub Action installs the newest rumdl release unless its `version` input names one.
- Prettier 3.10.2 formats a `.jsonc` file with a trailing comma after the last entry. rumdl 0.4.2 can't parse that: given the file with `--config` it refuses it, and finding the file itself it ignores it without saying so, reporting MD013 again. markdownlint-cli accepts it.

Malefica and Hexward each turned MD013 off for themselves, in a `.markdownlint.json` and with a `<!-- markdownlint-disable MD013 -->` line at the top of each file.
Nothing checked the Markdown Quickening generates: #59, a template failing MD041, was found by a room, not by Quickening.

## Decision

- `base` writes `.markdownlint.jsonc` with every rule on except MD013, and a comment saying why. A room adds its own rules to the same file.
- Generated projects get the configuration but no new check: a room that wants Markdown lint adds it to its own checks.
- Every Node kind's `.prettierrc.json` turns Prettier's trailing commas off for `.markdownlint.jsonc`, so Prettier still checks the file's formatting but leaves it parseable by rumdl. The `node` layer writes that file, and a kind that replaces it, for its Prettier plugin, keeps the override; a test checks every kind.
- Quickening's `templates.yml` has a `Markdown` job that generates every kind `quickening kinds` lists and runs `rumdl check` in each, with that project's own configuration, so a template change that breaks the lint fails CI.
- The job installs rumdl with its own action, pinned by commit SHA, and names the same release in the action's `version` input. Dependabot updates only the SHA and its comment, so a test requires the two to match, and Dependabot's update fails until the `version` input is moved too.
- Linting Quickening's own Markdown is a separate decision ([ADR-0016](0016-lint-own-markdown.md)).

## Consequences

A room's documents pass both linters without a per-file line-length comment, and every room uses the same rules unless it adds its own.
A generated Markdown file that breaks a default rule fails Quickening's CI before it reaches a room.
A new kind is linted without changing the workflow, because the job takes the kinds from `quickening kinds`.
Each rumdl update needs a person to change the `version` input in Dependabot's pull request.
The `Markdown` job downloads rumdl on every run, so it depends on GitHub's release downloads being up.
Rooms whose lint doesn't read `.markdownlint.jsonc` need their own configuration.
A room that edits `.markdownlint.jsonc` with another formatter must keep it free of trailing commas, or rumdl silently stops applying it.

## Alternatives considered

- **A per-file `<!-- markdownlint-disable MD013 -->` line, as Malefica and Hexward use:** works without a configuration file, but repeats in every file and every template, and a file without it fails.
- **`.markdownlint.json`:** read by more tools, and Prettier formats it without trailing commas, but JSON allows no comment saying why MD013 is off.
- **Leaving `.markdownlint.jsonc` out of Prettier, in `.prettierignore`:** one line in the `node` layer, but nothing would check the file's formatting.
- **Markdown lint in every project's own checks:** catches a room's own documents too, but adds a tool to every project, and `base` would need its first checks and workflow.
- **The configuration alone, with nothing running it:** least work, but nothing catches a template that breaks the lint.
