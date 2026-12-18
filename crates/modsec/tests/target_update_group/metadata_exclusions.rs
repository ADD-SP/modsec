use modsec::{Argument, Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn metadata_exclusions_filter_the_union_without_removing_other_candidates() {
    for (kind, selector) in [
        ("Id", "281601"),
        ("Tag", "\"orchard\""),
        ("Msg", "\"orchard\""),
    ] {
        for before in [true, false] {
            for target in ["!ARGS:apple", "!ARGS", "!ARGS:apple|!ARGS:pear"] {
                let update = format!("SecRuleUpdateTargetBy{kind} {selector} \"{target}\"\n");
                let rule = "SecRule ARGS \"@streq red\" \"id:281601,phase:1,pass,log,msg:orchard,tag:orchard,setvar:TX.hit=red\"\n";
                let config = format!(
                    "SecRuleEngine On\n{}{}{}",
                    if before { &update } else { "" },
                    rule,
                    if before { "" } else { &update }
                );
                let rules = Engine.load(&config).unwrap();
                for _ in 0..2 {
                    let mut tx = rules
                        .transaction(Request::with_uri(b"GET", b"/fruit?apple=red&pear=green"));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    assert!(tx.messages().is_empty(), "{config}");
                    assert!(tx.readback(b"TX:hit").unwrap().is_none());
                }
                if target == "!ARGS:apple" {
                    let mut tx = rules
                        .transaction(Request::with_uri(b"GET", b"/fruit?apple=green&pear=red"));
                    tx.process_request_headers().unwrap();
                    assert_eq!(tx.messages().len(), 1, "{config}");
                    assert_eq!(tx.messages()[0].rule_id, 281601);
                    assert_eq!(
                        tx.readback(b"TX:hit").unwrap().unwrap()[0].bytes.as_ref(),
                        b"red"
                    );
                }
            }
        }
    }
}

#[test]
fn metadata_exclusions_filter_added_targets_and_preserve_unrelated_metadata() {
    for kind in ["Tag", "Msg"] {
        let config = format!(
            "SecRuleEngine On\nSecRule ARGS:seed \"@streq red\" \"id:281611,phase:1,pass,log,msg:orchard,tag:orchard\"\nSecRule ARGS:apple \"@streq red\" \"id:281612,phase:1,pass,log,msg:other,tag:other\"\nSecRuleUpdateTargetBy{kind} \"orchard\" \"!ARGS:apple\"\nSecRuleUpdateTargetBy{kind} \"orchard\" \"ARGS:apple\"\n"
        );
        let rules = Engine.load(&config).unwrap();
        let args = [Argument {
            name: b"apple",
            value: b"red",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [281612]
        );
    }
}

#[test]
fn metadata_literal_header_and_cookie_exclusions_keep_scalar_targets() {
    for kind in ["Tag", "Msg"] {
        for (base, target, headers) in [
            (
                "REQUEST_HEADERS",
                "!REQUEST_HEADERS:X-Apple",
                vec![Header {
                    name: b"X-Apple",
                    value: b"red",
                }],
            ),
            (
                "REQUEST_COOKIES",
                "!REQUEST_COOKIES:apple",
                vec![Header {
                    name: b"Cookie",
                    value: b"apple=red",
                }],
            ),
        ] {
            let config = format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD|{base} \"@streq red\" \"id:281621,phase:1,pass,log,msg:orchard,tag:orchard\"\nSecRuleUpdateTargetBy{kind} \"orchard\" \"{target}\"\n"
            );
            let rules = Engine.load(&config).unwrap();
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            tx.process_request_headers().unwrap();
            assert!(tx.messages().is_empty(), "{config}");
            let mut tx = rules.transaction(Request::new("red").with_headers(&headers));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.messages().len(), 1, "{config}");
        }
    }
}

