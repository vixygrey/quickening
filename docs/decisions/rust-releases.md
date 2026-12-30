---
status: accepted
area: templates
scope: repo
---

# Rust releases

Every Rust project gets a release workflow adapted from Gildframe's, which publishes static Linux binaries from a signed tag, rather than each project writing its own.
A new project releases the estate's way from its first tag, and every pull request proves the workflow by building it.
The cost is a workflow that assumes a binary crate with pure-Rust dependencies.

## Decision

- `.github/workflows/release.yml` builds static musl binaries for x86-64 and arm64 on every pull request; a pushed `v*` tag publishes them only if GitHub verified its signature, its commit is on `main`, and it names `Cargo.toml`'s version.
- A release attaches each archive and `SHA256SUMS`, attests their build provenance, and takes the tag's message as its notes, unchanged, as Muniment's [releases](https://github.com/vixygrey/muniment/blob/main/docs/decisions/releases.md) sets out.
- With `--audited`, the release also runs the tests with cargo-nextest for `junit.xml`, `hedgewitch tend` for `tend.txt` and `matrix.md`, and cargo-cyclonedx for an SBOM, and publishes only if they pass; `SHA256SUMS` covers every asset, and each archive gets an SBOM attestation, as Muniment's [release-evidence](https://github.com/vixygrey/muniment/blob/main/docs/decisions/release-evidence.md) sets out.

## Options considered

- **A workflow in every Rust project (chosen):** proven on each pull request, and readable where it runs.
- **Each project writing its own:** copies drift apart, as Hedgewitch's and Gildframe's already have.
- **A reusable workflow in one repository:** one copy, but each release runs code from another repository.

## Consequences

- A library, a crate that needs C libraries, or another platform changes its workflow.
- An audited release installs two more tools and runs the tests again, so it takes longer.

## History

- 2026-12-29: first recorded (#145).
