use modsec::{Engine, Outcome, Request};

#[test]
fn resource_literal_selector_reads_bound_shared_member_on_fresh_transactions() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:51108,phase:1,pass,nolog,initcol:resource=basket-apple"
SecRule REQUEST_METHOD "@streq HEAD" "id:51109,phase:1,pass,nolog,initcol:resource=basket-pear"
SecRule RESOURCE:apple "@streq pear" "id:51101,phase:1,deny,status:403,nolog"
SecRule RESOURCE:plum "@rx ^$" "id:51103,phase:1,deny,status:404,nolog"
"#,
        )
        .unwrap();

    let writer = rules.transaction(Request::new("PUT"));
    writer
        .bind_resource("basket-apple")
        .unwrap()
        .set("apple", b"pear".as_slice())
        .unwrap();

    let mut reader = rules.transaction(Request::new("GET"));
    assert_eq!(
        reader.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 51101
        }
    );

    let absent_rules = Engine.load("SecRuleEngine On\nSecRule RESOURCE:apple \"@streq pear\" \"id:51111,phase:1,deny,status:403,nolog\"\n").unwrap();
    let mut absent = absent_rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert!(absent.messages().is_empty());

    let mut other_key = rules.transaction(Request::new("HEAD"));
    assert_eq!(
        other_key.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(other_key.messages().is_empty());
}

#[test]
fn resource_selector_rejects_unsupported_selector_forms() {
    for target in ["RESOURCE:", "RESOURCE:bad-key", "RESOURCE:%{TX.key}"] {
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"@streq pear\" \"id:51120,phase:1,pass,nolog\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {target}");
    }
}

#[test]
fn direct_named_resource_match_retains_bound_identity_for_macros_and_readback() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:51129,phase:1,pass,nolog,initcol:resource=apple"
SecAction "id:51128,phase:1,pass,nolog,setvar:RESOURCE.seed=lychee"
SecRule RESOURCE:seed "@streq lychee" "id:51130,phase:1,pass,log,msg:'direct',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.saved_name=%{MATCHED_VAR_NAME},setvar:TX.saved_value=%{MATCHED_VAR}"
SecRule TX:saved_name "@streq RESOURCE:apple::::seed" "id:51131,phase:1,pass,log,msg:'name readback',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule TX:saved_value "@streq lychee" "id:51132,phase:1,pass,log,msg:'value readback',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'""#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 3);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("RESOURCE:apple::::seed|lychee")
    );
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("TX:saved_name|RESOURCE:apple::::seed")
    );
    assert_eq!(
        tx.messages()[2].logdata.as_deref(),
        Some("TX:saved_value|lychee")
    );
}

#[test]
fn direct_named_resource_identity_tracks_changed_binding_and_member() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq PUT" "id:51139,phase:1,pass,nolog,initcol:resource=pear"
SecRule REQUEST_METHOD "@streq PUT" "id:51138,phase:1,pass,nolog,setvar:RESOURCE.seed=apricot,setvar:RESOURCE.pulp=plum"
SecRule RESOURCE:seed "@streq apricot" "id:51140,phase:1,pass,log,msg:'seed',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.saved=%{MATCHED_VAR_NAME}"
SecRule RESOURCE:pulp "@streq plum" "id:51141,phase:1,pass,log,msg:'pulp',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule RESOURCE:missing "@streq lychee" "id:51142,phase:1,pass,log,msg:'missing'"
SecRule RESOURCE:seed "@streq impossible-fruit" "id:51143,phase:1,pass,log,msg:'nonmatch'"
SecRule TX:saved "@streq RESOURCE:pear::::seed" "id:51144,phase:1,pass,log,msg:'readback',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'""#,
        )
        .unwrap();

    let mut bound = rules.transaction(Request::new("PUT"));
    assert_eq!(bound.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(bound.messages().len(), 3);
    assert_eq!(
        bound.messages()[0].logdata.as_deref(),
        Some("RESOURCE:pear::::seed|apricot")
    );
    assert_eq!(
        bound.messages()[1].logdata.as_deref(),
        Some("RESOURCE:pear::::pulp|plum")
    );
    assert_eq!(
        bound.messages()[2].logdata.as_deref(),
        Some("TX:saved|RESOURCE:pear::::seed")
    );

    // An unbound fresh transaction does not acquire the previous member's visible identity.
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert!(fresh.messages().is_empty());
}

#[test]
fn direct_named_resource_identity_in_unbound_scope_has_empty_label() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:51149,phase:1,pass,nolog,setvar:RESOURCE.seed=fig"
SecRule RESOURCE:seed "@streq fig" "id:51150,phase:1,pass,log,msg:'unbound',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
"#,
        )
        .unwrap();

    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(writer.messages().len(), 1);
    assert_eq!(
        writer.messages()[0].logdata.as_deref(),
        Some("RESOURCE:::::seed|fig")
    );

    let mut reader = rules.transaction(Request::new("GET"));
    assert_eq!(reader.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(reader.messages().len(), 1);
    assert_eq!(
        reader.messages()[0].logdata.as_deref(),
        Some("RESOURCE:::::seed|fig")
    );
}

