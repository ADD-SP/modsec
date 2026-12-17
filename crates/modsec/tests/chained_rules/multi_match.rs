use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_named_query_and_method_replay_successes_in_selector_order() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:fruit|REQUEST_METHOD \"@rx ^(Pear|Plum)$\" \"id:301,phase:1,pass,log,capture,t:none,msg:fruit,logdata:'n=%{TX.n};path=%{TX.path};cap=%{TX.1}',setvar:TX.n=+1,setvar:TX.path=%{TX.path}/%{MATCHED_VAR}\"\n",
        "SecRule TX:n \"@streq 3\" \"id:302,phase:1,pass,setvar:TX.witness=yes\"\n",
        "SecRule TX:path \"@streq /Plum/Pear/Plum\" \"id:306,phase:3,pass,log,msg:later,logdata:'path=%{TX.path};capture=%{TX.1}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"Plum", b"/fruit?fruit=Pear&fruit=Plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.tx_get("TX.path").unwrap(), Some(&b"/Plum/Pear/Plum"[..]));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(&b"Plum"[..]));
    assert_eq!(tx.tx_get("TX.witness").unwrap(), Some(&b"yes"[..]));
    let messages = tx.messages();
    assert_eq!(
        messages
            .iter()
            .filter(|message| message.rule_id == 301)
            .count(),
        1
    );
    assert!(messages.iter().any(|message| message.rule_id == 301
        && message.logdata.as_deref() == Some("n=3;path=/Plum/Pear/Plum;cap=Plum")));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    let ids = messages
        .iter()
        .map(|message| message.rule_id)
        .collect::<Vec<_>>();
    assert_eq!(ids, vec![301, 302, 306]);
    assert_eq!(
        messages[2].logdata.as_deref(),
        Some("path=/Plum/Pear/Plum;capture=Plum")
    );
}

#[test]
fn ordinary_mixed_query_method_without_capture_keeps_single_retained_message() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD|ARGS_GET:fruit \"@streq Plum\" \"id:303,phase:1,pass,log,msg:fruit,logdata:'n=%{TX.n}',setvar:TX.n=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"Plum", b"/fruit?fruit=Pear&fruit=Plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(&b"2"[..]));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|message| message.rule_id == 303)
            .count(),
        1
    );
}

#[test]
fn ordinary_mixed_query_method_reversed_order_and_misses_are_isolated() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD|ARGS_GET:fruit \"@streq Plum\" \"id:304,phase:1,pass,log,msg:fruit,logdata:'n=%{TX.n}',setvar:TX.n=+1\"\n",
        "SecRule TX:n \"@streq 2\" \"id:305,phase:1,pass,setvar:TX.witness=yes\"\n",
    )).unwrap();
    let mut positive =
        rules.transaction(Request::with_uri(b"Plum", b"/fruit?fruit=Pear&fruit=Plum"));
    assert_eq!(
        positive.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(positive.tx_get("TX.n").unwrap(), Some(&b"2"[..]));
    assert_eq!(positive.tx_get("TX.witness").unwrap(), Some(&b"yes"[..]));
    assert_eq!(
        positive
            .messages()
            .iter()
            .filter(|m| m.rule_id == 304)
            .count(),
        1
    );

    let mut miss = rules.transaction(Request::with_uri(b"Mango", b"/fruit?fruit=Pear&other=Plum"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.n").unwrap(), None);
    assert_eq!(miss.tx_get("TX.witness").unwrap(), None);
    assert!(!miss.messages().iter().any(|m| m.rule_id == 304));
}

#[test]
fn ordinary_mixed_query_retained_metadata_uses_last_success_not_capture_context() {
    for (rule_id, selector, method, uri, expected, expected_name, hits) in [
        (
            225301,
            "ARGS_GET:basket|REQUEST_METHOD",
            "Salak",
            "/fruit?basket=Medlar",
            "Salak",
            "REQUEST_METHOD",
            "2",
        ),
        (
            225311,
            "REQUEST_METHOD|ARGS_GET:basket",
            "Salak",
            "/fruit?basket=Medlar",
            "Medlar",
            "ARGS_GET:basket",
            "2",
        ),
        (
            225312,
            "REQUEST_METHOD|ARGS_GET:basket",
            "Plum",
            "/orchard?basket=Pear&basket=Plum",
            "Pear",
            "ARGS_GET:basket",
            "3",
        ),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:225300,phase:1,pass,nolog,setvar:tx.n=0\"\nSecRule {selector} \"@rx ^(Medlar|Salak|Pear|Plum)$\" \"id:{rule_id},phase:1,pass,log,t:none,msg:'fruit=%{{MATCHED_VAR}};name=%{{MATCHED_VAR_NAME}}',logdata:'n=%{{tx.n}};mv=%{{MATCHED_VAR}};name=%{{MATCHED_VAR_NAME}}',setvar:tx.n=+1\"\nSecAction \"id:225302,phase:2,pass,log,msg:later,logdata:'n=%{{tx.n}}'\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.n").unwrap(), Some(hits.as_bytes()));
        let message = tx.messages().iter().find(|m| m.rule_id == rule_id).unwrap();
        assert_eq!(
            message.logdata.as_deref(),
            Some(format!("n={hits};mv={expected};name={expected_name}").as_str())
        );
        assert_eq!(
            message.message.as_deref(),
            Some(format!("fruit={expected};name={expected_name}").as_str())
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| m.rule_id == rule_id)
                .count(),
            1
        );
        assert_eq!(
            tx.messages().last().and_then(|m| m.logdata.as_deref()),
            Some(format!("n={hits}").as_str())
        );
    }
}

