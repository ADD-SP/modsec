use modsec::{Engine, Outcome, Request, collections::Collection};

fn transaction(rules: &modsec::RuleSet, method: &str) -> Vec<String> {
    let mut tx = rules.transaction(Request::new(method));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.messages()
        .iter()
        .filter_map(|m| m.logdata.clone())
        .collect()
}

#[test]
fn display_identity_is_not_the_case_folded_length_prefixed_storage_identity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecWebAppId AbC\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:281001,phase:1,pass,nolog,initcol:ip=Node\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:281003,phase:1,pass,nolog,setvar:IP.color=red\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:281002,phase:1,pass,log,logdata:'%{IP.color}'\"\n",
        ))
        .unwrap();
    assert_eq!(rules.web_app_id(), "AbC");
    assert_eq!(transaction(&rules, "GET"), vec!["red"]);
    assert_eq!(
        rules
            .collections()
            .get(Collection::Ip, "3:abc:node:color")
            .unwrap(),
        Some(b"red".to_vec())
    );
    assert_eq!(
        rules
            .collections()
            .get(Collection::Ip, "AbC:Node:color")
            .unwrap(),
        None
    );
}

#[test]
fn distinct_ids_are_injective_and_ascii_case_insensitive() {
    // The old concatenation collided for ("a:b", "c") and ("a", "b:c");
    // encoded namespace lengths keep those application identities apart.
    let a = Engine.load("SecRuleEngine On\nSecWebAppId a:b\nSecAction \"id:281010,phase:1,pass,nolog,initcol:ip=k\"\nSecAction \"id:281013,phase:1,pass,nolog,setvar:IP.x=one\"\n").unwrap();
    let b = Engine.load("SecRuleEngine On\nSecWebAppId a\nSecAction \"id:281011,phase:1,pass,nolog,initcol:ip=b:k\"\nSecAction \"id:281014,phase:1,pass,nolog,setvar:IP.x=two\"\n").unwrap();
    transaction(&a, "GET");
    transaction(&b, "GET");
    assert_eq!(
        a.collections().get(Collection::Ip, "3:a:b:k:x").unwrap(),
        Some(b"one".to_vec())
    );
    // Each compiled RuleSet owns its own backing store; assert each identity
    // against the store belonging to the RuleSet that selected it.
    assert_eq!(
        b.collections().get(Collection::Ip, "1:a:b:k:x").unwrap(),
        Some(b"two".to_vec())
    );
    let mixed = Engine.load(concat!("SecRuleEngine On\nSecWebAppId A:B\n", "SecRule REQUEST_METHOD \"@streq GET\" \"id:281012,phase:1,pass,nolog,initcol:ip=k\"\n", "SecRule REQUEST_METHOD \"@streq GET\" \"id:281015,phase:1,pass,nolog,setvar:IP.x=one\"\n", "SecRule REQUEST_METHOD \"@streq GET\" \"id:281016,phase:1,pass,log,logdata:'%{IP.x}'\"\n")).unwrap();
    assert_eq!(transaction(&mixed, "GET"), vec!["one"]);
    assert_eq!(
        mixed
            .collections()
            .get(Collection::Ip, "3:a:b:k:x")
            .unwrap(),
        Some(b"one".to_vec())
    );
}

#[test]
fn empty_id_keeps_legacy_storage_and_scoped_operations_persist_and_expire() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:281020,phase:1,pass,nolog,initcol:ip=legacy\"\n",
        "SecAction \"id:281022,phase:1,pass,nolog,setvar:IP.count=1\"\n",
        "SecRule &IP:count \"@eq 1\" \"id:281021,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    )).unwrap();
    assert_eq!(transaction(&rules, "GET"), vec!["IP:count=1"]);
    // A new transaction against the same compiled rules observes persisted IP state.
    assert_eq!(transaction(&rules, "GET"), vec!["IP:count=1"]);
    assert_eq!(
        rules
            .collections()
            .get(Collection::Ip, "legacy:count")
            .unwrap(),
        Some(b"1".to_vec())
    );
    assert_eq!(
        rules
            .collections()
            .get(Collection::Ip, "0::legacy:count")
            .unwrap(),
        None
    );

    let store = rules.collections();
    store.store(Collection::Ip, "2:app:key", b"1").unwrap();
    assert!(
        store
            .update_first(Collection::Ip, "2:app:key", b"2")
            .unwrap()
    );
    assert_eq!(
        store.get(Collection::Ip, "2:app:key").unwrap(),
        Some(b"2".to_vec())
    );
    store
        .set_expiry_at(Collection::Ip, "2:app:key", std::time::UNIX_EPOCH)
        .unwrap();
    assert_eq!(store.get(Collection::Ip, "2:app:key").unwrap(), None);
}

#[test]
fn enumeration_and_macro_readback_use_scoped_members() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecWebAppId peach\n",
        "SecAction \"id:281030,phase:1,pass,nolog,initcol:ip=Host\"\n",
        "SecAction \"id:281032,phase:1,pass,nolog,setvar:IP.first=one,setvar:IP.second=two\"\n",
        "SecRule &IP:/first|second/ \"@eq 2\" \"id:281031,phase:1,pass,log,logdata:'%{IP.first}:%{IP.second}:%{MATCHED_VAR}'\"\n",
    )).unwrap();
    assert_eq!(transaction(&rules, "GET"), vec!["one:two:2"]);
    assert_eq!(
        rules
            .collections()
            .get(Collection::Ip, "5:peach:host:first")
            .unwrap(),
        Some(b"one".to_vec())
    );
}

#[test]
fn ip_regex_value_selector_tests_every_matching_member() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecWebAppId citrus\n",
        "SecAction \"id:281040,phase:1,pass,nolog,initcol:ip=k\"\n",
        "SecAction \"id:281041,phase:1,pass,nolog,setvar:IP.apple=pear,setvar:IP.apricot=apple\"\n",
        "SecRule IP:/^ap/ \"@streq apple\" \"id:281042,phase:1,pass,log,logdata:'%{MATCHED_VAR}'\"\n",
        "SecRule IP:/^ap/ \"@streq absent\" \"id:281043,phase:1,pass,log,logdata:unexpected\"\n",
    )).unwrap();
    assert_eq!(transaction(&rules, "GET"), vec!["apple"]);
}

#[test]
fn ip_regex_value_selector_with_multiple_successes_uses_a_successful_value() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecWebAppId citrus\n",
        "SecAction \"id:281050,phase:1,pass,nolog,initcol:ip=k\"\n",
        "SecAction \"id:281051,phase:1,pass,nolog,setvar:IP.apple=apple,setvar:IP.apricot=apricot\"\n",
        "SecRule IP:/^ap/ \"@rx ^ap\" \"id:281052,phase:1,pass,log,logdata:'%{MATCHED_VAR}'\"\n",
    )).unwrap();
    let matched = transaction(&rules, "GET");
    // IP member enumeration is backed by a HashMap: when multiple members match,
    // do not make an ordering guarantee about which successful value is reported.
    assert_eq!(matched.len(), 1);
    assert!(matches!(matched[0].as_str(), "apple" | "apricot"));
}
