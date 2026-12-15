use modsec::{Engine, Header, Request};

const RULES: &str = concat!(
    "SecRuleEngine On\n",
    "SecRequestBodyAccess On\n",
    "SecRule REQUEST_METHOD \"@streq POST\" \"id:98301,phase:2,pass,log,msg:'apple-%{REQUEST_BODY_LENGTH}',logdata:'length=%{REQUEST_BODY_LENGTH}'\"\n",
    "SecRule REQUEST_BODY \"@streq mango\" \"id:98302,phase:2,pass,log,msg:'plum-%{REQUEST_BODY_LENGTH}',logdata:'length=%{REQUEST_BODY_LENGTH}'\"\n",
);

#[test]
fn phase_two_length_macro_omits_zero_text_but_formats_nonzero_length() {
    let rules = Engine.load(RULES).unwrap();

    // Preserve the original ordered public comparison inputs: positive
    // control, other nonempty fruit, then empty body.
    for (body, expected_ids, expected_text) in [
        (&b"mango"[..], vec![98301, 98302], "5"),
        (&b"plum"[..], vec![98301], "4"),
        (&b""[..], vec![98301], ""),
    ] {
        let headers = [Header {
            name: b"content-type",
            value: b"text/plain",
        }];
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();

        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            expected_ids
        );
        let first = &tx.messages()[0];
        let expected_message = format!("apple-{expected_text}");
        let expected_data = format!("length={expected_text}");
        assert_eq!(first.message.as_deref(), Some(expected_message.as_str()));
        assert_eq!(first.logdata.as_deref(), Some(expected_data.as_str()));
        if expected_ids.len() == 2 {
            assert_eq!(tx.messages()[1].message.as_deref(), Some("plum-5"));
            assert_eq!(tx.messages()[1].logdata.as_deref(), Some("length=5"));
        }
    }
}

#[test]
fn empty_length_remains_numeric_zero_for_rule_selection() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 0\" \"id:98303,phase:2,pass,log,msg:'numeric-zero'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b""));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("numeric-zero"));
}
