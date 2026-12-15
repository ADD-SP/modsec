# SECA-SEPARATOR-TAIL-001 — quoted separator trailing-token syntax

- Category: confirmed loading-compatibility differential; status: implementation fixed, independent file-backed verification pending.
- Scope: v3.0.17 `SecArgumentSeparator` double-quoted operand followed by extra text.
- Discovery context: public PR #450 correction 7730754917 (supersedes 7730577039), fixed baseline `e6ae094308f8ba81563ca26e4fc230235769c3d6`.
- Synthetic inputs only; no external traffic.

## Evidence and regression

Confirmed native v3.0.17 in-memory reproduction: `SecArgumentSeparator ";" tail` is rejected at trailing text; the Rust loader accepted it. The paired single-quoted form `SecArgumentSeparator ';' tail` is accepted by both, but does not apply the requested separator. Existing permanent query regression `SECA-SEPARATOR-QUERY-001` and `crates/modsec/tests/request_fields.rs::quoted_separator_retains_native_query_field_split_and_marker_controls` preserve the earlier behavior/effect controls.

The fix adds a PEG-generated syntax rule for the native double-quoted form: a closing quote must be followed only by whitespace, an optional comment, or end-of-line. This keeps the single-quoted legacy token path distinct and does not change separator setting semantics. The regression `sec_argument_separator_accepts_native_quote_forms_and_uses_the_value` covers double-quoted trailing text, tabs, whitespace-only tails, comments, and retained single-quoted trailing behavior.

Self-test commands:

```text
cargo test -p modsec --test request_fields sec_argument_separator_accepts_native_quote_forms_and_uses_the_value --locked
cargo test -p modsec statement::tests --lib --locked
```

Both passed on fix commit `6b04e96aa74ba8ae3b5269892a11bdcedb636592`. Installed native reference was verified as v3.0.17 using `pkg-config --modversion modsecurity`; the preserved `SECA-SEPARATOR-QUERY-001/native.cpp` was compiled and run, confirming accepted quote forms, resulting query marker behavior, and empty/multi-character load errors. File-backed native-vs-Rust results and additional paired cases (normal/multiple values and preceding-setting controls) remain independent verification work; no conclusion is claimed for them here.

## File-backed paired reproduction

The committed file-backed Rust regression is `request_fields::sec_argument_separator_trailing_tokens_file_backed_reproducer`; it writes paired UTF-8 rule files and loads them through public `Engine::load_file`. The paired native harness is `verification/gaps/SECA-SEPARATOR-TAIL-001/native.cpp`, which calls native `RulesSet::loadFromUri` on those files. Both receive the same two exact contents:

```text
SecArgumentSeparator ':' trailing\n
SecArgumentSeparator ":" trailing\n
```

With installed libmodsecurity `3.0.17`, `g++ verification/gaps/SECA-SEPARATOR-TAIL-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/separator-tail && /tmp/separator-tail /tmp/separator-tail/single.conf /tmp/separator-tail/double.conf` reports single-quoted load `0` and double-quoted load `-1` (parser reports invalid trailing input). Rust reproduces the same acceptance/rejection pair using `cargo test -p modsec --test request_fields sec_argument_separator_trailing_tokens_file_backed_reproducer --locked`. Synthetic local files only.
