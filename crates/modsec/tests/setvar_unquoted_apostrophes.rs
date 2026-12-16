use modsec::{Engine, Outcome, Request};

#[test]
fn unquoted_setvar_apostrophes_are_loaded_and_observable_in_tx() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:159301,phase:1,pass,nolog,setvar:TX.label=''\"\n",
            "SecRule TX.label \"@streq ''\" \"id:159302,phase:1,pass,nolog,msg:'two apostrophes'\"\n",
            "SecAction \"id:159303,phase:1,pass,nolog,setvar:TX.fruit=pear's\"\n",
            "SecRule TX.fruit \"@streq pear's\" \"id:159304,phase:1,pass,nolog,msg:'apostrophe fruit'\"\n",
        ))
        .expect("measured unquoted setvar literals load");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [159302, 159304]
    );
}
