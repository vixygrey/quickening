# ADR-0004: Every room files issues as a Grievance, Petition, or Writ, and shares one pull request template

**Status:** Accepted
**Date:** 2026-12-13
**Refs:** [#14](https://github.com/vixygrey/quickening/issues/14), [ADR-0002](0002-template-layout.md), [ADR-0003](0003-theme-rules-in-master-guide.md)

## Context

The estate had no shared issue or pull request templates.
Hexward filed bug reports as "Omen" and Malefica as "Grievance"; both used "Petition" for feature requests; Briarcrypt used plain "Bug report" and "Feature request"; the other rooms had none, and no room had a pull request template.
Every change starts with an issue, so maintainers also file issues for docs, chores, and refactors, which are neither bug reports nor feature requests.
Quickening scaffolds every new room, so the set it writes becomes the estate's set.

## Decision

- Quickening writes three issue forms into `.github/ISSUE_TEMPLATE/`, and uses the same three itself:

  | File | Name | For | Label |
  | :--- | :--- | :--- | :--- |
  | `grievance.yml` | Grievance (bug report) | Something behaves wrongly | `bug` |
  | `petition.yml` | Petition (feature request) | A new capability or a change | `enhancement` |
  | `writ.yml` | Writ (planned work) | Work the maintainers have decided to do | none |

- Each name carries its plain meaning in parentheses, and each form's title starts with its name (`grievance: `, `petition: `, `writ: `).

- Labels are GitHub's defaults. No default label fits planned work, so a writ has none.

- Blank issues are off, because planned work has its own form. `config.yml` links to private vulnerability reporting, so security problems stay out of public issues.

- `.github/pull_request_template.md` has one heading for each part of the pull request body that AGENTS.md asks for.

- The forms stay general. A room adds its own fields in its own repository.

- Links to the repository use a `{{repo}}` variable, set by `--repo` and defaulting to the project name, because a repository's name can differ from its project's (Hexward's repository is `hexward-mcp`).

## Consequences

Every room files and reviews work the same way, and a contributor who knows one room knows the forms in all of them.
Hexward renames its "Omen" form, and every other room adopts the set, each through its own issue.
Quickening cannot parse YAML without a dependency, which ADR-0002 rules out, so its tests check the forms' required keys by text, not their full structure; GitHub reports a broken form in its template chooser.
The security link works only where private vulnerability reporting is turned on in the repository's settings.

## Alternatives considered

- **Plain names (Bug report, Feature request, Task):** always allowed by the theme rules, but issue template names are one of the places the theme is meant to live.
- **"Omen" for bug reports:** used by Hexward, but a grievance pairs with a petition as a complaint and a request to the same house.
- **"Boon" or "Commission" for feature requests:** unused in the estate, but Petition already had that meaning in two rooms, and "commission" suggests paid work next to the consulting practice's site.
- **Blank issues for planned work:** less to maintain, but nothing would prompt for the problem, why it matters, and the acceptance criteria that every issue needs.
