# `@noMatch` predicate

The standalone `StringOperator::NoMatch` operator is byte-oriented and always returns `false`, regardless of input or parameter. It remains available to direct component callers and UNIT replay. It is **not** a registered public SecLang operator in v3.0.17: an operand such as `@noMatch linen` is parsed as an implicit regular-expression pattern. The public compiler treats this exact unregistered `@noMatch` spelling as an implicit Rx operand, following the v3.0.17 scanner grammar; other unsupported operator names retain their load errors. This is a general operand-parsing correction, not a fixture-specific match or a new operator registration. See the bilingual permanent counterexample in `verification/gaps/T1539-NOMATCH-PUBLIC-001.md`.

Run the focused checks with:

```sh
cargo test -p modsec --lib operators::tests::no_match_uses_the_shared_constant_false_predicate
cargo test -p modsec-unit-replay no_match_component_dispatch_uses_shared_operator_for_fruit_bytes
```

These synthetic fruit-label tests do not execute the original corpus or admit fixture files. They cover matching-independent false results, empty bytes, malformed input and unsupported dispatch.
