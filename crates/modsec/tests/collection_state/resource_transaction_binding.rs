use modsec::{Engine, Request};

#[test]
fn transaction_resource_binding_uses_ruleset_store_and_isolates_scopes() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let clone = rules.clone();
    let other = Engine.load("SecRuleEngine On\n").unwrap();

    let first = rules.transaction(Request::new("GET"));
    let binding = first.bind_resource("fruit").unwrap();
    binding.set("color", b"red".as_slice()).unwrap();
    assert_eq!(binding.key(), "fruit");

    let second = clone.transaction(Request::new("GET"));
    assert_eq!(
        second.bind_resource("fruit").unwrap().get("color").unwrap(),
        Some(b"red".to_vec())
    );
    second
        .bind_resource("fruit")
        .unwrap()
        .set("color", b"green".as_slice())
        .unwrap();
    assert_eq!(binding.get("color").unwrap(), Some(b"green".to_vec()));

    assert_eq!(
        second
            .bind_resource("vegetable")
            .unwrap()
            .get("color")
            .unwrap(),
        None
    );
    assert_eq!(
        other
            .transaction(Request::new("GET"))
            .bind_resource("fruit")
            .unwrap()
            .get("color")
            .unwrap(),
        None
    );
    assert_eq!(
        first.bind_resource("").unwrap_err(),
        modsec::collections::ResourceBindingError::EmptyKey
    );
}

mod shared_generation_prototype {
    use modsec::collections::{Collection, ResourceBindingError, ResourceCollection};
    use modsec::{Engine, Outcome, Request, RuleSet};

