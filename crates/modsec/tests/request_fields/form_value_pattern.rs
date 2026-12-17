#[path = "../../../../verification/form-value-pattern/client.rs"]
mod client;

#[test]
fn ordinary_form_value_pattern_capture_and_concrete_name() {
    for (source, expected) in [
        (
            include_str!("../../../../verification/form-value-pattern/capture.conf"),
            include_str!("../../../../verification/form-value-pattern/before/capture.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/name.conf"),
            include_str!("../../../../verification/form-value-pattern/before/name.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/literal.conf"),
            include_str!("../../../../verification/form-value-pattern/before/literal.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/adjacent.conf"),
            include_str!("../../../../verification/form-value-pattern/before/adjacent.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/combined.conf"),
            include_str!("../../../../verification/form-value-pattern/before/combined.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/combined-control.conf"),
            include_str!(
                "../../../../verification/form-value-pattern/before/combined-control.native"
            ),
        ),
    ] {
        assert_eq!(client::observe(source).unwrap(), expected, "{source}");
    }
}

#[test]
fn ordinary_form_value_pattern_grouping_and_capture_only() {
    for (source, expected) in [
        (
            include_str!("../../../../verification/form-value-pattern/grouped.conf"),
            include_str!("../../../../verification/form-value-pattern/after/grouped.native"),
        ),
        (
            include_str!("../../../../verification/form-value-pattern/capture-only.conf"),
            include_str!("../../../../verification/form-value-pattern/after/capture-only.native"),
        ),
    ] {
        assert_eq!(client::observe(source).unwrap(), expected, "{source}");
    }
}

#[test]
fn ordinary_form_value_pattern_boundary_and_host_attachment_error() {
    use modsec::{Engine, Header, Outcome, Request, RequestBodyAttachError, TransactionError};
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine Off\nSecRequestBodyAccess On\nSecRule ARGS_POST:/^berry$/ \"@rx ^(g[a-z]+)$\" \"id:295531,phase:2,pass,log,capture,setvar:'TX.trace=%{TX.trace}[%{TX.1}]',setvar:'TX.names=%{MATCHED_VAR_NAME}'\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for (body, expected) in [
        (
            b"berry=guava&berry=grape".as_slice(),
            Some(b"[guava][grape]".as_slice()),
        ),
        (b"berry=", None),
        (b"berry=pear", None),
        (b"", None),
    ] {
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/garden").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        tx.set_request_body(body).unwrap();
        assert!(matches!(
            tx.set_request_body(b"berry=guava"),
            Err(TransactionError::RequestBodyUnavailable(
                RequestBodyAttachError::AlreadyPresent
            ))
        ));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("trace").unwrap(), expected);
        assert_eq!(
            tx.tx_get("names").unwrap(),
            expected.map(|_| b"ARGS_POST:berry".as_slice())
        );
        assert_eq!(tx.messages().len(), usize::from(expected.is_some()));
    }
}
