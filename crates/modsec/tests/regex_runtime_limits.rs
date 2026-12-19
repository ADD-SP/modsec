use modsec::{Engine, Request};

#[test]
fn zero_match_limit_is_a_typed_public_transaction_error_for_rx_and_rxglobal() {
    for operator in ["@rx a", "@rxGlobal a"] {
        let source = format!(
            "SecRuleEngine On\nSecPcreMatchLimit 0\nSecRule REQUEST_METHOD \"{operator}\" \"id:342301,phase:1,pass,log\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut transaction = rules.transaction(Request::new("a"));
        let error = transaction.process_request_headers().unwrap_err();
        assert!(
            matches!(error, modsec::TransactionError::Regex(_)),
            "{operator}: {error:?}"
        );
    }
}

#[test]
fn rxglobal_reports_limit_exhaustion_after_an_earlier_capture() {
    // The first alternative matches immediately; the later search position
    // exercises the bounded global iteration on a short, deterministic input.
    let subject = format!("a{}o{}", "w".repeat(18), "w".repeat(10));
    let source = concat!(
        "SecRuleEngine On\n",
        "SecPcreMatchLimit 2\n",
        "SecRule REQUEST_METHOD \"@rxGlobal (?:a|(w+)+$)\" \"id:342302,phase:1,pass,log\"\n"
    );
    let rules = Engine.load(source).unwrap();
    let mut transaction = rules.transaction(Request::new(&subject));
    assert!(matches!(
        transaction.process_request_headers(),
        Err(modsec::TransactionError::Regex(_))
    ));
}
