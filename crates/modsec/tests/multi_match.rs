use modsec::{Engine, Outcome, Request};

#[test]
fn multi_match_exposes_successive_transforms_once_to_later_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit\" \"id:1,phase:1,pass,multiMatch,t:urlDecode,t:lowercase,setvar:TX.hit=+1\"\n",
        "SecRule TX:hit \"@streq 1\" \"id:2,phase:1,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/%66RUIT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2
        }
    );
    assert_eq!(tx.tx_get("TX.hit").unwrap(), Some(&b"1"[..]));

    let mut negative = rules.transaction(Request::with_uri(b"GET", b"/vegetable"));
    assert_eq!(
        negative.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(negative.tx_get("TX.hit").unwrap(), None);
}

#[test]
fn repeated_and_identity_rounds_run_actions_only_once_and_none_resets() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit\" \"id:3,phase:1,pass,multiMatch,t:lowercase,t:lowercase,t:none,t:lowercase,setvar:TX.hit=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/FRUIT"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.hit").unwrap(), Some(&b"1"[..]));
}

#[test]
fn rules_without_multi_match_keep_final_transform_only_semantics() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /fruit\" \"id:4,phase:1,deny,t:urlDecode,t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/%66RUIT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 4
        }
    );
}

#[test]
fn js_decode_rule_evaluation_matches_ordinary_fruit_labels() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:6,phase:1,deny,t:jsDecode\"\n",
        ))
        .unwrap();
    for uri in [
        br"/\u0061\u0070\u0070\u006c\u0065".as_slice(),
        br"/\141\160\160\154\145",
        br"/\a\p\p\l\e",
        br"/\x61\x70\x70\x6c\x65",
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 6
            }
        );
    }
    let mut negative = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    assert_eq!(
        negative.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut control = rules.transaction(Request::with_uri(b"GET", br"/\x00"));
    assert_eq!(
        control.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn scalar_tx_multi_match_checks_each_round_without_mutating_value() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule TX:fruit \"@streq apple\" \"id:5,phase:1,deny,status:405,multiMatch,t:lowercase,t:uppercase\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    tx.tx_set("fruit", b"Apple").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 5
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"Apple"[..]));

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule TX:fruit \"@streq apple\" \"id:6,phase:1,deny,status:406,multiMatch,t:lowercase\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    tx.tx_set("fruit", b"Apple").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 406,
            rule_id: 6
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"Apple"[..]));
}

#[test]
fn multi_match_still_rejects_ip_conditions() {
    let error = Engine.load("SecRuleEngine On\nSecRule IP:address \"@streq fruit\" \"id:7,phase:1,pass,multiMatch,t:lowercase\"\n")
        .expect_err("unsupported IP multiMatch must fail loading");
    assert!(
        error
            .to_string()
            .contains("request-variable and scalar TX conditions")
    );
}
