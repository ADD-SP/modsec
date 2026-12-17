use modsec::{Engine, LoadErrorKind, Request};

#[test]
fn setrsc_binds_literal_key_for_later_rules_not_earlier_rules() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule RESOURCE:fruit \"@streq apple\" \"id:98101,phase:1,pass,nolog,setvar:TX.early=yes\"\n",
        "SecAction \"id:98102,phase:1,pass,nolog,setrsc:apple\"\n",
        "SecAction \"id:98103,phase:1,pass,nolog,setvar:RESOURCE.fruit=apple\"\n",
        "SecRule RESOURCE:fruit \"@streq apple\" \"id:98104,phase:1,pass,nolog,setvar:TX.later=yes\"\n",
    );
    let rules = Engine.load(source).expect("literal setrsc is supported");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.resource_collection_key(), Some("apple"));
    assert_eq!(tx.tx_get("early").unwrap(), None);
    assert_eq!(tx.tx_get("later").unwrap(), Some(b"yes".as_slice()));
}

#[test]
fn setrsc_rejects_empty_argument_as_a_typed_load_error() {
    let error = Engine
        .load("SecRuleEngine On\nSecAction \"id:98105,phase:1,pass,setrsc\"\n")
        .expect_err("empty setrsc key is unsupported");
    assert_eq!(error.kind(), LoadErrorKind::Syntax);
}

#[test]
fn setrsc_accepts_equals_as_part_of_literal_key() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:98106,phase:1,pass,nolog,setrsc:apple=pear\"\n")
        .expect("equals is an ordinary key byte");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.resource_collection_key(), Some("apple=pear"));
}
