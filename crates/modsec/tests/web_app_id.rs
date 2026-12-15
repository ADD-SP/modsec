use modsec::{Engine, Outcome, Request};

#[test]
fn configured_webappid_is_a_rule_variable_across_transactions() {
    let rules = Engine
        .load("SecRuleEngine On\nSecWebAppId fruit-orchard\nSecRule WEBAPPID \"@streq fruit-orchard\" \"id:901,phase:1,pass\"\nSecRule WEBAPPID \"@streq other\" \"id:902,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(rules.web_app_id(), "fruit-orchard");
    for _ in 0..3 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert!(tx.process_request_headers().unwrap() == Outcome::Continue);
    }
}

#[test]
fn omitted_webappid_is_empty_and_invalid_values_error() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule WEBAPPID \"@streq \" \"id:903,phase:1,pass\"")
        .unwrap();
    assert_eq!(rules.web_app_id(), "");
    assert!(
        rules
            .transaction(Request::with_uri(b"GET", b"/"))
            .process_request_headers()
            .unwrap()
            == Outcome::Continue
    );
    assert!(Engine.load("SecWebAppId \"quoted\"").is_err());
    assert!(Engine.load("SecWebAppId").is_err());
}

#[test]
fn repeated_webappid_uses_last_declaration() {
    let rules = Engine.load("SecWebAppId apple\nSecWebAppId pear\nSecRule WEBAPPID \"@streq pear\" \"id:904,phase:1,pass\"").unwrap();
    assert_eq!(rules.web_app_id(), "pear");
    assert!(
        rules
            .transaction(Request::with_uri(b"GET", b"/"))
            .process_request_headers()
            .unwrap()
            == Outcome::Continue
    );
}