#[test]
fn ordinary_mixed_query_retained_match_fix_preserves_capture_value() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:225320,phase:1,pass,nolog,setvar:tx.n=0\"\n",
            "SecRule ARGS_GET:basket|REQUEST_METHOD \"@rx ^(Medlar|Salak)$\" \"id:225321,phase:1,pass,log,capture,t:none,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n};mv=%{MATCHED_VAR};cap=%{tx.1}',setvar:tx.n=+1\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"Salak", b"/fruit?basket=Medlar"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Salak".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .find(|message| message.rule_id == 225321)
            .and_then(|message| message.logdata.as_deref()),
        Some("n=2;mv=Salak;cap=Salak")
    );
    assert_eq!(
        tx.messages()
            .iter()
            .find(|message| message.rule_id == 225321)
            .and_then(|message| message.message.as_deref()),
        Some("fruit=Salak;name=REQUEST_METHOD")
    );
}

#[path = "multi_match_method_return.rs"]
mod method_return;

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
fn named_argument_count_multi_match_checks_original_and_ordered_intermediate_rounds() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            // Count input is the decimal argument count, `1`. The first
            // ordinary transformation produces `MQ==`; the second produces
            // `mq==`. The rule matches only if the ordered rounds are checked.
            "SecRule &ARGS_GET:fruit \"@streq mq==\" \"id:8,phase:1,pass,multiMatch,t:base64Encode,t:lowercase,setvar:TX.round=+1\"\n",
            "SecRule TX:round \"@streq 1\" \"id:9,phase:1,deny,status:409\"\n",
        ))
        .unwrap();

    let mut one = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
    assert_eq!(
        one.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 9
        }
    );
    assert_eq!(one.tx_get("TX.round").unwrap(), Some(&b"1"[..]));

    // No candidates means count zero. The same intermediate transform must
    // not be synthesized from a missing argument.
    let mut zero = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(zero.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(zero.tx_get("TX.round").unwrap(), None);

    let final_only = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS_GET:fruit \"@streq MQ==\" \"id:12,phase:1,deny,status:411,t:base64Encode,t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = final_only.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn named_argument_count_multi_match_retains_original_and_checks_repeated_rounds_once() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS_POST:fruit \"@streq 2\" \"id:10,phase:2,pass,multiMatch,t:lowercase,t:lowercase,t:none,t:lowercase,setvar:TX.round=+1\"\n",
            "SecRule TX:round \"@streq 1\" \"id:11,phase:2,pass,log,msg:'plum',logdata:'%{TX:round}'\"\n",
            "SecRule &ARGS_POST:fruit \"@contains 2\" \"id:12,phase:2,pass,log,msg:'apple',logdata:'pear',multiMatch,t:hexEncode,t:hexEncode,setvar:TX.repeat=+1\"\n",
            "SecRule TX:repeat \"@streq 3\" \"id:13,phase:2,deny,status:412\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            }])
            .with_request_body(b"fruit=pear&fruit=green"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 412,
            rule_id: 13
        }
    );
    assert_eq!(tx.tx_get("TX.round").unwrap(), Some(&b"1"[..]));
    assert_eq!(tx.tx_get("TX.repeat").unwrap(), Some(&b"3"[..]));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|message| message.rule_id == 12)
            .map(|message| (message.message.as_deref(), message.logdata.as_deref()))
            .collect::<Vec<_>>(),
        vec![(Some("apple"), Some("pear")); 3]
    );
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

