use modsec::{Engine, Header, Outcome, Request};

fn request(body: Option<&'static [u8]>) -> Request<'static> {
    let mut request = Request::new("POST").with_headers(&[Header {
        name: b"Content-Type",
        value: b"text/plain",
    }]);
    if let Some(body) = body {
        request = request.with_request_body(body);
    }
    request
}

#[test]
fn phase_one_snapshot_is_empty_and_phase_two_uses_body() {
    for body in [None, Some(&b""[..]), Some(&b"apple"[..])] {
        let rules = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_BODY \"@streq apple\" \"id:971001,phase:1,deny,status:451\"\n")
            .unwrap();
        let mut tx = rules.transaction(request(body));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.request_body(), body);

        let rules = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_BODY \"@streq apple\" \"id:971002,phase:2,deny,status:452\"\n")
            .unwrap();
        let mut tx = rules.transaction(request(body));
        tx.process_request_headers().unwrap();
        let expected = if body == Some(&b"apple"[..]) {
            Outcome::Deny {
                status: 452,
                rule_id: 971002,
            }
        } else {
            Outcome::Continue
        };
        assert_eq!(tx.process_request_body().unwrap(), expected);
        assert_eq!(tx.request_body(), body);
    }
}

#[test]
fn process_partial_rule_view_is_bounded_and_persists_to_later_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 4\n",
            "SecRequestBodyLimitAction ProcessPartial\n",
            "SecRule REQUEST_BODY \"@streq appl\" \"id:971003,phase:3,deny,status:453\"\n",
        ))
        .unwrap();
    let original = b"apple";
    let mut tx = rules.transaction(request(Some(original)));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 971003
        }
    );
    assert_eq!(tx.request_body(), Some(original.as_slice()));
}
