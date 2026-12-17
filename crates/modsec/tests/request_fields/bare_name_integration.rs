use modsec::{Engine, Outcome, Request};

#[test]
fn bare_name_replay_coexists_with_mixed_starter_and_whole_tx_retained_slots() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:239301,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.trace=seed\"\n",
        "SecRule ARGS_NAMES \"@rx ^(nectarine|nashi)$\" \"id:239302,phase:1,pass,log,t:lowercase,msg:bare,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR_NAME},setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR_NAME}\"\n",
        "SecRule ARGS_GET:basket|REQUEST_METHOD \"@rx ^(Medlar|Salak)$\" \"id:239303,phase:1,pass,log,capture,msg:mixed,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.mixed=+1\"\n",
        "SecRule TX \"@streq ARGS_NAMES:nashi\" \"id:239304,phase:1,pass,log,msg:whole,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.whole=yes\"\n",
        "SecRule ARGS_GET:harvest \"@rx ^(Guava|guava)$\" \"id:239305,phase:1,pass,log,multiMatch,t:lowercase,capture,msg:starter,setvar:TX.rounds=+1,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq Salak\" \"t:none,setvar:TX.child=+1\"\n",
        "SecRule TX:hits \"@streq 3\" \"id:239306,phase:2,pass,log,msg:later,logdata:'%{TX.hits}|%{TX.saved}|%{TX.trace}'\"\n",
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(
            b"Salak",
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava",
        ));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        for (key, value) in [
            ("hits", "3"),
            ("mixed", "2"),
            ("whole", "yes"),
            ("rounds", "2"),
            ("child", "1"),
        ] {
            assert_eq!(tx.tx_get(key).unwrap(), Some(value.as_bytes()), "{key}");
        }
        let messages = tx.messages();
        assert_eq!(
            messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [239302, 239303, 239304, 239305, 239305]
        );
        assert_eq!(
            messages[0].logdata.as_deref(),
            Some("ARGS_NAMES:nashi=nashi")
        );
        assert_eq!(messages[1].logdata.as_deref(), Some("REQUEST_METHOD=Salak"));
        assert_eq!(
            messages[2].logdata.as_deref(),
            Some("TX:saved=ARGS_NAMES:nashi")
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(
                "3|ARGS_NAMES:nashi|seed/ARGS_NAMES:Nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi"
            )
        );
    }
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/grove?pear=fig"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("hits").unwrap(), Some(b"0".as_slice()));
    assert_eq!(fresh.tx_get("saved").unwrap(), None);
    assert!(fresh.messages().is_empty());
}
