use modsec::{Engine, Header, Outcome, Request};

#[test]
fn grouped_pattern_actions() {
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    for (label, source, expected) in [
        (
            "plain",
            include_str!("../../../../verification/query-pattern-grouping/plain.conf"),
            include_str!("../../../../verification/query-pattern-grouping/plain.native.txt"),
        ),
        (
            "appended",
            include_str!("../../../../verification/query-pattern-grouping/appended.conf"),
            include_str!("../../../../verification/query-pattern-grouping/appended.native.txt"),
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut actual = String::new();
        for uri in
            include_str!("../../../../verification/query-pattern-grouping/inputs.txt").lines()
        {
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            actual.push_str(&format!("{uri}\n"));
            for message in tx.messages() {
                actual.push_str(&format!(
                    "{}|{}\n",
                    message.rule_id,
                    message.logdata.as_deref().unwrap_or("")
                ));
            }
        }
        println!("{label}\n{actual}");
        assert_eq!(actual, expected, "{label}");
    }
}
