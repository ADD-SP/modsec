# BODY-LIMIT-DECLARATION-001

- Category: unresolved native-observation scope; status: open.
- Scope: omission versus explicit `SecRequestBodyLimit` and `SecRequestBodyNoFilesLimit` declarations, including explicit values equal to the Rust effective defaults.
- Rust result: `RuleSet::request_body_policy()` now retains optional declaration provenance independently of effective values. Public regression coverage distinguishes omitted and explicit-default values, checks ordered source last-value behavior, and reads a small ordinary form body through a transaction.
- Expected: loaded configuration preserves which of these directives were declared, independently of their effective values; transaction body bytes remain available under the tested ordinary form case.
- Verification: `cargo test -p modsec --test body_configuration_readback --locked` (4 passed); `cargo test -p modsec --lib --locked` (247 passed); `cargo clippy -p modsec --all-targets --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed. These are Rust checks, not native comparison.
- Limitation: no v3.0.17 public-API observation of omitted versus explicitly configured property values has been made for this increment. Effective-default parity is not inferred from declared values. Native comparison remains unresolved; no enforcement, large-input, adversarial, or traffic testing was done.