#[test]
fn ordinary_query_success_rounds_replay_capture_actions_and_retained_records() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:fruit \"@rx ^(Pear|pear)$\" \"id:13,phase:1,pass,log,multiMatch,capture,t:none,t:lowercase,msg:fruit,logdata:'n=%{TX.n};capture=%{TX.1}',setvar:TX.n=+1\"\n",
        "SecRule TX:n \"@streq 2\" \"id:14,phase:1,pass,nolog,setvar:TX.witness=%{TX.1}\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=Pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(tx.tx_get("TX.witness").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| m.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("n=1;capture=Pear"), Some("n=2;capture=pear")]
    );
}

#[test]
fn ordinary_query_multi_match_preserves_success_multiplicity_and_controls() {
    let make_rules = |multi_match: &str, transforms: &str| {
        Engine.load(&format!(
            "SecRuleEngine On\nSecRule ARGS_GET:fruit \"@rx ^pear$\" \"id:15,phase:1,pass,log,msg:hit,logdata:%{{TX.n}},{transforms},{multi_match},setvar:TX.n=+1\"\n"
        )).unwrap()
    };
    for (transforms, mm, expected_n, logs) in [
        (
            "t:lowercase,t:lowercase",
            "multiMatch",
            Some(b"1".as_slice()),
            1,
        ),
        (
            "t:lowercase,t:uppercase",
            "multiMatch",
            Some(b"1".as_slice()),
            1,
        ),
        ("t:lowercase", "pass", Some(b"1".as_slice()), 1),
    ] {
        let rules = make_rules(mm, transforms);
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.n").unwrap(), expected_n);
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 15).count(),
            logs
        );
    }
    let repeated_rules = make_rules("multiMatch", "t:lowercase");
    let mut repeated =
        repeated_rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear&fruit=pear"));
    assert_eq!(
        repeated.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(repeated.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
    assert_eq!(
        repeated
            .messages()
            .iter()
            .filter(|m| m.rule_id == 15)
            .count(),
        2
    );

    let rules = make_rules("multiMatch", "t:none,t:uppercase");
    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/?fruit=Pear"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.n").unwrap(), None);
    assert!(miss.messages().is_empty());
}

#[test]
fn named_query_pattern_selection_combines_with_multi_match_effects() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS_GET:/^fruit_/ \"@rx ^pear$\" \"id:16,phase:1,pass,log,msg:hit,logdata:%{TX.n},multiMatch,setvar:TX.n=+1\"\n",
        )
        .unwrap();

    let mut matched = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?fruit_red=pear&fruit_green=pear&other=pear",
    ));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
    assert_eq!(matched.messages().len(), 2);
    assert_eq!(
        matched
            .messages()
            .iter()
            .map(|message| message.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("1"), Some("2")]
    );

    let mut miss = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?fruit_red=apple&fruit_green=plum&other=pear",
    ));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.n").unwrap(), None);
    assert!(miss.messages().is_empty());
}

#[test]
fn named_query_multi_match_orders_physical_occurrences_before_transform_rounds() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:harvest \"@rx ^(Lime|lime|Guava|guava)$\" \"id:29,phase:1,pass,log,multiMatch,capture,t:none,t:lowercase,msg:fruit,logdata:'%{TX.1}',setvar:TX.pair=%{TX.pair}/%{TX.1}\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?harvest=Guava&harvest=Lime"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|message| message.rule_id == 29)
            .map(|message| message.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("Lime"), Some("lime"), Some("Guava"), Some("guava")]
    );
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"guava".as_slice()));
    assert_eq!(
        tx.tx_get("TX.pair").unwrap(),
        Some(b"/Lime/lime/Guava/guava".as_slice())
    );
}

