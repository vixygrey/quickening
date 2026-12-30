## Rust checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check licenses
cargo test --workspace --locked -- --list | hedgewitch tend --tests -
```

Run all five before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`.
`hedgewitch tend` checks the decision records and specs against Muniment's formats ([ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)); install the Hedgewitch release the workflow names from Hedgewitch's [Releases](https://github.com/vixygrey/hedgewitch/releases) page.

- `cargo deny check licenses` holds every dependency to Muniment's [licence allow-list](https://github.com/vixygrey/muniment/blob/main/docs/decisions/licence-policy.md), in `deny.toml`; install [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) to run it.
- Rust 2024 edition. `rust-toolchain.toml` pins the Rust release the project builds with, and Dependabot moves it to each new stable release. `Cargo.toml`'s `rust-version` is the oldest Rust the project supports; raise it only when the code needs a newer release.
- Every error is typed and carries what happened, why, and what to do next.
- No `unwrap()` or `expect()` outside tests, except for invariants documented in a comment.
- An `#[allow(...)]` needs a comment explaining why the lint is wrong in that exact place.
- Where the project works with git, shell out to `git` for anything git decides, so it agrees with the user's git.
