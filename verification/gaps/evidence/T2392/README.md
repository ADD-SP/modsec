# T-2392 response-pattern association evidence

This evidence folder combines the public reduced reproduction and the assigned Designer's endpoint-specific BEFORE/AFTER records. It is finite ordinary synthetic label/pass/log conformance only. It does not assert full compatibility, safety clearance, or Gap closure.

## Public source and exact reduced input

The cited source is the full public PR #962 discussion item `7806780152`; the original test endpoint in that item is `cb0e348d8cd89a7eb1b8e73a1fb728aab62155e5`. The public comparison was carried out on the then integrated product checkout `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`; these are distinct endpoint identities. The exact fenced rule was independently traversed in PR discussion and is retained as `before/public.conf` with its corresponding content hash in `before/input-hashes.json`:

```apache
SecRuleEngine On
SecRule RESPONSE_HEADERS:/^X-.*$/ "@rx .*" "id:894103,phase:1,pass,log,msg:'p1s3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s3',setvar:TX.p1s3=%{MATCHED_VAR},setvar:TX.p1s3n=%{MATCHED_VAR_NAME}"
```

The exact ordered labels are `x-crate=fig`, `X-Other=guava`, `X-Crate=apricot`. The public comment does not specify historical file bytes or inode continuity; no historical full fixture/client is claimed. It also does not specify any unstated execution details. The BEFORE study explicitly records its chosen method, request, phases, response metadata, versions, hashes, and limits in `before/REPORT.md`. The BEFORE source archive hash is `ccb7912fe7d71ff8b861547ce3f7ae00abb0133178f3a820a692feaf70215ce1`.

## Results and interpretations

The participating Designer's BEFORE report records 216 snapshots (24 config/input pairs × 3 fresh repeats × phases 1/2/3): 171 equal, 45 different. Its native public reduced observations were retained logdata `RESPONSE_HEADERS:X-Other=guava`, `TX.p1s3=guava`, and `TX.p1s3n=RESPONSE_HEADERS:X-Other`; the prior Rust behavior used apricot. Native also selected guava after reversal, unrelated-label alteration, and same-spelling controls. Narrow anchored, literal and `@streq apricot` cases agreed; fresh empty input had no message/TX. Public reduced #962 behavior is distinguished from the separate #923 reduced predicate control, which agreed in the BEFORE set.

These are Designer BEFORE observations, not this author's independent evidence. Raw streams, decoded normalization, fixtures, configs, source clients, comparison code and reproduction script are retained under `before/`. `before/REPORT.md` identifies the exact scope and omissions. `AFTER/` will be filled from the assigned Designer's exact-checkpoint run; source archive restoration provenance must be preserved. Both endpoints use installed unmodified v3.0.17 and independently compiled clients, never an archived executable.

## Reproduction

Use a disposable product source checkout at the endpoint named by the selected report; the script copies only a temporary example consumer into that disposable checkout. It reuses the checked-in rule and input files, compiles Rust source and a new C++ client, and writes endpoint-labeled raw/normalized outputs. See `before/reproduce.sh` and the AFTER report for endpoint-specific exact commands. Reproduction intentionally does not execute a security suite or scenario.

## Implementation and verification scope

The product change is in `crates/modsec/src/evaluate.rs`. It obtains the native order through the existing safe collection-index wrapper and reorders indices, preserving each header value/name pairing. It does not change request handling, count, method, chain/multiMatch, transport, FFI declarations, native bridge or foreign contract. The existing `early_response_headers` grouped binary now has exact 894103 assertions, order/unrelated-label cases, anchored and literal controls, empty-value distinction, and existing prior-predicate regressions.

Affected §6.4 reachability inventory to be independently covered at the published head: `evaluate::native_ordered_matches` / `native_order_indices` (safe internal functions) → `variables::collection_indices` (safe wrapper) → `header_bridge::ffi::header_indices` → existing `unsafe extern "C" modsec_header_indices` declaration and call block → existing C++ `modsec_header_indices` implementation. The header-index FFI contract and implementation are unchanged; indirect reachability still matters. No new unsafe code or dependency is introduced. Independent safety evidence must be attached to the published exact head before merge.

Commands/results currently tracked by author (revision `032ce3ab83de69178ffec34584120fe6fccd62cb`, locked dependencies, inherited Cargo settings):

| Check | Command | Result |
|---|---|---|
| Changed-scope integration target | `cargo test -p modsec --test early_response_headers --locked` | 90 passed, 0 failed |
| §2.1 regression | `cargo test -p modsec --test phase1 three_independent_transactions --locked` | 1 passed; the test exercises GET/POST-deny/GET on `/example`, rule 1001/status 403 |
| Build | `cargo build -p modsec --locked` | passed |
| Clean-source build | `git worktree add --detach /tmp/T2392-clean 032ce3ab83de69178ffec34584120fe6fccd62cb`; verify `git rev-parse HEAD`; `cargo build -p modsec --locked` | passed from a fresh source worktree at the exact checkpoint with inherited Cargo configuration; not an uncached-cache claim |
| Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | passed |
| Format | `cargo +nightly fmt --all -- --check` | passed after applying rustfmt |
| Workspace | `cargo test --workspace --locked` | stopped on `target_exclusions::compiled_selectors_apply_exclusions_to_borrowed_candidates`; independently reproduced at exact task base `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`, expecting `Compiled::new("REQUEST_HEADERS|!REQUEST_HEADERS:/[/").is_err()`. This unrelated baseline failure remains out of scope. |

No production libmodsecurity linkage; the installed native reference is used only for isolated comparison. No intervention calls, traffic, credentials, real policies, security tests, instrumentation, or random/suite execution.