    #[test]
    fn public_opt_in_routes_host_rules_counts_macros_arithmetic_clear_and_expiry() {
        fn shared<T: Send + Sync>() {}
        fn send<T: Send>(_: T) {}
        shared::<ResourceCollection>();
        shared::<RuleSet>();
        let host = ResourceCollection::new();
        let bucket = host.bind("fruit").unwrap();
        bucket.set("amount", b"4".as_slice()).unwrap();
        bucket.set("label", b"apple".as_slice()).unwrap();
        bucket.set("peel", b"pear".as_slice()).unwrap();
        bucket.set("ripe", b"plum".as_slice()).unwrap();

        let old = Engine.load(r#"SecRuleEngine On
SecAction "id:81701,phase:1,pass,nolog,initcol:resource=fruit"
SecAction "id:81702,phase:1,pass,nolog,setvar:RESOURCE.amount=+1,setvar:RESOURCE.copy=%{RESOURCE.label}"
SecRule RESOURCE:label "@streq apple" "id:81703,phase:1,pass,log,msg:'fruit',logdata:'%{RESOURCE:amount}/%{RESOURCE.copy}'"
SecRule &RESOURCE:label "@eq 1" "id:81704,phase:1,pass,log,msg:'present'"
SecAction "id:81705,phase:2,pass,nolog,setvar:!RESOURCE.peel,expirevar:resource.ripe=0"
SecRule &RESOURCE:peel "@eq 0" "id:81706,phase:2,pass,log,msg:'peeled'"
SecRule &RESOURCE:ripe "@eq 0" "id:81707,phase:2,pass,log,msg:'expired'"
"#).unwrap().with_resource_state(&host);
        let method = String::from("GET");
        let mut earlier = old.transaction(Request::new(method.as_str()));
        send(old.transaction(Request::new(method.as_str())));
        // An independent load, with different rules, overlaps the earlier transaction.
        let new = Engine
            .load(
                r#"SecRuleEngine On
SecAction "id:81801,phase:1,pass,nolog,initcol:resource=fruit"
SecAction "id:81802,phase:1,pass,nolog,setvar:RESOURCE.amount=+2"
SecRule RESOURCE:copy "@streq apple" "id:81803,phase:1,pass,log,msg:'copied'"
"#,
            )
            .unwrap()
            .with_resource_state(&host.clone());
        assert_eq!(
            earlier.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            earlier
                .messages()
                .iter()
                .map(|m| m.rule_id.to_string())
                .collect::<Vec<_>>(),
            ["81703", "81704"]
        );
        assert_eq!(earlier.messages()[0].logdata.as_deref(), Some("5/apple"));
        let mut later = new.transaction(Request::new("GET"));
        assert_eq!(later.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(later.messages()[0].rule_id.to_string(), "81803");
        assert_eq!(
            bucket.get("amount").unwrap().as_deref(),
            Some(b"7".as_slice())
        );
        assert_eq!(
            earlier
                .bind_resource("fruit")
                .unwrap()
                .get("amount")
                .unwrap(),
            bucket.get("amount").unwrap()
        );
        assert_eq!(earlier.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(bucket.get("peel").unwrap(), None);
        assert_eq!(bucket.get("ripe").unwrap(), None);
        assert_eq!(
            earlier
                .messages()
                .iter()
                .map(|m| m.rule_id.to_string())
                .collect::<Vec<_>>(),
            ["81703", "81704", "81706", "81707"]
        );
        assert_eq!(
            host.bind("other-fruit").unwrap().get("amount").unwrap(),
            None
        );
        assert_eq!(host.bind("").unwrap_err(), ResourceBindingError::EmptyKey);
        let isolated = Engine
            .load("SecRuleEngine On\n")
            .unwrap()
            .with_resource_state(&ResourceCollection::new());
        assert_eq!(
            isolated
                .transaction(Request::new("GET"))
                .bind_resource("fruit")
                .unwrap()
                .get("amount")
                .unwrap(),
            None
        );
        assert_eq!(
            old.collections()
                .get(Collection::Resource, "fruit:amount")
                .unwrap(),
            None
        );
        old.collections()
            .store(Collection::Ip, "fruit:label", b"pear".to_vec())
            .unwrap();
        old.collections()
            .store(Collection::Global, "fruit:label", b"pear".to_vec())
            .unwrap();
        old.collections()
            .store(Collection::Resource, "fruit:label", b"pear".to_vec())
            .unwrap();
        for family in [Collection::Ip, Collection::Global, Collection::Resource] {
            assert_eq!(new.collections().get(family, "fruit:label").unwrap(), None);
        }
        assert_eq!(
            bucket.get("label").unwrap().as_deref(),
            Some(b"apple".as_slice())
        );
    }

    #[test]
    fn shared_handle_persists_empty_dynamic_header_resource_key_across_transactions() {
        let host = ResourceCollection::new();
        let writer = Engine
            .load(
                r#"SecRuleEngine On
SecAction "id:81921,phase:1,pass,nolog,initcol:resource=%{REQUEST_HEADERS:X-Bucket}"
SecAction "id:81922,phase:1,pass,nolog,setvar:RESOURCE.label=plum"
"#,
            )
            .unwrap()
            .with_resource_state(&host);
        let mut first = writer.transaction(Request::new("GET"));
        assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(first.messages().len(), 0);
        // The rule engine may select the empty expansion; the host literal API stays strict.
        assert_eq!(host.bind("").unwrap_err(), ResourceBindingError::EmptyKey);

        let reader = Engine
            .load(
                r#"SecRuleEngine On
SecAction "id:81923,phase:1,pass,nolog,initcol:resource=%{REQUEST_HEADERS:X-Bucket}"
SecRule RESOURCE:label "@streq plum" "id:81924,phase:1,pass,log,msg:'empty-key label read'"
"#,
            )
            .unwrap()
            .with_resource_state(&host.clone());
        let mut second = reader.transaction(Request::new("GET"));
        assert_eq!(second.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            second
                .messages()
                .iter()
                .map(|message| message.rule_id.to_string())
                .collect::<Vec<_>>(),
            ["81924"]
        );
    }

    #[test]
    fn selecting_a_handle_preserves_existing_snapshot_and_legacy_namespace_separation() {
        let original = Engine.load("SecRuleEngine On\n").unwrap();
        let existing = original.transaction(Request::new("GET"));
        existing
            .bind_resource("fruit")
            .unwrap()
            .set("label", b"apple".as_slice())
            .unwrap();
        let host = ResourceCollection::new();
        host.bind("fruit")
            .unwrap()
            .set("label", b"pear".as_slice())
            .unwrap();
        let selected = original.clone().with_resource_state(&host);
        assert_eq!(
            existing
                .bind_resource("fruit")
                .unwrap()
                .get("label")
                .unwrap()
                .as_deref(),
            Some(b"apple".as_slice())
        );
        assert_eq!(
            selected
                .transaction(Request::new("GET"))
                .bind_resource("fruit")
                .unwrap()
                .get("label")
                .unwrap()
                .as_deref(),
            Some(b"pear".as_slice())
        );
        // The legacy RESOURCE namespace remains distinct from typed member storage.
        original
            .collections()
            .store(Collection::Resource, "fruit:label", b"plum".to_vec())
            .unwrap();
        assert_eq!(
            existing
                .bind_resource("fruit")
                .unwrap()
                .get("label")
                .unwrap()
                .as_deref(),
            Some(b"apple".as_slice())
        );
        let independent = Engine.load("SecRuleEngine On\n").unwrap();
        assert_eq!(
            independent
                .transaction(Request::new("GET"))
                .bind_resource("fruit")
                .unwrap()
                .get("label")
                .unwrap(),
            None
        );
    }
}

#[test]
fn shared_resource_prototype_does_not_select_global_or_ip_state() {
    use modsec::collections::ResourceCollection;
    let host = ResourceCollection::new();
    let writer = Engine.load(r#"SecRuleEngine On
SecAction "id:81901,phase:1,pass,nolog,initcol:resource=fruit,initcol:ip=fruit,initcol:global=fruit"
SecAction "id:81902,phase:1,pass,nolog,setvar:RESOURCE.label=apple,setvar:GLOBAL.label=apple,setvar:IP.label=apple"
SecRule GLOBAL:label "@streq apple" "id:81903,phase:1,pass,log,msg:'global apple'"
SecRule IP:label "@streq apple" "id:81904,phase:1,pass,log,msg:'ip apple'"
"#).unwrap().with_resource_state(&host);
    let mut first = writer.transaction(Request::new("GET"));
    first.process_request_headers().unwrap();
    assert_eq!(first.messages().len(), 2);
    let reader = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:81911,phase:1,pass,nolog,initcol:resource=fruit,initcol:ip=fruit,initcol:global=fruit"
SecRule RESOURCE:label "@streq apple" "id:81912,phase:1,pass,log,msg:'resource apple'"
SecRule GLOBAL:label "@streq apple" "id:81913,phase:1,pass,log,msg:'global apple'"
SecRule IP:label "@streq apple" "id:81914,phase:1,pass,log,msg:'ip apple'"
"#,
        )
        .unwrap()
        .with_resource_state(&host);
    let mut second = reader.transaction(Request::new("GET"));
    second.process_request_headers().unwrap();
    assert_eq!(
        second
            .messages()
            .iter()
            .map(|m| m.rule_id.to_string())
            .collect::<Vec<_>>(),
        ["81912"]
    );
}
