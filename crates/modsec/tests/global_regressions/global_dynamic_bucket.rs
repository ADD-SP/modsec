use modsec::{Engine, Outcome, Request};

#[test]
fn same_action_tx_label_is_used_by_global_binding_in_either_order() {
    use modsec::collections::GlobalCollection;

    for (id, actions) in [
        (931401, "initcol:global=%{TX.bucket},setvar:TX.bucket=pear"),
        (931411, "setvar:TX.bucket=pear,initcol:global=%{TX.bucket}"),
    ] {
        let globals = GlobalCollection::new();
        let host = globals.bind();
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:{id},phase:1,setvar:TX.bucket=apple,pass,nolog\"\nSecAction \"id:{},phase:1,{actions},pass,nolog\"\nSecAction \"id:{},phase:1,setvar:GLOBAL.fruit=pear,pass,nolog\"\nSecRule GLOBAL.fruit \"@streq pear\" \"id:{},phase:1,pass,nolog\"\n",
            id + 1,
            id + 2,
            id + 3,
        );
        let rules = Engine.load(&source).unwrap().with_global_state(&globals);
        let mut first = rules.transaction(Request::new("GET"));
        assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            host.get_for("pear", "fruit").unwrap(),
            Some(b"pear".to_vec())
        );
        assert_eq!(host.get_for("apple", "fruit").unwrap(), None);
        let mut second = rules.transaction(Request::new("GET"));
        assert_eq!(second.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            host.get_for("pear", "fruit").unwrap(),
            Some(b"pear".to_vec())
        );
    }
}

#[test]
fn tx_label_selects_global_bucket_across_transactions_and_switches() {
    use modsec::collections::GlobalCollection;
    let globals = GlobalCollection::new();
    let host = globals.bind();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:931001,phase:1,setvar:TX.bucket=apple,pass,nolog\"\n",
        "SecAction \"id:931002,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:931003,phase:1,setvar:GLOBAL.label=red,pass,nolog\"\n",
        "SecRule GLOBAL.label \"@streq red\" \"id:931004,phase:1,deny,status:441,nolog\"\n",
    )).unwrap().with_global_state(&globals);

    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(
        writer.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 441,
            rule_id: 931004
        }
    );
    let mut reader = rules.transaction(Request::new("GET"));
    assert_eq!(
        reader.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 441,
            rule_id: 931004
        }
    );

    host.set_for("pear", "label", b"red".to_vec()).unwrap();
    let pear_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:931011,phase:1,setvar:TX.bucket=pear,pass,nolog\"\n",
            "SecAction \"id:931012,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n",
            "SecRule GLOBAL.label \"@streq red\" \"id:931013,phase:1,deny,status:442,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&globals);
    let mut pear = pear_rules.transaction(Request::new("GET"));
    assert_eq!(
        pear.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 442,
            rule_id: 931013
        }
    );

    let literal = Engine.load("SecRuleEngine On\nSecAction \"id:931020,phase:1,initcol:global=literal-%{TX.bucket},pass,nolog\"\n").unwrap();
    let mut literal_tx = literal.transaction(Request::new("GET"));
    assert_eq!(
        literal_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn missing_dynamic_bucket_does_not_bind_and_empty_literal_is_a_load_error() {
    let missing = Engine.load("SecRuleEngine On\nSecAction \"id:931030,phase:1,initcol:global=%{TX.absent},pass,nolog\"\n").unwrap();
    let mut tx = missing.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:931031,phase:1,initcol:global=,pass,nolog\"\n")
            .is_err()
    );
}

