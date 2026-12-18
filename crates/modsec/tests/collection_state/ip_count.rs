use modsec::{Engine, Outcome, Request, collections::Collection};

fn observed(source: &str) -> Vec<(u64, Option<String>)> {
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.messages()
        .iter()
        .map(|message| (message.rule_id, message.logdata.clone()))
        .collect()
}

#[test]
fn literal_counts_select_presence_not_value_length_and_preserve_metadata() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:291800,phase:1,pass,nolog,initcol:ip=orchard\"\n",
        "SecAction \"id:291801,phase:1,pass,nolog,setvar:IP.fruit=pear,setvar:IP.empty=''\"\n",
        "SecRule &IP:fruit \"@eq 1\" \"id:291802,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &ip.EMPTY \"@streq 1\" \"id:291803,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &IP:absent \"@rx ^0$\" \"id:291804,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &IP \"@eq 0\" \"id:291805,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &IP:'fruit' \"@eq 0\" \"id:291806,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    );
    assert_eq!(
        observed(source),
        vec![
            (291802, Some("IP:fruit=1".into())),
            (291803, Some("IP:EMPTY=1".into())),
            (291804, Some("IP:absent=0".into())),
            (291805, Some("IP=0".into())),
            (291806, Some("IP:'fruit'=0".into())),
        ]
    );
}

#[test]
fn counts_follow_binding_host_deletion_expiry_and_transaction_state() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,initcol:ip=orchard\"\n",
            "SecRule &IP:fruit \"@eq 0\" \"id:291801,phase:1,pass,log,msg:absent\"\n",
            "SecAction \"id:291802,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"!@eq 0\" \"id:291803,phase:1,pass,log,msg:present\"\n",
        ))
        .unwrap();
    for _ in 0..3 {
        rules
            .collections()
            .delete(Collection::Ip, "orchard:fruit")
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            vec![291801, 291803]
        );
    }
    // Host expiry follows the same exact-member store API as ordinary reads.
    rules
        .collections()
        .store(Collection::Ip, "orchard:fruit", b"pear")
        .unwrap();
    rules
        .collections()
        .set_expiry_at(Collection::Ip, "orchard:fruit", std::time::UNIX_EPOCH)
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].rule_id, 291801);
}

#[test]
fn counts_transform_decimal_subjects_capture_and_work_in_chains() {
    assert_eq!(
        observed(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"@rx ^(31)$\" \"id:291801,phase:1,pass,nolog,t:hexEncode,capture,chain\"\n",
            "SecRule TX:1 \"@streq 31\" \"setvar:TX.chained=yes\"\n",
            "SecRule TX:chained \"@streq yes\" \"id:291803,phase:1,pass,log,logdata:chain-confirmed\"\n",
            "SecRule &IP:missing \"@unconditionalMatch\" \"id:291802,phase:1,pass,log,logdata:unconditional\"\n",
        )),
        vec![
            (291803, Some("chain-confirmed".into())),
            (291802, Some("unconditional".into()))
        ]
    );
    // Capture is observable to a later ordinary rule, independently of chain logging policy.
    assert_eq!(
        observed(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"@rx ^(31)$\" \"id:291801,phase:1,pass,nolog,t:hexEncode,capture\"\n",
            "SecRule TX:1 \"@streq 31\" \"id:291802,phase:1,pass,log,logdata:captured\"\n",
        )),
        vec![(291802, Some("captured".into()))]
    );
}

#[test]
fn malformed_or_unimplemented_ip_counts_fail_explicitly() {
    for target in [
        "&IP:",
        "&IP.",
        "&IP:%{TX.key}",
        "&IP:fruit|&IP:other",
        "&IP:fruit,!IP:other",
    ] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {target} \"@eq 0\" \"id:291800,phase:1,pass\"\n"
                ))
                .is_err(),
            "{target}"
        );
    }
}

