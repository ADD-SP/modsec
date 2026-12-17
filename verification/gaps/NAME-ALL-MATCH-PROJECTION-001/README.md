# Ordinary text-field name projection: T-2565

## Scope and findings

Fresh public-API observations on assigned integrated A2
`edc150fff08b023144f65b0ad53e58c794a5eb8b`, not moving main.
Only correctly encoded in-memory multipart text fields, explicit
`SecRequestBodyAccess On`, engine On, audit Off, ordinary pass/log rules.
The reference is the installed unmodified ModSecurity 3.0.17, identified by
`pkg-config --modversion modsecurity` and `ModSecurity::whoAmI()`.
No traffic, files/uploads, instrumentation, historical-suite inputs, policies,
disabled-access behavior or pattern-selection investigation.

The original residual remains on A2. Fresh reduced input is
`mint=green, sage=`: bare MULTIPART_NAME selects mint / MULTIPART_NAME on
Rust, sage / MULTIPART_NAME:sage on native in phases 2/3/5. Both clients
load and execute successfully. The four-field input also differs (native rose,
Rust mint). Literal mint/sage, bare/keyed name macros, and adjacent
ARGS_POST_NAMES bare/literal observations already agree on A2. The old adjacent
ARGS_POST_NAMES observation is therefore not an outstanding difference in this
fresh tested scope; its original evidence is preserved.

## Cause and change

The evaluator omitted bare MULTIPART_NAME from existing argument-name physical
identity construction and singular dictionary-group projection. Reuse that
projection, without changing variable resolution, candidate/operator traversal,
typed getter order, macro lookup, dependencies, or the existing grouping helper.
The duplicate input mint, sage, mint selects sage, distinguishing dictionary
first-seen group order from simply selecting the last physical field.
The single empty-value sage field verifies an ordinary collection boundary.
Absent literal selectors in the permanent test produce no messages.

The grouped permanent safe-API regression is
`multipart_names::all_match_text_name_projection_retains_group_identity_and_host_order`
in the existing request_body_contracts target. It checks all three phases,
message order/value/name/macros, absent literal names, physical getter
name/value order, duplicate and empty values, ruleset reuse and fresh-transaction
isolation. Existing #1230 regressions and typed getter remain unchanged.

## Reproduction and retained evidence

From the repository root:

```sh
sh verification/gaps/NAME-ALL-MATCH-PROJECTION-001/reproduce.sh
cargo test -p modsec --test request_body_contracts --locked multipart_names
cargo test -p modsec --test phase1 --locked section_2_1_get_post_get_ruleset_is_transaction_local
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

Clients, complete rules and bodies are retained here. No normalization is used.
The script checks 108 ordered messages across four inputs and two fresh
transactions each, comparing engines and the retained native observations.
Each phase returns Continue in Rust and success (1) in native. Logging records
are read through public APIs; no disruptive actions are present.
`baseline.rust.stdout` and `reduced.baseline.rust.stdout` are actual A2
observations before the patch; `native.stdout`, `*.native.stdout`,
`fixed.rust.stdout`, and `*.fixed.rust.stdout` retain actual observations.
The reduced baseline was run by temporarily restoring exactly the A2 evaluator;
the fixed evaluator was restored immediately afterward.

Author local comparison: 108/108 messages agree after repair. Grouped targeted
tests: 3 passed. §2.1: 1 passed. Exact-head clean-checkout checks are separately
recorded in the PR/job evidence, not inferred from development runs.
Tools: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1,
rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11), C++ 14.2.0.
Inherited Cargo configuration is unchanged; all Cargo commands use the lockfile.

## Limits and safety-impact assessment

This is author evidence, not independent confirmation or complete multipart
compatibility. Pattern selectors, chains, multiMatch, uploads and other
collections/actions are not covered. Keep these scopes open. No production
FFI/unsafe objects, contracts, ownership, lifetimes, concurrency or dependencies
are added or changed. No indirect §6.4 object is affected: metadata projection
uses existing safe Vec/index operations after matching; operator inputs and FFI
call sequence are unchanged. No Safety substitution is claimed.