#[test]
fn metadata_exclusions_validate_unmatched_updates_and_reject_unimplemented_forms() {
    for kind in ["Tag", "Msg"] {
        let prefix = format!("SecRuleUpdateTargetBy{kind} \"orchard\" ");
        assert!(Engine.load(&format!("{prefix}\"!ARGS:apple\"\n")).is_ok());
        for target in [
            "!BOGUS:apple",
            "!ARGS:/^app/",
            "!TX:apple",
            "!&ARGS",
            "!REQUEST_METHOD",
        ] {
            assert_eq!(
                Engine
                    .load(&format!("{prefix}\"{target}\"\n"))
                    .unwrap_err()
                    .kind(),
                LoadErrorKind::Unsupported
            );
        }
        assert!(Engine.load(&format!("{prefix}\"!ARGS:\"\n")).is_err());
        assert!(
            Engine
                .load(&format!("{prefix}\"ARGS:pear|!ARGS:apple\"\n"))
                .is_err()
        );
        let config = format!(
            "SecAction \"id:281631,phase:1,pass,msg:orchard,tag:orchard\"\n{prefix}\"!ARGS:apple\"\n"
        );
        assert_eq!(
            Engine.load(&config).unwrap_err().kind(),
            LoadErrorKind::Unsupported
        );
    }
}

#[test]
fn byid_regex_exclusion_filters_other_collection_projections_but_ordinary_exclusion_does_not() {
    for family in ["ARGS_NAMES", "ARGS_GET_NAMES", "REQUEST_HEADERS"] {
        for target in ["!ARGS:/^app/", "!ARGS:/^APP/"] {
            let config = format!(
                "SecRuleEngine On\nSecRule {family} \"@streq apple\" \"id:281651,phase:1,pass,log,msg:orchard,setvar:TX.hit=red\"\nSecRuleUpdateTargetById 281651 \"{target}\"\n"
            );
            let rules = Engine.load(&config).unwrap();
            let headers = [Header {
                name: b"apple",
                value: b"apple",
            }];
            let args = [Argument {
                name: b"apple",
                value: b"red",
            }];
            let mut tx = rules.transaction(
                Request::new("GET")
                    .with_headers(&headers)
                    .with_argument_sources(Some(&args), Some(&[])),
            );
            tx.process_request_headers().unwrap();
            assert!(tx.messages().is_empty(), "{config}");
            assert!(tx.readback(b"TX:hit").unwrap().is_none());
        }
    }
    // The global exception behavior belongs only to load-time directives.
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES|!ARGS:/^app/ \"@streq apple\" \"id:281652,phase:1,pass,log,msg:orchard\"\n").unwrap();
    let args = [Argument {
        name: b"apple",
        value: b"red",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
}

#[test]
fn tag_additions_preserve_precompiled_ordinary_and_identity_exclusions() {
    for original in [
        "SecRule ARGS|!ARGS:apple \"@streq red\" \"id:281661,phase:1,pass,log,tag:orchard\"\n",
        "SecRule ARGS \"@streq red\" \"id:281661,phase:1,pass,log,tag:orchard\"\nSecRuleUpdateTargetById 281661 \"!ARGS:/^app/\"\n",
    ] {
        let config = format!(
            "SecRuleEngine On\n{original}SecRuleUpdateTargetByTag \"orchard\" \"ARGS:pear\"\n"
        );
        let rules = Engine.load(&config).unwrap();
        let args = [
            Argument {
                name: b"apple",
                value: b"red",
            },
            Argument {
                name: b"pear",
                value: b"green",
            },
        ];
        let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty(), "{config}");
    }
}

#[test]
fn original_reg_reduction_byid_regex_exclusion_on_argument_names() {
    let rules = Engine.load("SecRuleEngine On\nSecRuleUpdateTargetById 1 \"!ARGS:/xxx/\"\nSecRule ARGS_NAMES \"@contains yyy\" \"id:1,phase:2,deny,status:403\"\n").unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?xxxyyy=value"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
    }
    // Changing only the name leaves a real positive control.
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?plumyyy=value"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1
        }
    );
}
