# T-2220 author checks

Exact tested source checkpoint: `f36a5e8b0bda97c4c2f965647dda102846ace1ac`; parent production change `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea`. Stable locked dependencies; no dependency or `Cargo.lock` changes.

| Kind | Command | Scope/result |
|---|---|---|
| Targeted tests | `cargo test -p modsec --test request_fields --locked` | At production checkpoint `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea`: 96 passed, including both lowercase regressions and existing named error/edge coverage. |
| Integrated tests | `cargo test --workspace --locked` | At `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea`: passed; workspace test binaries and doctests completed successfully. |
| Build | `RUSTFLAGS='-D warnings' cargo build --workspace --locked` | At `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea`: passed. |
| Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | At `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea`: passed. |
| Formatting | `cargo +nightly fmt --all -- --check` | Initially reported formatting only; formatted and reran successfully at `f36a5e8b0bda97c4c2f965647dda102846ace1ac`. |

No `unsafe` or FFI code changed. Direct production edit is safe Rust in the existing evaluator; indirect impact review remains requested from reviewers. No independent v3.0.17 paired AFTER result at this checkpoint is claimed yet; see the open Gap and historical endpoint limitations in the evidence package.
