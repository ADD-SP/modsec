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

#[test]
fn seclang_constant_tail_uses_whole_operand_regex_and_later_tx_actions() {
    use modsec::{Engine, Outcome, Request};
    for (fixture, selected) in [
        (
            include_str!("../../../../verification/constant-tail/tail.conf"),
            false,
        ),
        (
            include_str!("../../../../verification/constant-tail/neg-tail.conf"),
            true,
        ),
        (
            include_str!("../../../../verification/constant-tail/plain.conf"),
            true,
        ),
        (
            include_str!("../../../../verification/constant-tail/neg-plain.conf"),
            false,
        ),
        (
            include_str!("../../../../verification/constant-tail/empty-tail.conf"),
            true,
        ),
        (
            include_str!("../../../../verification/constant-tail/nomatch.conf"),
            false,
        ),
        (
            include_str!("../../../../verification/constant-tail/neg-nomatch.conf"),
            true,
        ),
    ] {
        let rules = Engine.load(fixture).unwrap();
        for method in [b"GET".as_slice(), b"POST", b"GET"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/marigold"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            let messages: Vec<_> = tx
                .messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref().unwrap_or("")))
                .collect();
            assert_eq!(
                messages,
                if selected {
                    vec![(269601, "selected"), (269603, "selected-readback")]
                } else {
                    vec![(269602, "initial")]
                }
            );
        }
    }
}

#[test]
fn constant_tail_invalid_regex_is_a_load_error_not_an_ignored_parameter() {
    assert!(
        modsec::Engine
            .load(include_str!(
                "../../../../verification/constant-tail/bad.conf"
            ))
            .is_err()
    );
}
