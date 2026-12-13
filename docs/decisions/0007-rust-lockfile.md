# ADR-0007: A new Rust project gets its Cargo.lock from Cargo, offline and without installing Rust

**Status:** Accepted
**Date:** 2026-12-13
**Refs:** [#4](https://github.com/vixygrey/quickening/issues/4), amends [ADR-0006](0006-rust-toolchain-pin.md)

## Context

A new Rust project's AGENTS.md says to run its checks with `--locked`, but Quickening wrote no `Cargo.lock`, so `cargo test --workspace --locked` failed with `cannot create the lock file ... because --locked was passed`.
The lockfile's format belongs to Cargo and changes between versions, so Quickening should not write it by hand.

[ADR-0006](0006-rust-toolchain-pin.md) says creating a project calls neither rustup nor `rustc`.
Running Cargo goes through rustup's proxy, which installs a missing pinned release on its own unless told not to.
On 2026-12-13, with rustup 1.29.3, `RUSTUP_AUTO_INSTALL=0` made Cargo fail with "toolchain … is not installed" instead of downloading it, and `cargo generate-lockfile --offline` took 0.01 s in a new project.

## Decision

- After writing a Rust project's files, Quickening runs `cargo generate-lockfile --offline` in it, with `RUSTUP_AUTO_INSTALL=0`.
- This narrows ADR-0006: choosing the pinned release still calls neither rustup nor `rustc`, but writing the lockfile calls Cargo.
- Creating a project still never uses the network: `--offline` keeps Cargo off it, and the variable keeps rustup from downloading the pinned release.
- If Cargo fails, the files stay written, and the error gives Cargo's message and the commands to finish: install the pinned release if it is missing, run `cargo generate-lockfile --offline`, and run `git init -b main` when Quickening would have.
- The lockfile is written before `git init`, so a failure leaves one clear set of steps.

## Consequences

A new Rust project passes all three of its documented checks with no extra step, when the pinned release is installed.
Creating a Rust project now needs Cargo, and the pinned release installed; without them it writes the files and exits with an error.
A project with no dependencies gets a lockfile that lists only itself; it grows as dependencies are added.

## Alternatives considered

- **Print `cargo generate-lockfile` as a next step:** no Cargo needed, but the documented checks fail until the user runs it.
- **Let rustup install the pinned release:** works on a fresh machine, but `quickening new` would download a toolchain without saying so.
- **Write `Cargo.lock` from a template:** no Cargo needed, but Quickening would have to track Cargo's lockfile format.
