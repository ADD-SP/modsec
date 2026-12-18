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

#[test]
fn ordinary_mixed_multiple_query_selectors_follow_each_selector_order() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:227940,phase:1,pass,nolog,setvar:tx.n=0\"\n",
        "SecRule ARGS_GET:basket|REQUEST_METHOD|ARGS_GET:extra \"@rx ^(Guava|Lychee)$\" \"id:227941,phase:1,pass,log,capture,t:none,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n};cap=%{tx.1}'\"\n",
        "SecAction \"id:227942,phase:2,pass,log,msg:later,logdata:'n=%{tx.n}'\"\n",
    )).unwrap();

    for (uri, expected_n, expected_name, expected_value, expected_capture) in [
        (
            "/orchard?basket=Lychee",
            "2",
            "REQUEST_METHOD",
            "Guava",
            "Guava",
        ),
        (
            "/orchard?basket=Lychee&extra=Guava",
            "3",
            "ARGS_GET:extra",
            "Guava",
            "Guava",
        ),
        (
            "/orchard?extra=Guava&basket=Lychee",
            "3",
            "ARGS_GET:extra",
            "Guava",
            "Guava",
        ),
        (
            "/orchard?basket=Stone&extra=Guava",
            "2",
            "ARGS_GET:extra",
            "Guava",
            "Guava",
        ),
        (
            "/orchard?basket=Stone",
            "1",
            "REQUEST_METHOD",
            "Guava",
            "Guava",
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"Guava", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("tx.n").unwrap(), Some(expected_n.as_bytes()));
        assert_eq!(
            tx.tx_get("TX.1").unwrap(),
            Some(expected_capture.as_bytes())
        );
        let messages = tx.messages();
        let fruit = messages
            .iter()
            .filter(|m| m.rule_id == 227941)
            .collect::<Vec<_>>();
        assert_eq!(fruit.len(), 1);
        assert_eq!(
            fruit[0].message.as_deref(),
            Some(format!("fruit={expected_value};name={expected_name}").as_str())
        );
        assert_eq!(
            fruit[0].logdata.as_deref(),
            Some(format!("n={expected_n};cap={expected_capture}").as_str())
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 227941).count(),
            1
        );
        assert_eq!(
            tx.messages().last().and_then(|m| m.logdata.as_deref()),
            Some(format!("n={expected_n}").as_str())
        );
    }
}

#[test]
fn ordinary_query_method_replay_coexists_with_get_name_patterns() {
    // Keep the integrated mainline name-pattern candidate path and the PR's
    // multi-selector method/query replay live in one ruleset. Neither rule may
    // consume, reorder, or retain the other's candidate context.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:227960,phase:1,pass,nolog,setvar:tx.n=0,setvar:tx.names=0\"\n",
        "SecRule ARGS_GET:basket|REQUEST_METHOD|ARGS_GET:extra \"@rx ^(Guava|Lychee)$\" \"id:227961,phase:1,pass,log,capture,t:none,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n};cap=%{tx.1}'\"\n",
        "SecRule ARGS_GET_NAMES:/^basket$/ \"@streq basket\" \"id:227962,phase:1,pass,log,setvar:tx.names=+1,msg:'name=%{MATCHED_VAR};selector=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n};names=%{tx.names}'\"\n",
        "SecAction \"id:227963,phase:2,pass,log,msg:later,logdata:'n=%{tx.n};names=%{tx.names}'\"\n",
    )).unwrap();

    let mut tx = rules.transaction(Request::with_uri(
        b"Guava",
        b"/orchard?basket=Lychee&extra=Guava&basket=Stone",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.tx_get("TX.names").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Guava".as_slice()));
    let messages = tx.messages();
    let mixed = messages.iter().find(|m| m.rule_id == 227961).unwrap();
    assert_eq!(
        mixed.message.as_deref(),
        Some("fruit=Guava;name=ARGS_GET:extra")
    );
    assert_eq!(mixed.logdata.as_deref(), Some("n=3;cap=Guava"));
    let names = messages.iter().find(|m| m.rule_id == 227962).unwrap();
    assert_eq!(
        names.message.as_deref(),
        Some("name=basket;selector=ARGS_GET_NAMES:basket")
    );
    assert_eq!(names.logdata.as_deref(), Some("n=3;names=2"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().last().and_then(|m| m.logdata.as_deref()),
        Some("n=3;names=2")
    );
}

#[test]
fn ordinary_post_and_method_replay_effects_in_phase_two() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecAction \"id:227950,phase:1,pass,nolog,setvar:tx.n=0\"\n",
        "SecRule ARGS_POST:basket|REQUEST_METHOD \"@rx ^(Guava|Lychee)$\" \"id:227951,phase:2,pass,log,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n}'\"\n",
        "SecAction \"id:227952,phase:2,pass,log,msg:later,logdata:'n=%{tx.n}'\"\n",
    )).unwrap();

    for (method, body, expected_n, expected_name, expected_value) in [
        (
            "POST",
            b"basket=Guava&basket=Lychee".as_slice(),
            "2",
            "ARGS_POST:basket",
            "Guava",
        ),
        (
            "Guava",
            b"basket=Guava&basket=Lychee".as_slice(),
            "3",
            "REQUEST_METHOD",
            "Guava",
        ),
        ("POST", b"basket=Stone".as_slice(), "0", "", ""),
        (
            "POST",
            b"basket=Guava&basket=Lychee".as_slice(),
            "2",
            "ARGS_POST:basket",
            "Guava",
        ),
        (
            "Guava",
            b"basket=Stone".as_slice(),
            "1",
            "REQUEST_METHOD",
            "Guava",
        ),
    ] {
        let request = Request::with_uri(method.as_bytes(), b"/orchard")
            .with_request_body(body)
            .with_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            }]);
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("tx.n").unwrap().unwrap_or_default(),
            expected_n.as_bytes()
        );
        let fruit = tx
            .messages()
            .iter()
            .filter(|m| m.rule_id == 227951)
            .collect::<Vec<_>>();
        assert_eq!(fruit.len(), usize::from(expected_n != "0"));
        if let Some(message) = fruit.first() {
            assert_eq!(
                message.message.as_deref(),
                Some(format!("fruit={expected_value};name={expected_name}").as_str())
            );
            assert_eq!(
                message.logdata.as_deref(),
                Some(format!("n={expected_n}").as_str())
            );
        }
        assert_eq!(
            tx.messages().last().and_then(|m| m.logdata.as_deref()),
            Some(format!("n={expected_n}").as_str())
        );
    }
}

