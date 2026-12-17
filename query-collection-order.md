# Query collection readback

After request headers are processed, `Transaction::readback(b"ARGS_GET")` exposes query arguments grouped by argument name: each name's members remain in their original within-name order, and groups follow the first occurrence of each name. This is a host-visible projection; it does not reorder the request's stored input. A keyed selector such as `ARGS_GET:fruit` remains a separate operation.

This behavior is grounded in the scoped v3.0.17 comparison in [gap ARGS-BARE-GROUPING-001](verification/gaps/ARGS-BARE-GROUPING-001.md). It does not assert a universal order for all ModSecurity collections or internal storage.

## Bare query rule evaluation

For a bare `ARGS_GET` rule target, v3.0.17 evaluates repeated query names grouped at their first name occurrence, retaining within-name order. Thus `fruit=pear&berry=lime&fruit=plum` yields the evaluator sequence `pear,plum,lime`; swapping the two fruit values yields `plum,pear,lime`. Different single-occurrence names retain their observed input order. The final retained `MATCHED_VAR_NAME` / message / logdata identify the final successful candidate (`berry` in the first example). This is specifically measured evaluator behavior, not a claim about host readback, storage, other containers, or keyed selectors.

Reproduction and verbatim v3.0.17 output are in [T1179 evidence](verification/evidence/T1179/README.md) (`bare.conf`, `uris.txt`, `reproduce.sh`, `bare.raw`). The permanent Rust regression uses the same synthetic URIs and configuration semantics in `crates/modsec/tests/ordinary_macro_setvars/standalone_argument_candidate_setvar.rs`; run `cargo test -p modsec --test ordinary_macro_setvars standalone_argument_candidate_setvar::`.
