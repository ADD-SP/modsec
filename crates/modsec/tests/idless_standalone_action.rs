use modsec::{Engine, Request};

#[test]
fn public_minimal_and_native_ordered_fixture_are_admitted_and_execute() {
    let minimal = format!(
        "{}",
        include_str!(
            "../../../verification/gaps/T-1831-idless-evidence/configs/00-published-minimal.conf"
        )
    );
    let rules = Engine
        .load(&minimal)
        .expect("native accepts published minimal SecAction");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/peach"));
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages().is_empty(),
        "late nolog default applies to idless action"
    );

    let source = include_str!(
        "../../../verification/gaps/T-1831-idless-evidence/configs/10-new-log-p1.conf"
    );
    let rules = Engine
        .load(source)
        .expect("native accepts ordered idless fixture");
    for (uri, method) in [
        (b"/peach".as_slice(), "GET"),
        (b"/melon".as_slice(), "POST"),
        (b"/peach".as_slice(), "GET"),
        (b"/melon".as_slice(), "POST"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), uri));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("copy").unwrap().unwrap(), b"fig");
        assert_eq!(tx.tx_get("first").unwrap().unwrap(), b"lime");
        assert_eq!(tx.tx_get("silent").unwrap().unwrap(), b"pear");
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("fig-copy"))
        );
        let _implicit = tx
            .messages()
            .iter()
            .find(|m| m.rule_id == 0 && m.message.as_deref() == Some("apricot-early"))
            .unwrap();
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("apricot-explicit")
                    && m.logdata.as_deref() == Some("copy=fig;first=lime"))
        );
        tx.process_logging().unwrap();
    }
}
