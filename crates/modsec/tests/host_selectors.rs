use modsec::{Engine, Outcome, Request};

#[test]
fn host_supplied_scalars_drive_rules_and_missing_values_stay_missing() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule UNIQUE_ID \"@streq req-901\" \"id:901,phase:1,deny,status:401\"\n",
            "SecRule REMOTE_ADDR \"@streq 192.0.2.9\" \"id:902,phase:1,deny,status:402\"\n",
            "SecRule REMOTE_HOST \"@streq 192.0.2.9\" \"id:907,phase:1,deny,status:407\"\n",
            "SecRule REMOTE_PORT \"@streq 45678\" \"id:903,phase:1,deny,status:403\"\n",
            "SecRule SERVER_ADDR \"@streq 198.51.100.4\" \"id:904,phase:1,deny,status:404\"\n",
            "SecRule SERVER_PORT \"@streq 8443\" \"id:905,phase:1,deny,status:405\"\n",
        ))
        .unwrap();
    // Give each selector its own rule set and transaction: a deny action is
    // terminal, so placing these rules together would hide later selectors.
    let values: [(&str, &[u8], u64); 6] = [
        ("UNIQUE_ID", b"req-901", 901),
        ("REMOTE_ADDR", b"192.0.2.9", 902),
        ("REMOTE_HOST", b"192.0.2.9", 907),
        ("REMOTE_PORT", b"45678", 903),
        ("SERVER_ADDR", b"198.51.100.4", 904),
        ("SERVER_PORT", b"8443", 905),
    ];
    for (selector, value, rule_id) in values {
        let rule = format!(
            "SecRuleEngine On\nSecRule {selector} \"@streq {}\" \"id:{rule_id},phase:1,deny,status:403\"\n",
            std::str::from_utf8(value).unwrap()
        );
        let single_selector = Engine.load(&rule).unwrap();
        let request = Request::with_uri(b"GET", b"/")
            .with_unique_id(b"req-901")
            .with_remote_addr(b"192.0.2.9")
            .with_remote_port(b"45678")
            .with_server_addr(b"198.51.100.4")
            .with_server_port(b"8443");
        let mut tx = single_selector.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id
            },
            "selector {selector} must match its host-supplied value"
        );
    }

    let empty_rules = Engine
        .load("SecRuleEngine On\nSecRule UNIQUE_ID \"@streq req-901\" \"id:906,phase:1,deny,status:406\"\n")
        .unwrap();
    let empty = empty_rules.transaction(Request::with_uri(b"GET", b"/").with_unique_id(b""));
    let mut empty = empty;
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);

    let mut missing = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );

    // Both names resolve the same borrowed connection value, independently
    // across transactions; omitted input remains missing rather than empty.
    let alias = Engine
        .load("SecRuleEngine On\nSecRule REMOTE_HOST \"@streq 203.0.113.77\" \"id:908,phase:1,deny,status:408\"\n")
        .unwrap();
    for expected in [
        Outcome::Deny {
            status: 408,
            rule_id: 908,
        },
        Outcome::Continue,
    ] {
        let request = if matches!(expected, Outcome::Continue) {
            Request::with_uri(b"GET", b"/")
        } else {
            Request::with_uri(b"GET", b"/").with_remote_addr(b"203.0.113.77")
        };
        let mut tx = alias.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
}
