use modsec::{Engine, Outcome, Request};

#[test]
fn resource_binding_is_transaction_local_and_only_activates_on_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99001,phase:1,initcol:resource=fruit-apple,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:99002,phase:1,initcol:resource=fruit-pear,pass,nolog\"\n",
    )).unwrap();
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.resource_collection_key(), None);
    let mut first = rules.transaction(Request::new("POST"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.resource_collection_key(), Some("fruit-apple"));
    assert_eq!(
        first
            .bind_resource(first.resource_collection_key().unwrap())
            .unwrap()
            .key(),
        "fruit-apple"
    );
    let mut other = rules.transaction(Request::new("PUT"));
    assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(other.resource_collection_key(), Some("fruit-pear"));
}

#[test]
fn resource_binding_rejects_empty_literal_but_accepts_computed_key() {
    let source = "SecRuleEngine On\nSecAction \"id:99010,phase:1,initcol:resource=,pass,nolog\"\n";
    assert!(Engine.load(source).is_err(), "accepted empty literal key");
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:99011,phase:1,setvar:tx.key=lime,initcol:resource=fruit-%{TX.key}-basket,pass,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("fruit-lime-basket"));
}

#[test]
fn computed_resource_key_rejects_non_tx_macros() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:99012,phase:1,initcol:resource=%{REQUEST_METHOD},pass,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
    assert_eq!(tx.resource_collection_key(), None);
}

#[test]
fn computed_resource_key_accepts_hyphenated_tx_rule_names() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:99013,phase:1,setvar:tx.fruit-label=red,initcol:resource=fruit-%{TX.fruit-label},pass,nolog\"\n",
        "SecAction \"id:99014,phase:1,setvar:tx.fruit-label=ripe,initcol:resource=%{TX.fruit-label}--basket,pass,nolog\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("ripe--basket"));
}

#[test]
fn same_action_resource_assignment_keeps_empty_readback() {
    let rules = Engine.load(concat!(
  "SecRuleEngine On\n",
  "SecAction \"id:78101,phase:1,pass,log,initcol:resource=fruit,setvar:resource.fruit=plum\"\n",
  "SecRule RESOURCE:fruit \"@streq plum\" \"id:78102,phase:1,pass,log,msg:'fruit readback plum'\"\n",
  "SecRule RESOURCE:fruit \"@streq mango\" \"id:78103,phase:1,pass,log,msg:'fruit readback mango'\"\n",
 )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("fruit"));
    let messages = tx.messages();
    assert!(!messages.iter().any(|m| m.rule_id.to_string() == "78102"));
    assert!(!messages.iter().any(|m| m.rule_id.to_string() == "78103"));
}

#[test]
fn retained_logdata_expands_bound_resource_members_and_missing_controls() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78101,phase:1,pass,log,initcol:resource=fruit,setvar:resource.fruit=plum\"\n",
        "SecAction \"id:78105,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "78105")
            .unwrap()
            .logdata
            .as_deref(),
        Some("fruit=")
    );
}

#[test]
fn retained_logdata_expands_qualified_resource_dot_alias_only() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78111,phase:1,pass,log,initcol:resource=fruit\"\n",
        "SecAction \"id:78112,phase:1,pass,log,setvar:resource.label=plum\"\n",
        "SecAction \"id:78113,phase:1,pass,log,msg:'readback',logdata:'label=%{RESOURCE.label};colon=%{RESOURCE:label};absent=%{RESOURCE.missing}'\"\n",
        "SecRule RESOURCE:label \"@streq plum\" \"id:78114,phase:1,pass,log,msg:'later readback'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    let retained = messages
        .iter()
        .find(|m| m.rule_id.to_string() == "78113")
        .unwrap();
    assert_eq!(
        retained.logdata.as_deref(),
        Some("label=plum;colon=plum;absent=")
    );
    assert!(messages.iter().any(|m| m.rule_id.to_string() == "78114"));
}

#[test]
fn resource_logdata_dot_alias_is_empty_when_unbound() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:78115,phase:1,pass,log,msg:'unbound',logdata:'dot=%{RESOURCE.label};colon=%{RESOURCE:label}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let message = tx
        .messages()
        .iter()
        .find(|m| m.rule_id.to_string() == "78115")
        .unwrap();
    assert_eq!(message.logdata.as_deref(), Some("dot=;colon="));
}

#[test]
fn unknown_retained_logdata_macro_family_remains_a_typed_load_error() {
    let error = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:78116,phase:1,pass,log,logdata:'%{OTHER.label}'\"\n",
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unknown retained-text macro family")
    );
}

#[test]
fn retained_logdata_reads_committed_resource_and_preserves_absent_or_changed_values() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78201,phase:1,pass,log,initcol:resource=fruit\"\n",
        "SecAction \"id:78202,phase:1,pass,log,setvar:resource.fruit=plum\"\n",
        "SecAction \"id:78203,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit};absent=%{RESOURCE:missing}'\"\n",
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let logdata = tx
            .messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "78203")
            .unwrap()
            .logdata
            .as_deref();
        assert_eq!(logdata, Some("fruit=plum;absent="));
    }
    let changed = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78211,phase:1,pass,log,initcol:resource=fruit\"\n",
        "SecAction \"id:78212,phase:1,pass,log,setvar:resource.fruit=mango\"\n",
        "SecAction \"id:78213,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit}'\"\n",
    )).unwrap();
    let mut tx = changed.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "78213")
            .unwrap()
            .logdata
            .as_deref(),
        Some("fruit=mango")
    );
}

#[test]
fn later_action_assignment_remains_visible_in_two_transactions() {
    let rules = Engine
        .load(concat!(
  "SecRuleEngine On\n",
  "SecAction \"id:79201,phase:1,pass,log,initcol:resource=fruit\"\n",
  "SecAction \"id:79202,phase:1,pass,log,setvar:resource.fruit=plum\"\n",
  "SecRule RESOURCE:fruit \"@streq plum\" \"id:79204,phase:1,pass,log,msg:'fruit plum'\"\n",
  "SecRule RESOURCE:fruit \"@streq mango\" \"id:79205,phase:1,pass,log,msg:'fruit mango'\"\n",
  "SecRule RESOURCE:fruit \"@streq ''\" \"id:79206,phase:1,pass,log,msg:'fruit empty'\"\n",
 ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.rule_id.to_string() == "79204")
        );
        assert!(
            !tx.messages()
                .iter()
                .any(|m| m.rule_id.to_string() == "79205")
        );
        assert!(
            !tx.messages()
                .iter()
                .any(|m| m.rule_id.to_string() == "79206")
        );
    }
}

#[test]
fn unbound_or_malformed_resource_assignment_is_not_silenced() {
    let unbound=Engine.load("SecRuleEngine On\nSecAction \"id:79301,phase:1,pass,log,setvar:resource.fruit=plum\"\n").unwrap();
    let mut tx = unbound.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
    let malformed=Engine.load("SecRuleEngine On\nSecAction \"id:79302,phase:1,pass,log,initcol:resource=fruit,setvar:resource.bad-name=plum\"\n").unwrap();
    let mut tx = malformed.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
}
