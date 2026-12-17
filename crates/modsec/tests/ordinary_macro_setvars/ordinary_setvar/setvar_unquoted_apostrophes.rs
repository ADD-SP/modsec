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

#[test]
fn replays_identical_native_pair_and_minimum_configurations() {
    let fixtures = [
        include_str!("../../../../../verification/gaps/T1603-setvar-literal/tx-action-pair.conf"),
        include_str!("../../../../../verification/gaps/T1603-setvar-literal/tx-rule-pair.conf"),
    ];
    for (index, source) in fixtures.into_iter().enumerate() {
        let rules = Engine.load(source).unwrap();
        for uri in [b"/miss".as_slice(), b"/hit"] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
            tx.process_request_headers().unwrap();
            let matching = index == 0 || uri == b"/hit";
            assert_eq!(
                tx.tx_get("label").unwrap(),
                matching.then_some(b"''".as_slice())
            );
            let ids: Vec<_> = tx
                .messages()
                .iter()
                .map(|message| message.rule_id)
                .collect();
            assert_eq!(
                ids,
                if matching {
                    &[160300, 160301, 160302, 160303, 160305][..]
                } else {
                    &[160301, 160305][..]
                }
            );
            if matching {
                assert_eq!(tx.messages()[0].logdata.as_deref(), Some("['']"));
                assert_eq!(tx.messages()[3].message.as_deref(), Some("pair-hit"));
            }
        }
    }

    let minimum = include_str!(
        "../../../../../verification/gaps/T1603-setvar-literal/tx-action-minimum_pair.conf"
    );
    let rules = Engine.load(minimum).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/hit"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("label").unwrap(), Some(b"''".as_slice()));
    let empty = include_str!(
        "../../../../../verification/gaps/T1603-setvar-literal/tx-action-minimum_empty.conf"
    );
    assert_eq!(
        Engine.load(empty).unwrap_err().kind(),
        modsec::LoadErrorKind::Syntax
    );
}

#[test]
fn replays_original_global_trigger_on_identical_native_configuration() {
    use modsec::collections::GlobalCollection;

    let source = include_str!(
        "../../../../../verification/gaps/T1603-setvar-literal/global-action-pair.conf"
    );
    let global_state = GlobalCollection::new();
    let rules = Engine
        .load(source)
        .unwrap()
        .with_global_state(&global_state);
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/hit"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [160300, 160301, 160302, 160303, 160305]
    );
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("['']"));
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("['']"));
    assert_eq!(tx.messages()[3].message.as_deref(), Some("pair-hit"));
}
