use modsec::{Engine, Request};

#[test]
fn unquoted_setvar_apostrophes_are_loaded_and_observable_in_tx() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:159301,phase:1,pass,nolog,setvar:TX.label=''\"\n",
            "SecAction \"id:159303,phase:1,pass,nolog,setvar:TX.fruit=pear's\"\n",
            "SecAction \"id:159305,phase:1,pass,nolog,setvar:'TX.bracketed=Pear',setvar:'TX.spaced=Pear Plum',setvar:TX.bare_spaced=Pear Plum\"\n",
            "SecAction \"id:159306,phase:1,pass,nolog,setvar:TX.lone='\"\n",
            "SecAction \"id:159307,phase:1,pass,nolog,setvar:TX.unbalanced='Pear\"\n",
            "SecRule TX.label \"@streq ''\" \"id:159308,phase:1,pass,msg:'two apostrophes observed later'\"\n",
            "SecRule TX.fruit \"@streq pear's\" \"id:159309,phase:1,pass,msg:'apostrophe fruit observed later'\"\n",
        ))
        .expect("measured unquoted setvar literals load");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("label").unwrap(), Some(b"''".as_slice()));
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear's".as_slice()));
    assert_eq!(tx.tx_get("bracketed").unwrap(), Some(b"Pear".as_slice()));
    assert_eq!(tx.tx_get("spaced").unwrap(), Some(b"Pear Plum".as_slice()));
    assert_eq!(
        tx.tx_get("bare_spaced").unwrap(),
        Some(b"Pear Plum".as_slice())
    );
    assert_eq!(tx.tx_get("lone").unwrap(), Some(b"'".as_slice()));
    assert_eq!(tx.tx_get("unbalanced").unwrap(), Some(b"'Pear".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [159308, 159309]
    );
}

#[test]
fn preserves_apostrophes_in_sec_rule_setvar_and_rejects_true_empty_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:159311,phase:1,pass,nolog,setvar:TX.label=''\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("label").unwrap(), Some(b"''".as_slice()));

    for source in [
        "SecAction \"id:159312,phase:1,pass,setvar:TX.label=\"",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:159313,phase:1,setvar:TX.label=\"",
    ] {
        let error = Engine
            .load(&format!("SecRuleEngine On\n{source}\n"))
            .unwrap_err();
        assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
        assert!(error.to_string().contains("empty setvar assignment value"));
    }
}