#[test]
fn regex_ip_count_matches_native_single_key_resolution() {
    let source = concat!(
        "SecAction \"id:291898,phase:1,pass,nolog,initcol:ip=orchard\"\n",
        "SecAction \"id:291897,phase:1,pass,nolog,setvar:IP.fruit=pear,setvar:IP.plum=plum\"\n",
        "SecRule &IP:/fruit/ \"@eq 1\" \"id:291899,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    );
    assert_eq!(
        observed(source).iter().map(|m| m.0).collect::<Vec<_>>(),
        vec![291899]
    );
    assert_eq!(observed(source)[0].1.as_deref(), Some("IP:regex(fruit)=1"));
}

#[test]
fn regex_ip_count_uses_native_caseless_multiline_dotall_flags() {
    let source = concat!(
        "SecAction \"id:291880,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
        "SecRule &IP:/FRUIT/ \"@eq 1\" \"id:291882,phase:1,pass,log,msg:caseless\"\n",
    );
    assert_eq!(
        observed(source).iter().map(|m| m.0).collect::<Vec<_>>(),
        vec![291882]
    );
}

#[test]
fn regex_ip_count_is_zero_even_when_seeded_keys_match() {
    let source = concat!(
        "SecAction \"id:291893,phase:1,pass,nolog,initcol:ip=orchard\"\n",
        "SecAction \"id:291892,phase:1,pass,nolog,setvar:IP.apple=ripe\"\n",
        "SecRule &IP:/^apple/ \"@eq 0\" \"id:291894,phase:1,pass,log,msg:zero-regex-count\"\n",
    );
    assert_eq!(
        observed(source).iter().map(|m| m.0).collect::<Vec<_>>(),
        vec![291894]
    );
}

#[test]
fn regex_ip_count_seeded_exact_and_missing_controls() {
    let source = concat!(
        "SecAction \"id:291893,phase:1,pass,nolog,initcol:ip=orchard\"\n",
        "SecAction \"id:291892,phase:1,pass,nolog,setvar:IP.fruit=pear,setvar:IP.fruit2=plum,setvar:IP.other=peach,setvar:IP.empty=''\"\n",
        "SecRule &IP:/^fruit/ \"@eq 0\" \"id:291894,phase:1,pass,log,msg:fruit-regex\"\n",
        "SecRule &IP:/^other$/ \"@eq 0\" \"id:291895,phase:1,pass,log,msg:other-regex\"\n",
        "SecRule &IP:/^empty$/ \"@eq 0\" \"id:291896,phase:1,pass,log,msg:empty-regex\"\n",
        "SecRule &IP:/^missing$/ \"@eq 0\" \"id:291897,phase:1,pass,log,msg:missing-regex\"\n",
        "SecRule &IP:fruit \"@eq 1\" \"id:291898,phase:1,pass,log,msg:exact-control\"\n",
    );
    assert_eq!(
        observed(source).iter().map(|m| m.0).collect::<Vec<_>>(),
        vec![291894, 291895, 291896, 291897, 291898]
    );
}

#[test]
fn regex_ip_count_ignores_live_or_expired_members() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291898,phase:1,pass,nolog,initcol:ip=orchard\"\n",
            "SecAction \"id:291897,phase:1,pass,nolog,setvar:IP.fruit='',setvar:IP.plum=ripe\"\n",
            "SecRule &IP:/fruit|plum/ \"@eq 2\" \"id:291899,phase:1,pass,log,msg:two\"\n",
        ))
        .unwrap();
    rules
        .collections()
        .set_expiry_at(Collection::Ip, "orchard:plum", std::time::UNIX_EPOCH)
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());

    let regex_count = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291896,phase:1,pass,nolog,initcol:ip=orchard\"\n",
            "SecRule &IP:/(/ \"@eq 0\" \"id:291895,phase:1,pass\"\n",
        ))
        .unwrap();
    let mut tx = regex_count.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().iter().any(|m| m.rule_id == 291895));
}

#[test]
fn ip_count_does_not_leak_across_get_post_get_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:291890,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    for (method, expected) in [
        ("GET", Outcome::Continue),
        (
            "POST",
            Outcome::Deny {
                status: 403,
                rule_id: 291890,
            },
        ),
        ("GET", Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
}

#[test]
fn counts_follow_rebinding_and_later_phase_readback() {
    assert_eq!(
        observed(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,initcol:ip=first\"\n",
            "SecAction \"id:291801,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecAction \"id:291802,phase:1,pass,nolog,initcol:ip=second\"\n",
            "SecRule &IP:fruit \"@eq 0\" \"id:291803,phase:1,pass,log,logdata:second-absent\"\n",
            "SecAction \"id:291804,phase:1,pass,nolog,initcol:ip=first\"\n",
            "SecRule &IP:fruit \"@eq 1\" \"id:291805,phase:1,pass,log,logdata:first-present\"\n",
        )),
        vec![
            (291803, Some("second-absent".into())),
            (291805, Some("first-present".into()))
        ]
    );
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"@eq 1\" \"id:291801,phase:3,deny,status:409,log,msg:present\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 291801
        }
    );
}

fn geo_count_rules(configured: bool) -> modsec::RuleSet {
    let configuration = if configured {
        format!(
            "SecGeoLookupDb {}/tests/fixtures/geo-city.mmdb\n",
            env!("CARGO_MANIFEST_DIR")
        )
    } else {
        String::new()
    };
    Engine.load(&format!(
        "SecRuleEngine On\n{configuration}\
         SecAction \"id:291810,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n\
         SecRule REQUEST_METHOD \"@geoLookup\" \"id:291811,phase:1,pass,nolog\"\n\
         SecRule &IP:fruit \"@geoLookup\" \"id:291812,phase:1,deny,status:410\"\n\
         SecRule &IP:missing \"@geoLookup\" \"id:291813,phase:1,deny,status:411\"\n\
         SecRule &IP \"!@geoLookup\" \"id:291814,phase:1,pass,log,logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}'\"\n\
         SecRule GEO:CITY \"@streq Recife\" \"id:291815,phase:2,pass,log,msg:retained\"\n"
    )).unwrap()
}

fn check_geo_count_transaction(rules: &modsec::RuleSet, seeded: bool) {
    let mut tx = rules.transaction(Request::new(if seeded { "200.249.12.31" } else { "GET" }));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 291814);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("IP=0"));
    // Decimal presence subjects are misses; they must not clear an earlier hit.
    assert_eq!(tx.geo_value("CITY"), seeded.then_some(b"Recife".as_slice()));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), if seeded { 2 } else { 1 });
    if seeded {
        assert_eq!(tx.messages()[1].rule_id, 291815);
    }
}

#[test]
fn geo_lookup_counts_miss_without_clearing_prior_geo_state() {
    let configured = geo_count_rules(true);
    check_geo_count_transaction(&configured, true);
    check_geo_count_transaction(&configured, false);
    let unconfigured = geo_count_rules(false);
    check_geo_count_transaction(&unconfigured, false);
    // Failed configuration does not damage an already compiled database owner.
    assert!(
        Engine
            .load("SecGeoLookupDb missing-ip-count-test-db\n")
            .is_err()
    );
    check_geo_count_transaction(&configured, true);
}

#[test]
fn geo_lookup_counts_share_database_across_concurrent_transactions() {
    let rules = geo_count_rules(true);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let rules = &rules;
            scope.spawn(move || {
                for _ in 0..16 {
                    check_geo_count_transaction(rules, true);
                    check_geo_count_transaction(rules, false);
                }
            });
        }
    });
    check_geo_count_transaction(&rules, true);
}
