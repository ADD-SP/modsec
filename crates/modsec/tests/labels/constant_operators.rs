use modsec::operators::StringOperator;

#[test]
fn direct_constant_predicates_ignore_all_input_and_parameter_bytes() {
    // Both predicates are total and infallible: there is no invalid-input error
    // path. Empty, NUL and non-UTF-8 strings exercise the byte API boundaries.
    let values: &[&[u8]] = &[
        b"marigold",
        b"ceramic bowl",
        b"",
        b"\0",
        b"iris\0petal",
        b"\xff",
    ];
    for &input in values {
        for &parameter in values {
            assert!(StringOperator::UnconditionalMatch.evaluate(input, parameter));
            assert!(!StringOperator::NoMatch.evaluate(input, parameter));
        }
    }
}

#[test]
fn direct_constants_are_send_sync_and_reusable() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<StringOperator>();
    for _ in 0..3 {
        assert!(StringOperator::UnconditionalMatch.evaluate(b"iris", b""));
        assert!(!StringOperator::NoMatch.evaluate(b"iris", b""));
    }
}
