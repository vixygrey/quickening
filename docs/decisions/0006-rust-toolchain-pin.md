# ADR-0006: New Rust projects start on Quickening's pinned Rust release, and Dependabot keeps every pin current

**Status:** Accepted, amended by [ADR-0007](0007-rust-lockfile.md)
**Date:** 2026-12-13
**Refs:** [#3](https://github.com/vixygrey/quickening/issues/3)

## Context

A new Rust project pins its toolchain in `rust-toolchain.toml`.
Quickening read the version from `rustc --version` in the directory it was run from, so a `rust-toolchain.toml` there, or a nightly default, changed it.
Every failure was reported as "`rustc --version` didn't run", including when it ran and printed a version Quickening rejected.

Every Rust room on the estate pins its toolchain exactly, and every one runs clippy with `-D warnings`, so an unpinned toolchain would let a new Rust release fail CI on a day nothing changed.
Keeping a pin current is the hard part: on 2026-12-13 Malefica, which uses Dependabot's `rust-toolchain` updater, was on 1.100.1, while Hexward, updated by hand, was on 1.97.1.

Reading the user's machine was considered and dropped.
Asking rustup for `stable` was tested on a real machine (2026-12-13), where `stable` was 1.97.1 because it moves only on `rustup update`, while 1.100.1 was installed as a numbered toolchain.
Choosing the newest installed toolchain fixes that, but adds a rustup call per toolchain and several failure modes, for a starting value that a maintained pin replaces anyway.

## Decision

- A new Rust project starts on the Rust release Quickening itself pins. `build.rs` reads it from Quickening's own `rust-toolchain.toml`, and the build fails if that is not a release such as `1.100.1`.
- The project's `rust-toolchain.toml` gets the full release (`1.100.1`). `Cargo.toml`'s `rust-version`, the oldest Rust the project supports, gets the major and minor (`1.100`), and moves only when the code needs a newer release.
- Creating a project calls neither rustup nor `rustc`.
- Rust and TypeScript projects get a `.github/dependabot.yml`, in Malefica's format: weekly, a 7-day cooldown, and a `build(deps)` commit prefix. Rust projects update `cargo` and `rust-toolchain`; TypeScript projects update `npm`. `github-actions` is left out until Quickening writes a workflow, because Dependabot reports an error for it when there is none.
- Quickening's own `.github/dependabot.yml` is the one it writes for a Rust project, so its own pin, and with it every new project's starting release, stays current.
- Dependabot's update pull requests are the one exception to "Issue before code" in AGENTS.md.

## Consequences

A new project's pin does not depend on where Quickening runs or what is installed, and creating a project needs no Rust tooling and no network.
A project starts on a release as old as the Quickening binary that created it; Dependabot's first weekly run moves it forward.
If that release is not installed, rustup downloads it the first time `cargo` runs in the project, which needs a network connection.
The toolchain and `rust-version` move separately from then on, so "the toolchain is also the MSRV" no longer holds; the Rust checks in AGENTS.md say what each one means.
Dependabot works only on GitHub, so a project hosted elsewhere keeps its pin current by hand.

## Alternatives considered

- **`rustc --version` where Quickening runs, as before:** pins whatever override applies there.
- **`rustc +stable --version`:** ignores overrides, but pins an older release than one already installed whenever `stable` hasn't been updated.
- **The newest toolchain installed through rustup:** correct on the day, but needs rustup and a call per toolchain, for a value Dependabot replaces.
- **Looking up the latest release online:** always current, but creating a project would need a network connection.
- **No pin (`channel = "stable"`, no `rust-version`):** nothing to maintain, but builds stop being reproducible and new clippy lints reach CI on Rust's release schedule.