mod public_1090_multiple_selector_examples {
    use modsec::{Engine, Header, Outcome, Request};

    #[test]
    fn exact_public_get_missing_and_present_third_key() {
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:227940,phase:1,pass,nolog,setvar:tx.n=0\"\n",
                "SecRule ARGS_GET:basket|REQUEST_METHOD|ARGS_GET:extra \"@rx ^(Guava|Lychee)$\" \"id:227941,phase:1,pass,log,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n}'\"\n",
            ))
            .unwrap();

        for (uri, expected_n, expected_message) in [
            (
                b"/orchard?basket=Lychee".as_slice(),
                "2",
                "fruit=Guava;name=REQUEST_METHOD",
            ),
            (
                b"/orchard?basket=Lychee&extra=Guava".as_slice(),
                "3",
                "fruit=Guava;name=ARGS_GET:extra",
            ),
            (
                b"/orchard?basket=Stone".as_slice(),
                "1",
                "fruit=Guava;name=REQUEST_METHOD",
            ),
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"Guava", uri));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("TX.n").unwrap(), Some(expected_n.as_bytes()));
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.messages()[0].message.as_deref(), Some(expected_message));
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(format!("n={expected_n}").as_str())
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.tx_get("TX.n").unwrap(), Some(expected_n.as_bytes()));
        }
    }

    #[test]
    fn exact_public_post_multiple_occurrence_effects_and_later_readback() {
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\nSecRequestBodyAccess On\n",
                "SecAction \"id:227940,phase:1,pass,nolog,setvar:tx.n=0\"\n",
                "SecRule ARGS_POST:basket|REQUEST_METHOD \"@rx ^(Guava|Lychee)$\" \"id:227941,phase:2,pass,log,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n}'\"\n",
                "SecAction \"id:227942,phase:3,pass,log,msg:later,logdata:'n=%{tx.n}'\"\n",
            ))
            .unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/orchard")
                .with_headers(&headers)
                .with_request_body(b"basket=Guava&basket=Lychee"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.n").unwrap(), Some(&b"2"[..]));
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some("fruit=Guava;name=ARGS_POST:basket")
        );
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("n=2"));
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(tx.messages()[1].logdata.as_deref(), Some("n=2"));
    }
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
fn ordinary_query_method_replay_coexists_with_slash_query_name_selector() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET_NAMES:/^fruit$/ \"@rx ^fruit$\" \"id:322,phase:1,pass,log,msg:name,logdata:'name=%{MATCHED_VAR};selector=%{MATCHED_VAR_NAME}',setvar:TX.names=+1\"\n",
        "SecRule ARGS_GET:fruit|REQUEST_METHOD \"@streq Pear\" \"id:323,phase:1,pass,log,msg:value,logdata:'value=%{MATCHED_VAR};selector=%{MATCHED_VAR_NAME}',setvar:TX.values=+1\"\n",
    ))
    .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"Pear", b"/fruit?fruit=Pear&fruit=Pear"));

    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.names").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.values").unwrap(), Some(b"3".as_slice()));
    let messages = tx.messages();
    assert_eq!(
        messages
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        vec![322, 323]
    );
    assert_eq!(
        messages[0].logdata.as_deref(),
        Some("name=fruit;selector=ARGS_GET_NAMES:fruit")
    );
    assert_eq!(
        messages[1].logdata.as_deref(),
        Some("value=Pear;selector=REQUEST_METHOD")
    );
}