#[test]
fn dynamic_global_bucket_switch_back_and_unset_preserve_sibling_namespaces() {
    use modsec::collections::GlobalCollection;

    let globals = GlobalCollection::new();
    let host = globals.bind();
    host.set_for("pear", "label", b"pear-value".to_vec())
        .unwrap();
    host.set_for("plum", "label", b"plum-value".to_vec())
        .unwrap();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:931101,phase:1,setvar:TX.bucket=apple,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:931102,phase:1,setvar:TX.bucket=pear,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:931103,phase:1,setvar:TX.bucket=apple,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:931109,phase:1,setvar:TX.bucket=apple,pass,nolog\"\n",
        "SecAction \"id:931104,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:931105,phase:1,setvar:GLOBAL.label=apple-value,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:931106,phase:1,setvar:!GLOBAL.label,pass,nolog\"\n",
        "SecRule GLOBAL.label \"@streq apple-value\" \"id:931107,phase:1,deny,status:443,nolog\"\n",
        "SecRule GLOBAL.label \"@streq pear-value\" \"id:931108,phase:1,deny,status:444,nolog\"\n",
    )).unwrap().with_global_state(&globals);

    let run = |method| {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap()
    };
    assert_eq!(
        run("POST"),
        Outcome::Deny {
            status: 443,
            rule_id: 931107
        }
    );
    assert_eq!(
        run("PUT"),
        Outcome::Deny {
            status: 444,
            rule_id: 931108
        }
    );
    assert_eq!(
        run("PATCH"),
        Outcome::Deny {
            status: 443,
            rule_id: 931107
        }
    );
    // Removal is scoped to apple; the sibling pear label remains readable.
    assert_eq!(run("DELETE"), Outcome::Continue);
    assert_eq!(host.get_for("apple", "label").unwrap(), None);
    assert_eq!(
        host.get_for("pear", "label").unwrap(),
        Some(b"pear-value".to_vec())
    );
    assert_eq!(
        host.get_for("plum", "label").unwrap(),
        Some(b"plum-value".to_vec())
    );
}

#[test]
fn missing_macro_selects_empty_namespace_and_empty_literal_has_typed_load_error() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecAction \"id:931201,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n"
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    // An absent/empty expansion is a no-op, not a literal macro namespace.
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:931202,phase:1,initcol:global=,pass,nolog\"\n")
            .is_err()
    );
}

#[test]
fn absent_label_selects_the_measured_empty_global_namespace() {
    use modsec::collections::GlobalCollection;

    let globals = GlobalCollection::new();
    let host = globals.bind();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:931301,phase:1,setvar:TX.bucket=orchard,pass,nolog\"\n",
            "SecAction \"id:931302,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:931303,phase:1,setvar:GLOBAL.fruit=apple,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:931304,phase:1,setvar:GLOBAL.fruit=plum,pass,nolog\"\n",
            "SecRule GLOBAL.fruit \"@streq plum\" \"id:931305,phase:1,deny,status:445,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&globals);

    let run = |method| {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap()
    };
    assert_eq!(run("POST"), Outcome::Continue);
    assert_eq!(
        run("PUT"),
        Outcome::Deny {
            status: 445,
            rule_id: 931305
        }
    );
    assert_eq!(
        run("GET"),
        Outcome::Deny {
            status: 445,
            rule_id: 931305
        }
    );
    assert_eq!(
        run("HEAD"),
        Outcome::Deny {
            status: 445,
            rule_id: 931305
        }
    );
    assert_eq!(host.get_for("", "fruit").unwrap(), Some(b"plum".to_vec()));
    assert_eq!(
        host.get_for("orchard", "fruit").unwrap(),
        Some(b"apple".to_vec())
    );
}

