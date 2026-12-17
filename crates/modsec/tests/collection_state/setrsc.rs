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
fn setrsc_keeps_argumentless_and_quoted_empty_distinct() {
    for (id, action) in [(98105, "setrsc"), (98111, "setrsc:''"), (98119, "setrsc:")] {
        let error = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:{id},phase:1,pass,{action}\"\n"
            ))
            .expect_err("literal empty setrsc key is unsupported");
        assert_eq!(error.kind(), LoadErrorKind::Syntax);
    }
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

#[test]
fn absent_tx_macro_in_setrsc_selects_empty_resource_key_and_continues() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:98107,phase:1,pass,nolog,setrsc:orchard\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:98112,phase:1,pass,nolog,setvar:RESOURCE.rind=quince\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:98110,phase:1,pass,nolog,setrsc:%{TX.unsetfruit}\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:98108,phase:1,pass,nolog,setvar:RESOURCE.rind=medlar\"\n",
            "SecRule RESOURCE:rind \"@streq medlar\" \"id:98109,phase:1,pass,nolog,setvar:TX.readback=yes,setvar:TX.empty=yes\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:98113,phase:1,pass,nolog,setrsc:orchard\"\n",
            "SecRule RESOURCE:rind \"@streq quince\" \"id:98114,phase:1,pass,nolog,setvar:TX.named=yes\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:98115,phase:1,pass,nolog,setrsc:%{TX.unsetfruit}\"\n",
        ))
        .expect("missing TX macro is a valid computed setrsc argument");
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(tx.resource_collection_key(), Some(""));
    assert_eq!(tx.tx_get("readback").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(tx.tx_get("empty").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(tx.tx_get("named").unwrap(), Some(b"yes".as_slice()));
}