#[test]
fn ordinary_query_method_replay_preserves_chain_starter_effects() {
    // Compose the integrated chain-starter path with the ordinary mixed
    // keyed-query/method replay path in the same transaction and ruleset.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:227970,phase:1,pass,chain,setvar:tx.chain=started\"\n",
        "SecRule ARGS_GET:gate \"@streq ripe\" \"setvar:tx.child=matched\"\n",
        "SecRule ARGS_GET:fruit|REQUEST_METHOD|ARGS_GET:extra \"@rx ^(Pear|Plum)$\" \"id:227971,phase:1,pass,log,capture,t:none,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n};cap=%{tx.1}',setvar:tx.n=+1\"\n",
        "SecAction \"id:227972,phase:2,pass,log,msg:later,logdata:'chain=%{tx.chain};child=%{tx.child};n=%{tx.n};cap=%{tx.1}'\"\n",
    )).unwrap();

    let mut tx = rules.transaction(Request::with_uri(
        b"POST",
        b"/orchard?gate=ripe&fruit=Pear&extra=Plum",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.chain").unwrap(), Some(b"started".as_slice()));
    assert_eq!(tx.tx_get("TX.child").unwrap(), Some(b"matched".as_slice()));
    assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Plum".as_slice()));
    let messages: Vec<_> = tx
        .messages()
        .iter()
        .filter(|m| m.rule_id == 227971)
        .collect();
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0].message.as_deref(),
        Some("fruit=Plum;name=ARGS_GET:extra")
    );
    assert_eq!(messages[0].logdata.as_deref(), Some("n=2;cap=Plum"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().last().and_then(|m| m.logdata.as_deref()),
        Some("chain=started;child=matched;n=2;cap=Plum")
    );
}

