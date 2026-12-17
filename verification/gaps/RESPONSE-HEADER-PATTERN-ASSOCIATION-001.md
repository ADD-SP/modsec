# RESPONSE-HEADER-PATTERN-ASSOCIATION-001

- **Category:** semantic difference / retained metadata and transaction-variable effects
- **Status:** author BEFORE/AFTER comparison complete; implementation regression checked; published PR review and §6.4 evidence pending
- **Scope:** ordinary, non-chain response-value rules using a positive slash-regex selector over multiple response labels; physical header name/value association for ordered TX setvar replay and retained logdata
- **Observed against:** public PR #962 comment 7806780152, product endpoint `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`
- **Implementation checkpoint:** `3c9ff79853d712987c59b899a3fa10cb51d0e03b`; control regressions and formatting checkpoint `032ce3ab83de69178ffec34584120fe6fccd62cb`
- **Regression:** `crates/modsec/tests/early_response_headers.rs::{broad_response_pattern_keeps_native_name_value_pair_for_tx_and_logdata,response_pattern_pairing_survives_order_and_unrelated_label_controls}`
- **Reproduction/evidence:** [`evidence/T2392/`](evidence/T2392/README.md)

The public reduced rule observes a native dictionary iteration order distinct from selector/input enumeration. The implementation obtains the existing native index projection and permutes candidate indices without separating their value/name pair. TX replay and retained logdata therefore refer to the same physical occurrence. If the native adapter cannot provide a complete in-bounds projection, candidate order falls back to the prior selector order. The Designer's paired source-compiled Rust AFTER comparison reports 216/216 standard snapshots equal to preserved native v3.0.17 observations versus 171/216 before; all 45 previous broad-pattern differences resolve. Original public reduced control remains 18/18 equal. Controls include reverse order, changed last label, same-spelling duplicates, unrelated-label alteration, anchored and literal selectors, prior predicate, and fresh empty.

The tracked BEFORE artifact is source-only; the earlier raw historical fixture/client bytes were unavailable and are not claimed. The participating Designer reported restoring that source-only archive byte-for-byte to a different inode/path; no continuity assertion is made. See endpoint-specific report and later AFTER supplement for exact provenance. This record does not assert broad compatibility or close the gap pending independent post-fix comparison.