#[test]
fn native_measured_shared_rule_files_match_fruit_readback_sequences() {
    use modsec::collections::GlobalCollection;

    let cases = [
        (
            include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/sequence.conf"),
            include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/methods.txt"),
            [
                "", "", "apple", "apple", "", "pear", "pear", "apple", "", "", "pear", "", "", "",
                "pear", "",
            ]
            .as_slice(),
        ),
        (
            include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/empty-sequence.conf"),
            include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/empty-methods.txt"),
            ["apple", "plum", "plum", "plum", "plum", "apple"].as_slice(),
        ),
        (
            include_str!(
                "../../../../verification/gaps/T-1542-GLOBAL-SELECT/literal-sequence.conf"
            ),
            include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/literal-methods.txt"),
            [
                "apple", "apple", "peach", "peach", "peach", "apricot", "apricot", "peach", "",
            ]
            .as_slice(),
        ),
    ];
    for (source, methods, expected) in cases {
        let globals = GlobalCollection::new();
        let rules = Engine.load(source).unwrap().with_global_state(&globals);
        let mut observed = Vec::new();
        for method in methods.lines() {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let msg = tx.messages().iter().find(|m| m.rule_id == 934011).unwrap();
            observed.push(
                msg.message
                    .as_deref()
                    .unwrap()
                    .strip_prefix("seen:[")
                    .unwrap()
                    .strip_suffix(']')
                    .unwrap()
                    .to_owned(),
            );
        }
        assert_eq!(
            observed.iter().map(String::as_str).collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn native_measured_malformed_controls_reject_but_missing_macro_is_valid() {
    for source in [
        include_str!(
            "../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/empty-declaration.conf"
        ),
        include_str!(
            "../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/omitted-equals.conf"
        ),
        include_str!(
            "../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/unterminated-macro.conf"
        ),
        include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/empty-macro.conf"),
        include_str!(
            "../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/missing-rhs-name.conf"
        ),
        include_str!(
            "../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/initial-empty-assignment.conf"
        ),
    ] {
        assert!(
            Engine.load(source).is_err(),
            "unexpectedly accepted: {source}"
        );
    }

    let accepted = Engine
        .load(include_str!(
            "../../../../verification/gaps/T-1542-GLOBAL-SELECT/native/unsupported-macro.conf"
        ))
        .unwrap();
    for method in
        include_str!("../../../../verification/gaps/T-1542-GLOBAL-SELECT/methods.txt").lines()
    {
        let mut tx = accepted.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
}

// Integration design control: round-local records and rule-final binding commit
// are different scheduling boundaries. This is not a native equivalence claim.
#[test]
fn named_count_rounds_keep_records_local_and_commit_global_label_after_actions() {
    use modsec::collections::GlobalCollection;
    for actions in [
        "initcol:global=fruit-%{TX.round},setvar:TX.round=+1",
        "setvar:TX.round=+1,initcol:global=fruit-%{TX.round}",
    ] {
        let globals = GlobalCollection::new();
        let host = globals.bind();
        let source = format!(
            "SecRuleEngine On\n\
             SecAction \"id:939001,phase:1,pass,nolog,initcol:global=apple,setvar:TX.round=0\"\n\
             SecRule &ARGS_GET:guava \"@contains 3\" \"id:939002,phase:1,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:round,logdata:%{{TX.round}},{actions},setvar:GLOBAL.fruit=pear\"\n\
             SecAction \"id:939003,phase:1,pass,nolog,setvar:GLOBAL.fruit=plum\"\n"
        );
        let rules = Engine.load(&source).unwrap().with_global_state(&globals);
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::with_uri(
                b"GET",
                b"/basket?guava=green&guava=gold&guava=pink",
            ));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("tx.round").unwrap(), Some(&b"3"[..]));
            assert_eq!(
                tx.messages()
                    .iter()
                    .map(|m| m.logdata.as_deref())
                    .collect::<Vec<_>>(),
                [Some("1"), Some("2"), Some("3")]
            );
            assert_eq!(
                host.get_for("apple", "fruit").unwrap(),
                Some(b"pear".to_vec())
            );
            assert_eq!(
                host.get_for("fruit-3", "fruit").unwrap(),
                Some(b"plum".to_vec())
            );
            for absent in ["fruit-0", "fruit-1", "fruit-2"] {
                assert_eq!(host.get_for(absent, "fruit").unwrap(), None);
            }
        }
    }
}
