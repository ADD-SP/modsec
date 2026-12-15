use modsec::{Engine, Outcome, Request};

fn outcome(rules: &modsec::RuleSet) -> Outcome {
    rules
        .transaction(Request::with_uri(b"GET", b"/"))
        .process_request_headers()
        .unwrap()
}

#[test]
fn configured_webappid_matches_and_misses_across_transactions() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecWebAppId fruit-orchard\n\
             SecRule WEBAPPID \"@streq fruit-orchard\" \"id:901,phase:1,deny,status:403\"\n\
             SecRule WEBAPPID \"@streq other\" \"id:902,phase:1,deny,status:404\"",
        )
        .unwrap();
    assert_eq!(rules.web_app_id(), "fruit-orchard");
    for _ in 0..3 {
        assert_eq!(
            outcome(&rules),
            Outcome::Deny {
                rule_id: 901,
                status: 403
            }
        );
    }

    let miss = Engine
        .load("SecRuleEngine On\nSecWebAppId fruit-orchard\nSecRule WEBAPPID \"@streq other\" \"id:903,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(outcome(&miss), Outcome::Continue);
}

#[test]
fn omitted_webappid_matches_empty_and_rejects_invalid_values() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule WEBAPPID \"@streq \" \"id:904,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(rules.web_app_id(), "");
    assert_eq!(
        outcome(&rules),
        Outcome::Deny {
            rule_id: 904,
            status: 403
        }
    );

    let miss = Engine
        .load("SecRuleEngine On\nSecRule WEBAPPID \"@streq nonempty\" \"id:905,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(outcome(&miss), Outcome::Continue);
    assert!(Engine.load("SecWebAppId \"quoted\"").is_err());
    assert!(Engine.load("SecWebAppId").is_err());
}

#[test]
fn repeated_webappid_uses_last_declaration_for_match_and_miss() {
    let rules = Engine
        .load(
            "SecWebAppId apple\nSecWebAppId pear\n\
             SecRule WEBAPPID \"@streq pear\" \"id:906,phase:1,deny,status:403\"",
        )
        .unwrap();
    assert_eq!(rules.web_app_id(), "pear");
    assert_eq!(
        outcome(&rules),
        Outcome::Deny {
            rule_id: 906,
            status: 403
        }
    );

    let miss = Engine
        .load(
            "SecWebAppId apple\nSecWebAppId pear\n\
             SecRule WEBAPPID \"@streq apple\" \"id:907,phase:1,deny,status:403\"",
        )
        .unwrap();
    assert_eq!(miss.web_app_id(), "pear");
    assert_eq!(outcome(&miss), Outcome::Continue);
}
