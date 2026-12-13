# Development policy

## Dependencies

Do not add a dependency until it is needed. Before adding or upgrading any Rust crate, verify that the exact release has been published for more than 336 hours, including transitive, build, and development dependencies. Commit `Cargo.lock`; explain each new dependency and its purpose in the pull request. Prefer maintained crates and pure Rust where compatibility and performance are comparable. Keep verification-only dependencies out of production dependencies. Re-run affected compatibility checks after dependency upgrades.

Use `cargo audit` for known vulnerabilities and `cargo deny check` for dependency licenses and sources. Install these tools separately; they are not workspace dependencies.

## Quality checks

Run the commands in the root README. Production compilation and Clippy must use `-D warnings`; do not silence lints globally. Public APIs require English Rustdoc. Prefer safe Rust; any future unsafe code requires the safety contract, `// SAFETY:` rationale, and independent verification specified by the project mission.

Use `cargo llvm-cov --workspace --all-targets` to inspect line coverage as functionality and tests are added. Coverage is reported during development; final acceptance thresholds are specified in the project mission.

## Current status

This repository is an infrastructure bootstrap. It does not yet provide an engine API, parser, rule execution, compatibility tests, or coverage results. Do not interpret successful scaffold checks as ModSecurity compatibility.