#[test]
fn mixed_query_replay_composes_with_early_chain_and_whole_rule_rounds() {
    // Exercise the scheduler on both sides of its suspend/resume boundary.
    // Every property has its own assertion: equal final counts cannot hide
    // duplicated messages, reordered captures, or lost chain effects.
    let source = format!(
        "{}\n{}",
        include_str!("query_candidate_effects/starter_multimatch.conf"),
        r#"SecAction "id:227980,phase:1,pass,nolog,setvar:TX.mixed=0,setvar:TX.trace=seed"
SecRule ARGS_GET:fruit|REQUEST_METHOD|ARGS_GET:extra|ARGS_GET:absent "@rx ^(GET|Pear|Plum)$" "id:227981,phase:1,pass,log,capture,t:none,msg:'mixed=%{MATCHED_VAR_NAME}',logdata:'n=%{TX.mixed};trace=%{TX.trace};capture=%{TX.1}',setvar:TX.mixed=+1,setvar:'TX.trace=%{TX.trace}-%{TX.1}'"
SecRule REQUEST_METHOD "@rx ^(GET|get)$" "id:227982,phase:1,pass,log,multiMatch,t:none,t:lowercase,t:uppercase,msg:round,logdata:'n=%{TX.rounds}',setvar:TX.rounds=+1"
SecAction "id:227983,phase:2,pass,log,msg:readback,logdata:'chain=%{TX.n};child=%{TX.child};mixed=%{TX.mixed};trace=%{TX.trace};rounds=%{TX.rounds};capture=%{TX.1}'"
"#
    );
    let rules = Engine.load(&source).unwrap();
    for (gate, child_gate_matches) in [("open", true), ("closed", false)] {
        let uri = format!("/basket?harvest=Guava&gate={gate}&fruit=Pear&fruit=Plum&extra=Pear");
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.n").unwrap(), Some(b"2".as_slice()));
        assert_eq!(tx.tx_get("TX.child").unwrap(), Some(b"1".as_slice()));
        assert_eq!(tx.tx_get("TX.mixed").unwrap(), Some(b"4".as_slice()));
        assert_eq!(
            tx.tx_get("TX.trace").unwrap(),
            Some(b"seed-Plum-Pear-GET-Pear".as_slice())
        );
        assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Pear".as_slice()));
        assert_eq!(tx.tx_get("TX.rounds").unwrap(), Some(b"3".as_slice()));
        let parents: Vec<_> = tx
            .messages()
            .iter()
            .filter(|m| m.rule_id == 213501)
            .collect();
        assert_eq!(parents.len(), 2);
        assert_eq!(
            parents[0].logdata.as_deref(),
            Some("n1;child0;capture=Guava;path=seed>Guava;pairs=start[seed/Guava]")
        );
        assert_eq!(
            parents[1].logdata.as_deref(),
            Some(
                "n2;child0;capture=guava;path=seed>Guava>guava;pairs=start[seed/Guava][seed>Guava/guava]"
            )
        );
        assert_eq!(
            tx.messages().iter().any(|m| m.rule_id == 213516),
            child_gate_matches
        );
        let mixed: Vec<_> = tx
            .messages()
            .iter()
            .filter(|m| m.rule_id == 227981)
            .collect();
        assert_eq!(mixed.len(), 1);
        assert_eq!(mixed[0].message.as_deref(), Some("mixed=ARGS_GET:extra"));
        assert_eq!(
            mixed[0].logdata.as_deref(),
            Some("n=4;trace=seed-Plum-Pear-GET-Pear;capture=Pear")
        );
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| m.rule_id == 227982)
                .map(|m| m.logdata.as_deref())
                .collect::<Vec<_>>(),
            vec![Some("n=1"), Some("n=2"), Some("n=3")]
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .find(|m| m.rule_id == 227983)
                .unwrap()
                .logdata
                .as_deref(),
            Some("chain=2;child=1;mixed=4;trace=seed-Plum-Pear-GET-Pear;rounds=3;capture=Pear")
        );
    }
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

#[test]
fn safe_collection_order_composes_with_mixed_replay_and_later_tx_reads() {
    // Shared physical rules with the fresh unmodified-v3.0.17 public client.
    // This is finite ordinary pass/log QA, not a native safety test.
    let rules = Engine
        .load(include_str!(
            "../../../../verification/ordinary-selector-a2/rules.conf"
        ))
        .unwrap();
    let headers = [
        modsec::Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        },
        modsec::Header {
            name: b"Orchard",
            value: b"Pear",
        },
        modsec::Header {
            name: b"Basket",
            value: b"Plum",
        },
        modsec::Header {
            name: b"Orchard",
            value: b"Plum",
        },
    ];
    for (index, method, uri, body, header_count, expected) in [
        (
            0,
            b"Pear".as_slice(),
            b"/basket?fruit=Pear&fruit=Plum&extra=Plum".as_slice(),
            b"fruit=Pear&fruit=Plum".as_slice(),
            4,
            vec![
                (
                    228301,
                    "headers",
                    "value=Basket;name=REQUEST_HEADERS_NAMES:Basket;capture=",
                ),
                (
                    228302,
                    "mixed",
                    "n=4;path=/Plum/Pear/Pear/Plum;name=ARGS_GET:extra;cap=Plum",
                ),
                (
                    228303,
                    "whole",
                    "value=/Plum/Pear/Pear/Plum;name=TX:path;n=4",
                ),
                (228304, "form", "n=3;name=REQUEST_METHOD;cap=Pear"),
                (
                    228305,
                    "later",
                    "headers=3;n=4;path=/Plum/Pear/Pear/Plum;form=3;cap=Pear",
                ),
            ],
        ),
        (
            1,
            b"POST".as_slice(),
            b"/basket?fruit=Stone&extra=".as_slice(),
            b"fruit=Stone".as_slice(),
            4,
            vec![
                (
                    228301,
                    "headers",
                    "value=Basket;name=REQUEST_HEADERS_NAMES:Basket;capture=",
                ),
                (228305, "later", "headers=3;n=;path=;form=;cap="),
            ],
        ),
        (
            2,
            b"POST".as_slice(),
            b"/basket".as_slice(),
            b"".as_slice(),
            1,
            vec![(228305, "later", "headers=;n=;path=;form=;cap=")],
        ),
    ] {
        let request = Request::with_uri(method, uri)
            .with_headers(&headers[..header_count])
            .with_request_body(body);
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let actual: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| {
                (
                    m.rule_id,
                    m.message.as_deref().unwrap_or_default(),
                    m.logdata.as_deref().unwrap_or_default(),
                )
            })
            .collect();
        for (id, message, data) in &actual {
            println!("SEM {index}|{id}|{message}|{data}");
        }
        assert_eq!(actual, expected, "case {index}");
        assert_eq!(
            tx.tx_get("TX.n").unwrap(),
            (index == 0).then_some(b"4".as_slice())
        );
        assert_eq!(
            tx.tx_get("TX.path").unwrap(),
            (index == 0).then_some(b"/Plum/Pear/Pear/Plum".as_slice())
        );
        assert_eq!(
            tx.tx_get("TX.form").unwrap(),
            (index == 0).then_some(b"3".as_slice())
        );
        assert_eq!(
            tx.tx_get("TX.1").unwrap(),
            match index {
                0 => Some(b"Pear".as_slice()),
                1 => None,
                _ => None,
            }
        );
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), expected.len());
    }
}

