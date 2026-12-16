# MATCHED-VAR-CHAIN-OPERAND-001 — ordinary comparison operands in chain continuations

**Status:** implemented; author-side native observations retained; expanded Rust regression added. **Scope:** ordinary singular `%{MATCHED_VAR}` and `%{MATCHED_VAR_NAME}` macros used as string-comparison operands on later links of a successful rule chain. No target-selection, replay, pattern, header, scalar/collection, or TX semantics are claimed.

**Current implementation revision:** `7f25168c476954eb85bea3beeec67784fcba4131`. This revision restricts match-context propagation to ordinary request-variable string operands. TX value/count, request-count, and IP-value operands explicitly receive no chain context; `dynamic_string_operands.rs::chain_context_is_not_propagated_to_tx_count_or_ip_operands` guards these off-route paths. No native claim is made for those targets.

## Behavior and rationale

An ordinary match-value/name macro in a chain continuation is evaluated against the most recent successful link's matched candidate. The candidate and name reflect that link's transformations/target. Failed links do not evaluate later links; chain-local state does not make match values available to a subsequent independent rule or a new transaction. Missing-context behavior outside this chain use remains intentionally unchanged: `dynamic_string_operands.rs::absent_non_tx_operand_reference_still_errors` remains a permanent regression.

## Evidence

The complete source-only local v3.0.17 native measurement bundle, including original/minimal rule fixtures, one shared ordered input file, client, build/run scripts, allowlisted environment capture, configuration, per-case raw outputs, summary and limits is in [`T-1706-native-position/`](T-1706-native-position/README.md). The originating participant archive SHA-256 is `4dd43ebdc5f7cfa0afe8059453634ebbbf20787c0e839812310e18a5e2b0a806`. The unchanged native files are the shared oracle inputs; the native run reported 24 accepted rule configurations × 8 ordered fresh transactions and retained one expected load rejection. Commands and identities are in its README and raw records.

Key native observations: two transformed successful links make the third value operand see `pear` rather than starter `apple`; the name operand sees `ARGS:b` rather than `ARGS:a`. Literal controls separate these outcomes. Missing starter/target, false starter, and failed middle link do not set the chain marker. Subsequent independent macro rules do not reuse chain state. An ordered repeat request reproduces its original observation. Native log callback/retained ID, literal msg/data and downstream phase readbacks are retained. Native standalone empty-argument observations do not justify changing Rust's missing-context error semantics.

The fixed-literal native logs avoid conflating operand resolution with retained message interpolation. Rust regressions cover latest transformed value vs starter, latest name vs starter, failed middle continuation, independent later-rule memory and a fresh transaction; the older absent-context error case remains intact.

## Limits and reproduction

The attached native runs are author-side observations, not independent Rust verification. To reproduce, run the commands in the bundle README against unchanged fixture files and local public v3.0.17, using separate output/build directories for native and Rust. No production reference dependency, network, instrumentation, security input, or authored `unsafe`/FFI change is involved. Unmeasured scalar/collection/TX and target-side `MATCHED-VAR-CHAIN-LATEST-001` behaviors remain explicitly out of scope.

### Rust before/after result

Exact raw earlier targeted test outputs and commands are retained in `T-1706-native-position/rust/`. The pre-fix detached revision `09245272` failed four chain-context tests with `State(MissingVariable("MATCHED_VAR"))`; the former corrected revision passed all 11 tests. At current revision `7f25168c476954eb85bea3beeec67784fcba4131`, `cargo test -p modsec --test dynamic_string_operands --locked` passes all 12 tests, including explicit no-context guards for TX value/count, request-count, and IP targets. This incremental restriction is based on preserving unmeasured target semantics, not a new native claim. The shared native fixture and ordered input corpus remain unchanged. These are author-side results, not independent verification.
