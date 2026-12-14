use modsec::{Engine, Outcome, Request};

#[test]
fn host_supplied_scalars_drive_rules_and_missing_values_stay_missing() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule UNIQUE_ID \"@streq req-901\" \"id:901,phase:1,deny,status:401\"\n",
            "SecRule REMOTE_ADDR \"@streq 192.0.2.9\" \"id:902,phase:1,deny,status:402\"\n",
            "SecRule REMOTE_PORT \"@streq 45678\" \"id:903,phase:1,deny,status:403\"\n",
            "SecRule SERVER_ADDR \"@streq 198.51.100.4\" \"id:904,phase:1,deny,status:404\"\n",
            "SecRule SERVER_PORT \"@streq 8443\" \"id:905,phase:1,deny,status:405\"\n",
        ))
        .unwrap();
    let mut req = Request::with_uri(b"GET", b"/")
        .with_unique_id(b"req-901")
        .with_remote_addr(b"192.0.2.9")
        .with_remote_port(b"45678")
        .with_server_addr(b"198.51.100.4")
        .with_server_port(b"8443");
    let mut tx = rules.transaction(req);
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 901
        }
    );

    req = Request::with_uri(b"GET", b"/")
        .with_unique_id(b"")
        .with_remote_addr(b"192.0.2.9")
        .with_remote_port(b"45678")
        .with_server_addr(b"198.51.100.4")
        .with_server_port(b"8443");
    let mut empty = rules.transaction(req);
    assert_eq!(
        empty.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 902
        }
    );

    let mut missing = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
}