#[test]
fn header_name_capture_retains_last_native_candidate_known_gap() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/ordinary-selector-a2/header-capture.conf"
        ))
        .unwrap();
    let headers = [
        modsec::Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        },
        modsec::Header {
            name: b"Orchard",
            value: b"Pear",
        },
        modsec::Header {
            name: b"Basket",
            value: b"Plum",
        },
        modsec::Header {
            name: b"Orchard",
            value: b"Plum",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket?fruit=Stone&extra=")
            .with_headers(&headers)
            .with_request_body(b"fruit=Stone"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Basket".as_slice()));
    assert_eq!(tx.tx_get("TX.headers").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 228301);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("value=Basket;name=REQUEST_HEADERS_NAMES:Basket;capture=Basket")
    );
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Basket".as_slice()));
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[1].rule_id, 228305);
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("headers=3;n=;path=;form=;cap=Basket")
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(b"Basket".as_slice()));
    assert_eq!(tx.messages().len(), 2);
}

#[test]
fn static_id_list_composes_with_mixed_replay_without_leaking_removed_effects() {
    let source = include_str!("../../../../verification/ordinary-selector-a2/rules.conf");
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for (suffix, removed) in [
        ("", false),
        ("SecRuleRemoveById 228302 228304\n", true),
        ("SecRuleRemoveById 228302\nSecRuleRemoveById 228304\n", true),
    ] {
        let rules = Engine.load(&format!("{source}{suffix}")).unwrap();
        for _ in 0..2 {
            let mut tx = rules.transaction(
                Request::with_uri(b"Pear", b"/basket?fruit=Pear&fruit=Plum&extra=Plum")
                    .with_headers(&headers)
                    .with_request_body(b"fruit=Pear&fruit=Plum"),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("TX.n").unwrap(),
                (!removed).then_some(b"4".as_slice())
            );
            assert_eq!(
                tx.tx_get("TX.form").unwrap(),
                (!removed).then_some(b"3".as_slice())
            );
            assert_eq!(
                tx.tx_get("TX.path").unwrap(),
                (!removed).then_some(b"/Plum/Pear/Pear/Plum".as_slice())
            );
            assert_eq!(
                tx.tx_get("TX.1").unwrap(),
                (!removed).then_some(b"Pear".as_slice())
            );
            let expected_ids = if removed {
                vec![228305]
            } else {
                vec![228302, 228303, 228304, 228305]
            };
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                expected_ids
            );
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some(if removed {
                    "headers=;n=;path=;form=;cap="
                } else {
                    "headers=;n=4;path=/Plum/Pear/Pear/Plum;form=3;cap=Pear"
                })
            );
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                expected_ids
            );
        }
    }
}

#[test]
fn multimatch_setenv_runs_for_each_successful_round_and_later_reads_local_overlay() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:fruit \"@rx ^(Pear|Plum)$\" \"id:3178,phase:1,pass,multiMatch,t:none,setvar:TX.round=%{MATCHED_VAR},setenv:PROTO_ROUND=%{ENV.PROTO_ROUND}-%{MATCHED_VAR}\"\n",
        "SecRule ENV:PROTO_ROUND \"@contains Plum\" \"id:3179,phase:1,pass,setvar:TX.read=%{ENV.PROTO_ROUND}\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=Pear&fruit=Plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("round").unwrap(), Some(&b"Pear"[..]));
    let value = tx
        .tx_get("read")
        .unwrap()
        .expect("later rule reads overlay");
    assert!(
        value.windows(4).any(|part| part == b"Pear")
            && value.windows(4).any(|part| part == b"Plum")
    );
    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/?fruit=Apple"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("read").unwrap(), None);
}
