# T-2392 current merged-head paired evidence

This supplementary after run captures the actual current task checkout after the clean merge of main, not the Designer's earlier `b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d` endpoint. Product endpoint: `ea6104ba37b963167087b2684790b99a96d7753e` (verified with `git rev-parse HEAD`). The exact public source is PR #962 comment 7806780152; full discussion was paged to null and the complete body is retained in the preceding evidence directory. The reduced rule is `public.conf`; exact ordered labels and additional controls are represented in shared case files with hashes in `input-hashes.json`.

The source client (`client.rs`) was compiled from source at the current product endpoint using `cargo run --locked -p modsec --example t2392_pair -- <evidence-dir>`; the temporary example file was removed after execution. It consumes the identical committed physical config/input files as the native observation. Native source was compiled separately with C++17 against installed unmodified ModSecurity v3.0.17. Native raw output/normalization in this report is the preserved BEFORE measurement, not a new native run; see `before/REPORT.md` for its endpoint, tool versions, and command. No archived executable was run. Rust raw current-head observation is `after.raw`; native source and Rust result outputs are both retained. `after-validation.txt` records the full comparison and assertions.

Current-head Rust compared with preserved native: 216/216 standard ordered snapshots agree; original reduced public control 18/18 agrees. Exact public rule 894103 observes message/rule/tag effects and TX `p1s3=guava`, `p1s3n=RESPONSE_HEADERS:X-Other`, retained logdata `RESPONSE_HEADERS:X-Other=guava`. Reversed order, altered unrelated label (`X-Else`), repeated spelling, changed-last value, fresh empty, anchored, literal and prior-predicate controls are preserved. Broad regex association uses the actual native physical occurrence and retains value/name pairing; no specific label or input is special-cased. This is finite ordinary synthetic pass/log evidence only and does not claim universal compatibility.

The merged main introduced query-name/order/keyed-target evaluation changes. The current task changes only `evaluate.rs`; the integrated current code path was reviewed semantically and the specific existing `keyed_response_replay::keyed_response_value_pairs_follow_selector_and_physical_candidate_order` regression passed on this endpoint. Full grouped `early_response_headers` target and §2.1 phase1 regression also passed, recorded in PR description/check report. Native order is applied to paired candidate indices; no first/last heuristic on the incoming values is used. Other rule semantics (request, count, method, chain/multiMatch and transport) are unchanged.

Current endpoint toolchain: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05), pkg-config ModSecurity 3.0.17. Raw output SHA-256 and normalized output SHA-256 are listed below; all referenced evidence records remain endpoint-specific. This run reused warmed Cargo target and locked dependencies; it is not an uncached-build claim.

Commands on exact current endpoint:
- `cargo test --locked -p modsec --test early_response_headers` — 90 passed.
- `cargo test --locked -p modsec --test early_response_headers keyed_response_replay::` — 1 passed.
- `cargo test --locked -p modsec --test phase1 three_independent_transactions` — 1 passed.
- `cargo build --locked -p modsec` — passed.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings` — passed.
- `cargo +nightly fmt --all -- --check` — passed.

Current Rust AFTER output `after.raw`: SHA-256 `8e84e7e79e07eaa8729e22ec757c20d9844427b05679feacf674ade0e9ef5156`.
Current Rust normalized observations `rust-after-normalized.json`: SHA-256 `c77aeefe2707ff12ff5a6e5b8393e6d3522449c4c41bdbc16a57b8c234aa8195`.

Limitations: current-head paired comparison reuses the preserved same-version native BEFORE records rather than rebuilding native again. Finite selected phases and synthetic labels only; not full compatibility, safety clearance, or gap closure. §6.4 affected-object inventory is in parent README; independent current-head per-object reports are still required because the code reaches the existing typed CXX adapter indirectly.
