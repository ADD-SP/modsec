# `@noMatch` predicate

The public `StringOperator::NoMatch` operator is byte-oriented and always returns `false`, regardless of input or parameter. The rule evaluator routes its constant-false `MethodOperator::NoMatch` branches through the same internal predicate. The UNIT replay adapter dispatches its `noMatch` component operation to the public operator; malformed hex and unknown operation names remain adapter errors.

Run the focused checks with:

```sh
cargo test -p modsec --lib operators::tests::no_match_uses_the_shared_constant_false_predicate
cargo test -p modsec-unit-replay no_match_component_dispatch_uses_shared_operator_for_fruit_bytes
```

These synthetic fruit-label tests do not execute the original corpus or admit fixture files. They cover matching-independent false results, empty bytes, malformed input and unsupported dispatch.
