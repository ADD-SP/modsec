# `@rx` on decimal collection cardinalities

- **Category/status:** functional gap; implementation and permanent regression added in PR #620; independent verification and closure pending.
- **Discovery SHA:** `682a8309e6d7caedfd26f4061b0e50f8e08f5d56` (pre-implementation behavior).
- **Scope:** ordinary non-global `@rx` on the already supported request-header count and keyed TX count selectors. Numeric comparison semantics, match engines, FFI, captures and global regex behavior are out of scope.
- **Expected/native behavior:** installed unmodified ModSecurity v3.0.17 accepts the tested rules and applies regular text matching to the decimal count. The native matrix and raw outputs are summarized in `verification/evidence/count-rx/README.md`; complete archive provenance and hash are listed there.
- **Prior Rust behavior:** compiler/operator rejected `@rx` for decimal-count selectors.
- **Fix and self-test:** use the established compiled regex/operator and transformation execution path on the decimal byte representation, with no bespoke matcher. `cargo test -p modsec --test request_count --locked` exercises request counts 0/1/2, keyed TX cardinality, transformation, wrong expected digits, a later TX marker, and malformed-pattern load error. Numeric count tests remain in the same target.
- **Native matrix:** tiny digit literals on synthetic fruit counts, including wrong expected values; simple `t:length` cardinality control; numeric `@eq` controls; malformed regex load errors; fresh transactions and a later marker to establish outcomes and absence of leakage. Native comparison is participating-design measurement, not independent Rust verification.
- **Limits:** no complex patterns, security scenarios, performance tests, or general regex compatibility claim. Preserve the native artifact reference and this entry until an independent current-head review/verification records its conclusion; then close only if the tested range and regressions pass.
