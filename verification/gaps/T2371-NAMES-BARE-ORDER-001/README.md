# T2371-NAMES-BARE-ORDER-001 — ordinary bare-name order

Status: **partially addressed; exact-head paired AFTER and independent Safety evidence remain outstanding.** Scope is ordinary bare `ARGS_NAMES`, `ARGS_GET_NAMES`, and `ARGS_POST_NAMES`, outside chains and `multiMatch`. This report does not claim general ModSecurity parity.

## Public counterexample and provenance

Source: public PR [#1105](https://github.com/ADD-SP/modsec/pull/1105), full comment **7806289147**. The public comment specifies this exact configuration (SHA-256 `145d0facc17bd75ed05f12f5243e25b98ec1de6d076ca8784ccab9d01b3cc6fc`):

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecAction "id:237170,phase:1,pass,nolog,setvar:tx.hits=0,setvar:tx.saved=empty,setvar:tx.trace=seed"
SecRule ARGS_NAMES "@rx ^(nectarine|nashi)$" "id:237171,phase:2,pass,log,t:none,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.hits=+1,setvar:tx.saved=%{MATCHED_VAR_NAME},setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}"
SecRule TX:hits "@ge 0" "id:237172,phase:3,pass,log,msg:later,logdata:'%{TX.hits}|%{TX.saved}|%{TX.trace}'"
```

The primary request is `GET /grove?nectarine=pear&nashi=fig&nectarine=plum` with an empty body; the mirror is `GET /grove?nashi=plum&nectarine=pear&nashi=fig`. The public comment reports three effects and one phase-2 fruit message on each side. For the primary request native v3.0.17 retains `ARGS_NAMES:nashi` and trace `seed/ARGS_NAMES:nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi`; Rust at the measured integrated-main endpoint retained `ARGS_NAMES:nectarine` and trace `seed/ARGS_NAMES:nectarine/ARGS_NAMES:nashi/ARGS_NAMES:nectarine`. The mirror reverses the retained name (native `nectarine`, Rust `nashi`). Distinct-name and negative controls agreed. The comment also documents analogous ordinary GET-name and POST-name cases, combined query/form behavior, and phase variation; those are bounded reported observations, not independent evidence for this commit.

The comment's exact rule text and request URIs are preserved here. It does **not** include historical raw stdout files or all historical physical input bytes; those are not reconstructed or represented as archived raw observations. Unspecified details of the original run are not inferred. No private artifact, archived executable, or inode-continuity claim is used.

## Implementation and checks

At task fork `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`, published #1154 head `41a41a5708fef3a8d60762824d67931f350701bb` grouped by draining and replacing `leaf_matched_contexts`. The fix at `f38bfed067c618980611e9c047695ea06f64f7f3` derives the per-name singular context from references and leaves the original successful physical-occurrence vector, spelling, multiplicity, and order intact for later metadata projection. Effect scheduling remains a separate candidate-reference view. No CXX adapter contract or FFI source was changed.

Recorded checks:

| Command | Endpoint/configuration | Result |
|---|---|---|
| `cargo test -p modsec --test request_fields --locked` | task worktree `f38bfed067c618980611e9c047695ea06f64f7f3`, normal locked workspace | 148 passed |
| `cargo test -p modsec --test phase1 --locked three_independent_transactions` | same task worktree | 1 passed; original GET/POST/GET rule 1001/status 403 regression |
| `cargo clippy -p modsec --all-targets --locked -- -D warnings` | `f38bfed067c618980611e9c047695ea06f64f7f3` | passed |
| `cargo +nightly fmt --all -- --check` | `f38bfed067c618980611e9c047695ea06f64f7f3` | passed |
| clean `cargo build --locked -p modsec` and `cargo test --locked -p modsec --test request_fields` | clean container checked out `41a41a5708fef3a8d60762824d67931f350701bb`; only `evaluate.rs` overlaid from `f38bfed067c618980611e9c047695ea06f64f7f3` (SHA-256 `daf09358e28e26f4a744ca07e47a914776e2da8b106729f0fb14a914950e9782`) | build passed; 148 passed |

`cargo test --workspace --locked` on the task worktree ran but failed an unrelated existing `target_update::target_exclusions::compiled_selectors_apply_exclusions_to_borrowed_candidates` assertion: `Compiled::new("REQUEST_HEADERS|!REQUEST_HEADERS:/[/").is_err()`. The same selected test failed on the clean unmodified `41a41a5708fef3a8d60762824d67931f350701bb` checkout after restoring its evaluator, confirming the failure predates this change. No other workspace-wide conclusion is claimed from that failed command.

No paired native AFTER run at `f38bfed067c618980611e9c047695ea06f64f7f3` is available. The assigned Designer declined a repeat pairing under their current assignment; their source architecture assessment is not behavioral evidence. The public measurements above are author-side evidence at the prior integrated-main endpoint only, not this code endpoint.

## Reachability and §6.4 scope

The change no longer permutes the physical metadata vector entering `plural_metadata_match` → `variables::collection_indices` → `header_bridge::ffi::header_indices`; that existing bridge remains reachable, and its input order is preserved by source inspection. The safe wrapper remains an intermediary, not an unsafe object. This change does not modify bridge declarations/implementation, but the evaluator path reaches the project-authored unsafe CXX declaration indirectly. Prior evidence explicitly found the full object-level assessment insufficient; no current-head independent §6.4 conclusion is claimed here. A current-head Safety assessment remains required before merge.

Excluded: slash selectors, request count, ByMsg, response variables, method-target combinations, chains, `multiMatch`, broader feature parity, and any claim that the native dictionary ordering is generally emulated. The separate #1150 / T2421 plural-copy case is not resolved by this work.
