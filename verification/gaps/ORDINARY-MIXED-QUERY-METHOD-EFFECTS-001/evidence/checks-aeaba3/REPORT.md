# Separate validation receipts

Exact tested revision: `aeaba3e0e69f5eeb5fc697734a1739b7bc4337d2`. Background job `job-0000000000004517`, clean source checkout, inherited Cargo settings/default dev profiles. Raw outputs are adjacent. All commands exited 0, independently recorded:

| Check | Command | Result |
| --- | --- | --- |
| Affected build | `cargo build -p modsec --locked` | PASS |
| Targeted regression | `cargo test -p modsec --test chained_rules --locked` | 78 passed, 1 inherited ignored gap |
| §2.1 | `cargo test -p modsec --test phase1 --locked three_independent_transactions` | Exactly 1 passed |
| Integrated regression | `cargo test --workspace --locked` | PASS; per-target counts and inherited ignores in raw log |
| All-target Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| Nightly formatting | `cargo +nightly fmt --all -- --check` | PASS |

Environment command attempted repository-local `.cargo/config.toml`, which does not exist; this is not a build failure or a flag override. Tool versions are in environment.txt. These checks use inherited flags and caches; the separate unpreheated/no-shared-sccache affected build at production checkpoint `47debaad68f63a0687f992ffb361c0cd7459437b` passed as reported in COMPOSITION-73D216D.md. No dependency/version changes.

The following evidence import changes no Rust source, tests, manifests, lockfile, build scripts or configuration; these same-revision source/configuration results remain valid for that documentation-only increment. Current-head clean build and exact-head dedicated Safety are separate gates, not inferred from these tests.
