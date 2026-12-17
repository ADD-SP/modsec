use modsec::{Engine, Header, Outcome, Request};

#[test]
fn tx_empty_selection_and_present_empty_value_remain_distinct() {
    // Synthetic fruit-label rules only: no policy fixture or disruptive action.
    for (operator, empty_value_matches, absent_matches) in [
        ("!@rx .", true, false),
        ("!@streq apple", true, false),
        ("!@eq 7", true, true),
        ("@rx ^$", true, false),
        ("@streq apple", false, false),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule TX:/^fruit_[0-9]+$/ \"{operator}\" \"id:98101,phase:1,pass,log,msg:'fruit-selected',setvar:TX.seen=+1\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for (value, expected) in [
            (None, absent_matches),
            (Some(b"".as_slice()), empty_value_matches),
        ] {
            let mut tx = rules.transaction(Request::new("GET"));
            tx.tx_set("unrelated", b"pear").unwrap();
            if let Some(value) = value {
                tx.tx_set("fruit_1", value).unwrap();
            }
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().len(),
                usize::from(expected),
                "{operator} {value:?}"
            );
            assert_eq!(
                tx.tx_get("seen").unwrap(),
                expected.then_some(b"1".as_slice())
            );
        }
    }
}

#[test]
fn ordinary_form_lifecycle_retains_query_and_post_values_without_tx_phantoms() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecRule TX:/^vegetable_[0-9]+$/ \"!@rx .\" \"id:98110,phase:2,pass,log,msg:'unexpected-selection'\"\n",
        "SecRule ARGS_GET:fruit \"@streq pear\" \"id:98111,phase:1,pass,log,msg:'query-pear'\"\n",
        "SecRule ARGS_POST:fruit \"@streq apple\" \"id:98112,phase:2,pass,log,msg:'form-apple'\"\n",
        "SecRule ARGS_POST:fruit \"@streq apple\" \"id:98113,phase:3,pass,log,msg:'retained-apple'\"\n",
        "SecRule ARGS_POST:fruit \"@streq apple\" \"id:98115,phase:5,pass,log,msg:'logged-apple'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for (body, expected_ids) in [
        (b"fruit=apple".as_slice(), vec![98111, 98112, 98113, 98115]),
        (b"fruit=plum".as_slice(), vec![98111]),
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?fruit=pear")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            expected_ids
        );
        assert_eq!(
            tx.readback(b"ARGS_GET:fruit").unwrap().unwrap()[0]
                .bytes
                .as_ref(),
            b"pear"
        );
        let value = body.strip_prefix(b"fruit=").unwrap();
        assert_eq!(
            tx.readback(b"ARGS_POST:fruit").unwrap().unwrap()[0]
                .bytes
                .as_ref(),
            value
        );
    }
}
