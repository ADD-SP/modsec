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
    for (id, action) in [(98105, "setrsc"), (98111, "setrsc:''")] {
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

#[test]
fn terminal_unquoted_setrsc_preserves_physical_label_and_later_readback() {
    for form in ["SecAction", "SecRule REQUEST_METHOD \"@streq POST\""] {
        for ending in [
            "\n",
            "\r\n",
            " \t\n",
            " \t",
            "\n\n",
            "\n# garden\n",
            "\ngarden\n",
            "\nSecRuleEngine On\n",
        ] {
            let source = format!(
                "SecRuleEngine On\n\
                 SecAction \"id:98210,phase:1,pass,setrsc:GardenTray,setvar:RESOURCE.petal=iris\"\n\
                 SecAction \"id:98211,phase:2,pass,setvar:RESOURCE.petal=rose\"\n\
                 SecRule RESOURCE:petal \"@streq rose\" \"id:98212,phase:2,pass,log,msg:'garden',logdata:'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}'\"\n\
                 {form} \"id:98213,phase:1,pass,log,setrsc:\"{ending}"
            );
            let rules = Engine.load(&source).unwrap();
            for method in ["GET", "POST", "GET"] {
                let mut tx = rules.transaction(Request::new(method));
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    modsec::Outcome::Continue
                );
                let key = if form == "SecAction" || method == "POST" {
                    ending
                } else {
                    "GardenTray"
                };
                assert_eq!(tx.resource_collection_key(), Some(key));
                assert_eq!(
                    tx.process_request_body().unwrap(),
                    modsec::Outcome::Continue
                );
                let index = tx
                    .messages()
                    .iter()
                    .position(|message| message.rule_id == 98212)
                    .unwrap();
                assert_eq!(
                    tx.message_logdata_bytes(index),
                    Some(format!("RESOURCE:{key}::::petal|rose").as_bytes())
                );
            }
        }
    }
}

#[test]
fn unquoted_setrsc_requires_terminal_physical_predicate_bytes() {
    for form in ["SecAction", "SecRule REQUEST_METHOD \"@streq POST\""] {
        for suffix in [
            "\"",
            ",log\"\n",
            ", log\"\n",
            "\"\n# garden\nSecAction \"id:98222,phase:1,pass\"\n",
            "\"\nSecAction \"id:98222,phase:1,pass\"\n",
            "\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:98222,phase:1,pass\"\n",
        ] {
            let source =
                format!("SecRuleEngine On\n{form} \"id:98221,phase:1,pass,setrsc:{suffix}");
            assert!(Engine.load(&source).is_err(), "accepted {source:?}");
        }
    }
}