#[test]
fn ordinary_bound_resource_labels_keep_case_folded_storage_and_display_spelling() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:51159,phase:1,pass,nolog,initcol:resource=citrusCrate"
SecRule REQUEST_METHOD "@streq POST" "id:51160,phase:1,pass,nolog,setvar:RESOURCE.rind=medlar,setvar:RESOURCE.seed=lychee"
SecRule REQUEST_METHOD "@streq PUT" "id:51161,phase:1,pass,nolog,initcol:resource=CitrusCrate"
SecRule REQUEST_METHOD "@streq PUT" "id:51162,phase:1,pass,nolog,setvar:RESOURCE.rind=damson"
SecRule REQUEST_METHOD "@streq PATCH" "id:51163,phase:1,pass,nolog,initcol:resource=tropicalCrate"
SecRule REQUEST_METHOD "@streq PATCH" "id:51164,phase:1,pass,nolog,setvar:RESOURCE.rind=plum"
SecRule REQUEST_METHOD "@streq GET" "id:51169,phase:1,pass,nolog,initcol:resource=citrusCrate"
SecRule REQUEST_METHOD "@streq HEAD" "id:51170,phase:1,pass,nolog,initcol:resource=tropicalCrate"
SecRule RESOURCE:rind "@streq medlar" "id:51165,phase:1,pass,log,msg:'medlar',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule RESOURCE:rind "@streq damson" "id:51166,phase:1,pass,log,msg:'damson',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule RESOURCE:seed "@streq lychee" "id:51167,phase:1,pass,log,msg:'retained seed',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule RESOURCE:rind "@streq plum" "id:51168,phase:1,pass,log,msg:'other label',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
"#,
        )
        .unwrap();

    for (method, expected) in [
        ("POST", None),
        ("GET", Some("RESOURCE:citrusCrate::::rind|medlar")),
        ("PUT", None),
        ("GET", Some("RESOURCE:citrusCrate::::rind|damson")),
        ("PATCH", None),
        ("GET", Some("RESOURCE:citrusCrate::::rind|damson")),
        ("HEAD", Some("RESOURCE:tropicalCrate::::rind|plum")),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == "POST" || method == "PUT" || method == "PATCH" {
            continue;
        }
        let expected = expected.expect("reader transaction has expected fruit");
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
        if method == "GET" && expected.ends_with("damson") {
            assert_eq!(
                tx.messages()[1].logdata.as_deref(),
                Some("RESOURCE:citrusCrate::::seed|lychee")
            );
        }
    }
}

#[test]
fn ordinary_resource_key_case_variants_share_values_without_merging_other_labels() {
    for (initial, rebound, unrelated) in [
        ("CitrusCrate", "citrusCrate", "tropicalCrate"),
        ("pomeloBin", "POMELOBIN", "mangoBin"),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\n\
                 SecRule REQUEST_METHOD \"@streq POST\" \"id:51201,phase:1,pass,nolog,initcol:resource={initial}\"\n\
                 SecRule REQUEST_METHOD \"@streq POST\" \"id:51202,phase:1,pass,nolog,setvar:RESOURCE.kernel=salak,setvar:RESOURCE.RIND=feijoa\"\n\
                 SecRule REQUEST_METHOD \"@streq PUT\" \"id:51203,phase:1,pass,nolog,initcol:resource={rebound}\"\n\
                 SecRule REQUEST_METHOD \"@streq PUT\" \"id:51204,phase:1,pass,nolog,setvar:RESOURCE.rind=damson\"\n\
                 SecRule REQUEST_METHOD \"@streq PATCH\" \"id:51205,phase:1,pass,nolog,initcol:resource={unrelated}\"\n\
                 SecRule REQUEST_METHOD \"@streq PATCH\" \"id:51206,phase:1,pass,nolog,setvar:RESOURCE.rind=plum\"\n\
                 SecRule REQUEST_METHOD \"@streq GET\" \"id:51207,phase:1,pass,nolog,initcol:resource={initial}\"\n\
                 SecRule RESOURCE:kernel \"@streq salak\" \"id:51208,phase:1,pass,log,msg:'kernel',logdata:'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}'\"\n\
                 SecRule RESOURCE:rind \"@streq damson\" \"id:51209,phase:1,pass,log,msg:'rind',logdata:'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}'\"\n\
                 SecRule RESOURCE:rind \"@streq feijoa\" \"id:51210,phase:1,pass,log,msg:'stale rind'\"\n\
                 SecRule RESOURCE:rind \"@streq plum\" \"id:51211,phase:1,pass,log,msg:'unrelated'\"\n"
            ))
            .unwrap();

        for method in ["POST", "PUT", "PATCH"] {
            let mut writer = rules.transaction(Request::new(method));
            assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
        }

        let mut reader = rules.transaction(Request::new("GET"));
        assert_eq!(reader.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(reader.messages().len(), 2);
        assert_eq!(
            reader.messages()[0].logdata.as_deref(),
            Some(format!("RESOURCE:{initial}::::kernel|salak").as_str())
        );
        assert_eq!(
            reader.messages()[1].logdata.as_deref(),
            Some(format!("RESOURCE:{initial}::::rind|damson").as_str())
        );
    }
}
