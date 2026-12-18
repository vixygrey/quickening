---
status: accepted
date: 2026-12-18
area: templates
scope: repo
---

# The Rust kind

In the context of new Rust projects that must pass their checks from the first commit, facing a starting toolchain that would otherwise depend on the machine Quickening runs on, we chose Quickening's own pinned Rust release, with a `Cargo.lock` that Cargo writes offline, over reading the machine's toolchain, so creating a project needs no network, accepting that it needs Cargo and the pinned release installed.

## Decision

- `build.rs` reads the release from Quickening's own `rust-toolchain.toml`, and fails the build unless it is a release such as `1.100.1`.
- The project's `rust-toolchain.toml` gets the full release, and `rust-version` its major and minor.
- After writing the files, and before `git init`, Quickening runs `cargo generate-lockfile --offline` with `RUSTUP_AUTO_INSTALL=0`.
- If Cargo fails, the files stay written, and the error gives the commands that finish the job.
- Quickening's own Dependabot configuration is the one it writes for a Rust project, so its pin, and every new project's starting release, stays current.

## Options considered

- **Quickening's pin, lockfile from Cargo (chosen):** offline and checked from the start.
- **The machine's `rustc --version`:** pins whatever override applies where Quickening runs.
- **Printing `cargo generate-lockfile` as a next step:** checks fail until someone runs it.

## Consequences

- A project starts on a release as old as the Quickening binary that created it; Dependabot's first run moves it forward.
- Without Cargo or the pinned release, Quickening writes the files and exits with an error saying what to run.

## History

- 2026-12-13: start on Quickening's pin ([ADR-0006](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0006-rust-toolchain-pin.md), [quickening#3](https://github.com/vixygrey/quickening/issues/3)).
- 2026-12-13: `Cargo.lock` from Cargo, offline ([ADR-0007](https://github.com/vixygrey/quickening/blob/97f7f0d3c5fc98cc52d815c4bd036f107e98af78/docs/decisions/0007-rust-lockfile.md), [quickening#4](https://github.com/vixygrey/quickening/issues/4)).
- 2026-12-18: consolidated into this topic file; pinning itself is Muniment's [toolchains](https://github.com/vixygrey/muniment/blob/main/docs/decisions/toolchains.md) (#85).
