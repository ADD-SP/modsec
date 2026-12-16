# ARGS-COUNT-STRING-001 — ordinary byte comparisons of supported collection counts

Status: partially implemented; author-side targeted regressions pass. Native reference evidence is participating design measurement, not independent review. Scope: ordinary `@streq` and `@contains` against decimal whole or literal-keyed counts for ordinary `ARGS`/`ARGS_GET`/`ARGS_POST`, `ARGS_NAMES`, and `RESPONSE_HEADERS`/`RESPONSE_HEADERS_NAMES` in measured phases only.

## Counterexample and root cause

The fixed synthetic matrix in `evidence/t1558-native/` uses unchanged ModSecurity v3.0.17 public APIs. It loads identical self-contained rule files and processes 24 transactions through one compiled ruleset with fresh transactions. Native accepted and evaluated 672 rules (5,376 rule/transaction evaluations). Exact ordered hits and misses, log IDs and transaction associations, `msg=pear`, `data=plum`, and collection readbacks are retained. The checker passed. Crucially, native accepts `&ARGS @streq 2` and `&ARGS_NAMES @streq 1` and discriminates counts that match from those that do not.

Before this change, the Rust compiler rejected plain string predicates on these collection-count families at a shared compile-time family admission guard; the existing `@streq` rejection assertion captured that behavior. Root cause is admission policy, not inability to represent a decimal count: count evaluation already emits decimal bytes, and numeric comparisons already consume them. The change admits only the measured family/operator combination; it does not alter count computation.

## Reproduction and evidence

See `evidence/t1558-native/README.en.md` and `.zh.md` for the exact isolated build/run commands, transaction-to-phase mapping, input semantics and scope. `native.cpp`, three configs, `transactions.tsv`, `rules.tsv`, expected results, raw stdout/stderr and `check.py` are retained. Re-run in the documented ModSecurity 3.0.17 environment; never overwrite originals. The original artifact was `T1558-native-count-string-evidence-final.json`, SHA-256 `074001353b73f020ad8a4fa24f62b1537c0a0a54dcc7f65a30cdd3176425ef3b`.

Rust before-state source is the parent of the implementation commit: `git show 1853a6a^:crates/modsec/src/compile.rs`; its test expected loading `&ARGS @streq 2` to fail. After-state targeted regression is `cargo test -p modsec --test request_count`; see test source and CI/PR records for complete commands and outcomes. The regression now asserts an actual matching `Deny` ID and a nonmatching `Continue`, not mere load acceptance. The prior request-header numeric tests and independent transaction readback suite remain.

## Impact and explicit limits

This is a narrow predicate-loading compatibility increment. It does not imply support for regex, nonliteral keys, arbitrary collection families, request headers, `TX`, numeric operator widening, transformations/macros, mixed query+form semantics, or unmeasured phases/operands. Unknown-family and unsupported-name rejection controls remain. Native stderr contains normal logged-match warnings; it is preserved verbatim and is not an empty-stderr success criterion. No network, instrumentation, filtering, or interventions were used. The native matrix is participating evidence, not independent validation, and does not establish universal compatibility.
