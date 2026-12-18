# Decision records

Each file records Quickening's current decision on one topic, in the format Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) sets out.
The rules every room follows, which Quickening's templates put into effect, are estate-wide and live in [Muniment's decision records](https://github.com/vixygrey/muniment/tree/main/docs/decisions); Quickening keeps no copy.
To add one, copy [_template.md](_template.md) to `<topic>.md` and add a row below.
This index is kept by hand until Hedgewitch generates it ([vixygrey/hedgewitch#58](https://github.com/vixygrey/hedgewitch/issues/58)).

| Topic | Decision | Scope | Status |
| :--- | :--- | :--- | :--- |
| [node-kinds](node-kinds.md) | The Node kinds share the `node` layer, and creating a project installs nothing | repo | Accepted |
| [rust-kind](rust-kind.md) | A new Rust project starts on Quickening's pinned Rust release, with a `Cargo.lock` Cargo writes offline | repo | Accepted |
| [template-checks](template-checks.md) | Quickening's CI generates every kind, runs its checks, and lints its Markdown and Quickening's own | repo | Accepted |
| [templates](templates.md) | Templates are embedded files layered from `base` through shared layers to the kind, with no dependencies | repo | Accepted |

## Former numbers

Quickening's numbered records, and the topic each now lives in.
Each link in the first column is the record's last text.

| Former record | Topic |
| :--- | :--- |
| [ADR-0001](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0001-record-decisions.md) | Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) |
| [ADR-0002](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0002-template-layout.md) | [templates](templates.md) |
| [ADR-0003](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0003-theme-rules-in-master-guide.md) | Muniment's [brand-guide](https://github.com/vixygrey/muniment/blob/main/docs/decisions/brand-guide.md) |
| [ADR-0004](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0004-issue-and-pull-request-templates.md) | Muniment's [issue-forms](https://github.com/vixygrey/muniment/blob/main/docs/decisions/issue-forms.md) |
| [ADR-0005](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0005-template-layout.md) | [templates](templates.md) |
| [ADR-0006](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0006-rust-toolchain-pin.md) | [rust-kind](rust-kind.md), and Muniment's [toolchains](https://github.com/vixygrey/muniment/blob/main/docs/decisions/toolchains.md) |
| [ADR-0007](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0007-rust-lockfile.md) | [rust-kind](rust-kind.md) |
| [ADR-0008](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0008-jj-by-default.md) | Muniment's [version-control](https://github.com/vixygrey/muniment/blob/main/docs/decisions/version-control.md) and [gh-commands](https://github.com/vixygrey/muniment/blob/main/docs/decisions/gh-commands.md) |
| [ADR-0009](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0009-lf-line-endings.md) | Muniment's [line-endings](https://github.com/vixygrey/muniment/blob/main/docs/decisions/line-endings.md) |
| [ADR-0010](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0010-typescript-toolchain.md) | [node-kinds](node-kinds.md), and Muniment's [toolchains](https://github.com/vixygrey/muniment/blob/main/docs/decisions/toolchains.md) |
| [ADR-0011](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0011-shared-layers.md) | [templates](templates.md) and [node-kinds](node-kinds.md) |
| [ADR-0012](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0012-ci-workflows.md) | [template-checks](template-checks.md), and Muniment's [ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md) |
| [ADR-0013](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0013-secret-scanning.md) | Muniment's [secret-scanning](https://github.com/vixygrey/muniment/blob/main/docs/decisions/secret-scanning.md) |
| [ADR-0014](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0014-linting-and-formatting.md) | Muniment's [linting-and-formatting](https://github.com/vixygrey/muniment/blob/main/docs/decisions/linting-and-formatting.md), and [node-kinds](node-kinds.md) for holding TypeScript at 6 |
| [ADR-0015](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0015-markdown-lint.md) | [template-checks](template-checks.md), and Muniment's [linting-and-formatting](https://github.com/vixygrey/muniment/blob/main/docs/decisions/linting-and-formatting.md) |
| [ADR-0016](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0016-lint-own-markdown.md) | [template-checks](template-checks.md) |
| [ADR-0017](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0017-gh-commands-without-asking.md) | Muniment's [gh-commands](https://github.com/vixygrey/muniment/blob/main/docs/decisions/gh-commands.md) |
| [ADR-0018](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0018-push-scan-always-runs.md) | Muniment's [secret-scanning](https://github.com/vixygrey/muniment/blob/main/docs/decisions/secret-scanning.md) |
| [ADR-0019](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0019-minimum-release-age.md) | Muniment's [dependency-cooldown](https://github.com/vixygrey/muniment/blob/main/docs/decisions/dependency-cooldown.md), and [template-checks](template-checks.md) |
| [ADR-0020](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0020-land-workflow.md) | Muniment's [landing](https://github.com/vixygrey/muniment/blob/main/docs/decisions/landing.md) |
| [ADR-0021](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0021-git-alone.md) | Muniment's [version-control](https://github.com/vixygrey/muniment/blob/main/docs/decisions/version-control.md) |
| [ADR-0022](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0022-merge-commits.md) | Muniment's [landing](https://github.com/vixygrey/muniment/blob/main/docs/decisions/landing.md) |
