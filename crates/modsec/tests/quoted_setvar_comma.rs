use modsec::Engine;

#[test]
fn comma_in_quoted_setvar_is_an_action_separator_and_keeps_adjacent_assignment() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:274100,phase:1,pass,nolog,setvar:'TX.label=Quince,setvar:TX.after=Pear'\"\n",
        "SecRule TX.label \"@streq Quince\" \"id:274101,phase:1,deny,status:451\"\n",
        "SecRule TX.label \"@streq Fig\" \"id:274102,phase:1,deny,status:452\"\n",
        "SecRule TX.after \"@streq Pear\" \"id:274103,phase:1,deny,status:453\"\n",
    )).unwrap();
    let mut tx = rules.transaction(modsec::Request::with_uri(b"GET", b"/"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("label").unwrap(), Some(b"Quince".as_slice()));
    assert_eq!(tx.tx_get("after").unwrap(), Some(b"Pear'".as_slice()));
    assert!(Engine.load("SecRuleEngine On\nSecAction \"id:274104,phase:1,pass,nolog,setvar:'TX.label=Quince,Fig'\"\n").is_err());
}

#[test]
fn comma_split_quoted_setvar_in_sec_rule_preserves_trailing_quote_on_next_value() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:274130,phase:1,pass,nolog,setvar:'TX.label=Quince,setvar:TX.after=Pear'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(modsec::Request::with_uri(b"GET", b"/"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("label").unwrap(), Some(b"Quince".as_slice()));
    assert_eq!(tx.tx_get("after").unwrap(), Some(b"Pear'".as_slice()));
}

#[test]
fn commas_in_message_and_tag_values_are_not_rejected() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:274110,phase:1,pass,log,msg:'Quince, Fig',tag:'fruit, fresh'\"\n",
    ));
    assert!(rules.is_ok());
}

#[test]
fn isolated_global_setvar_literal_comma_is_rejected_as_orphan_action() {
    assert!(Engine.load("SecRuleEngine On\nSecAction \"id:274120,phase:1,pass,nolog,setvar:'GLOBAL.label=Quince,Fig'\"\n").is_err());
}