#[test]
fn named_query_multi_match_chain_starter_replays_occurrences_before_later_gate() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:fruit \"@rx ^(Mango|Kiwi)$\" \"id:290,phase:1,pass,log,multiMatch,t:none,msg:starter,logdata:'%{TX.path}',setvar:TX.path=%{TX.path}/%{MATCHED_VAR},chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:291,phase:1,t:none\"\n",
        "SecRule TX:path \"@contains /Mango\" \"id:292,phase:1,t:none\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=Mango&fruit=Kiwi"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("TX.path").unwrap(),
        Some(b"/Kiwi/Mango".as_slice())
    );
    assert_eq!(tx.messages().iter().filter(|m| m.rule_id == 290).count(), 2);
}

#[test]
fn mixed_query_method_multi_match_replays_successful_rounds() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:harvest|REQUEST_METHOD \"@rx ^(Guava|guava)$\" \"id:18,phase:1,pass,log,multiMatch,capture,t:none,t:lowercase,msg:fruit,logdata:'n=%{TX.n};capture=%{TX.1}',setvar:TX.n=+1\"\n",
        "SecRule TX:n \"@streq 2\" \"id:19,phase:1,pass,nolog,setvar:TX.witness=%{TX.1}\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?harvest=Guava"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"guava".as_slice()));
    assert_eq!(tx.tx_get("TX.witness").unwrap(), Some(b"guava".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.rule_id == 18)
            .map(|m| m.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("n=1;capture=Guava"), Some("n=2;capture=guava")]
    );
}

#[test]
fn scalar_method_multi_match_replays_distinct_successful_transformations() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@rx ^(GET|get)$\" \"id:20,phase:1,pass,log,multiMatch,capture,t:lowercase,t:uppercase,msg:method,logdata:'n=%{TX.n};capture=%{TX.1}',setvar:TX.n=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"GET".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.rule_id == 20)
            .map(|m| m.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![
            Some("n=1;capture=GET"),
            Some("n=2;capture=get"),
            Some("n=3;capture=GET"),
        ]
    );
}

#[test]
fn scalar_method_identity_multi_match_does_not_duplicate_success_effects() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@rx ^(GET)$\" \"id:21,phase:1,pass,log,multiMatch,capture,t:none,t:lowercase,msg:method,logdata:'n=%{TX.n};capture=%{TX.1}',setvar:TX.n=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"1".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.rule_id == 21)
            .map(|m| m.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("n=1;capture=GET")]
    );
}

#[test]
fn scalar_uri_multi_match_starter_commits_before_open_or_closed_gate() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/SCALAR-STARTER-MULTIMATCH-001/rules.conf"
        ))
        .unwrap();
    for (uri, count, child) in [
        ("/basket?fruit=Damson&gate=ripe", 2, 1),
        ("/basket?fruit=Damson&gate=green", 2, 0),
        ("/basket?fruit=damson&gate=ripe", 1, 1),
        ("/basket?fruit=DAMSON", 2, 0),
        ("/BASKET?fruit=Damson&gate=ripe", 1, 1),
        ("/plum?gate=ripe", 0, 0),
        ("/basket?fruit=Damson&gate=ripe", 2, 1),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let mut path = String::from("garden");
        let mut expected = Vec::new();
        for n in 1..=count {
            path.push_str(">/basket");
            expected.push((249801, "fruit".to_owned(), format!("{n}:{path}:0")));
        }
        let capture = if count == 0 { "" } else { "/basket" };
        expected.push((
            249802,
            "readback".to_owned(),
            format!("{count}:{path}:{child}:{capture}:{capture}"),
        ));
        let actual = tx
            .messages()
            .iter()
            .map(|m| {
                (
                    m.rule_id,
                    m.message.clone().unwrap_or_default(),
                    m.logdata.clone().unwrap_or_default(),
                )
            })
            .collect::<Vec<_>>();
        println!("{uri}: {actual:?}");
        assert_eq!(actual, expected, "{uri}");
        assert_eq!(tx.tx_get("n").unwrap(), Some(count.to_string().as_bytes()));
        assert_eq!(tx.tx_get("path").unwrap(), Some(path.as_bytes()));
        assert_eq!(
            tx.tx_get("child").unwrap(),
            Some(child.to_string().as_bytes())
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("path").unwrap(), Some(path.as_bytes()));
    }
}
