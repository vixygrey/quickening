# Decision records

Each record captures one design decision: its context, the decision, and its consequences.
Documents cite records by their id, for example "ADR-0001".
An accepted record changes only through a new one that supersedes it.
To add one, copy [0000-template.md](0000-template.md) to the next number and add a row below.

| ADR | Decision | Status |
| :--- | :--- | :--- |
| [0001](0001-record-decisions.md) | Quickening records its design decisions as numbered ADRs | Accepted |
| [0002](0002-template-layout.md) | Templates are embedded files layered by kind, with no template engine or dependencies | Superseded by [0005](0005-template-layout.md) |
| [0003](0003-theme-rules-in-master-guide.md) | The estate's theme rules live in the master guide, and rooms link to them | Accepted |
| [0004](0004-issue-and-pull-request-templates.md) | Every room files issues as a Grievance, Petition, or Writ, and shares one pull request template | Accepted |
| [0005](0005-template-layout.md) | Templates are embedded files layered by kind, with kinds read from their folders and an escape for `{{` | Accepted, amended by [0011](0011-shared-layers.md) |
| [0006](0006-rust-toolchain-pin.md) | New Rust projects start on Quickening's pinned Rust release, and Dependabot keeps every pin current | Accepted, amended by [0007](0007-rust-lockfile.md) |
| [0007](0007-rust-lockfile.md) | A new Rust project gets its Cargo.lock from Cargo, offline and without installing Rust | Accepted |
| [0008](0008-jj-by-default.md) | Every room uses jj by default, colocated with git, and asks before every gh command | Superseded by [0021](0021-git-alone.md) |
| [0009](0009-lf-line-endings.md) | Every room stores text with LF line endings, through .gitattributes and jj's EOL setting | Accepted, amended by [0021](0021-git-alone.md) |
| [0010](0010-typescript-toolchain.md) | TypeScript projects use pnpm, take Node and pnpm from mise, and pin their compiler exactly | Accepted, amended by [0014](0014-linting-and-formatting.md) |
| [0011](0011-shared-layers.md) | Kinds build on shared layers that live in templates/_layers/ | Accepted |
| [0012](0012-ci-workflows.md) | Every kind with checks gets a CI workflow, and Quickening's own CI proves each kind's template | Accepted |
| [0013](0013-secret-scanning.md) | Every project scans for secrets with gitleaks through pre-commit, at commit time with git and at push time with jj | Accepted, amended by [0018](0018-push-scan-always-runs.md) and [0021](0021-git-alone.md) |
| [0014](0014-linting-and-formatting.md) | Node kinds lint with ESLint and format with Prettier, so the TypeScript kinds stay on TypeScript 6 | Accepted |
| [0015](0015-markdown-lint.md) | Every room shares one Markdown lint configuration with line length off, and Quickening's CI lints what each kind generates | Accepted |
| [0016](0016-lint-own-markdown.md) | Quickening lints its own Markdown with the rules it gives every room, leaving the raw templates to the rendered check | Accepted |
| [0017](0017-gh-commands-without-asking.md) | A short, named list of gh commands runs without asking; every other gh command still needs approval | Accepted |
| [0018](0018-push-scan-always-runs.md) | The push-time gitleaks scan always runs, because a secret added and removed within one push changes no file | Accepted |
| [0019](0019-minimum-release-age.md) | Node projects refuse package versions younger than Dependabot's 7-day cooldown | Accepted |
| [0020](0020-land-workflow.md) | Every room lands pull requests with Quickening's Land workflow, so commits reach main with their authors' signatures | Superseded by [0022](0022-merge-commits.md) |
| [0021](0021-git-alone.md) | Every room uses git alone, and Quickening creates git repositories | Accepted |
| [0022](0022-merge-commits.md) | Every room lands pull requests with merge commits, and GitHub enforces the rules on main | Accepted |
