use modsec::{Engine, Outcome, Request};

type RecordedMessage = (u64, Option<String>);

fn run(rules: &modsec::RuleSet, uri: &[u8]) -> (Option<Vec<u8>>, Vec<RecordedMessage>) {
    let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let value = tx.tx_get("fruit_count").unwrap().map(<[u8]>::to_vec);
    let messages = tx
        .messages()
        .iter()
        .map(|message| (message.rule_id, message.logdata.clone()))
        .collect();
    (value, messages)
}

#[test]
fn standalone_query_candidate_effects_preserve_multiplicity_and_transaction_isolation() {
    for target in ["ARGS", "ARGS_GET"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {target} \"@streq pear\" \"id:4621,phase:1,pass,log,setvar:TX.fruit_count=+1,logdata:'count=%{{TX.fruit_count}}'\"\nSecRule TX:fruit_count \"@streq 2\" \"id:4622,phase:1,pass,log,logdata:'reader=%{{TX.fruit_count}}'\"\n"
            ))
            .unwrap();
        assert_eq!(run(&rules, b"/fruit?a=pear&b=apple").0, Some(b"1".to_vec()));
        assert_eq!(run(&rules, b"/fruit?a=apple&b=pear").0, Some(b"1".to_vec()));
        let (both, messages) = run(&rules, b"/fruit?a=pear&b=pear");
        assert_eq!(both, Some(b"2".to_vec()), "{target}");
        assert_eq!(messages.iter().filter(|(id, _)| *id == 4621).count(), 1);
        assert!(
            messages
                .iter()
                .any(|(id, data)| *id == 4621 && data.as_deref() == Some("count=2"))
        );
        assert!(
            messages
                .iter()
                .any(|(id, data)| *id == 4622 && data.as_deref() == Some("reader=2"))
        );
        assert_eq!(run(&rules, b"/fruit?a=apple&b=apple").0, None);
        assert_eq!(run(&rules, b"/fruit?a=apple&b=pear").0, Some(b"1".to_vec()));
    }
}

#[test]
fn adjacent_query_tx_assignments_run_candidate_major_in_source_order() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@streq pear\" \"id:4623,phase:1,pass,log,setvar:TX.first=%{TX.first}pear,setvar:TX.second=%{TX.second}%{TX.first},logdata:'first=%{TX.first};second=%{TX.second}'\"\n").unwrap();
    let (value, messages) = run(&rules, b"/?fruit=pear&fruit=pear");
    assert_eq!(value, None);
    assert_eq!(
        messages,
        vec![(4623, Some("first=pearpear;second=pearpearpear".to_owned()))]
    );

    let swapped = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@streq pear\" \"id:4624,phase:1,pass,log,setvar:TX.second=%{TX.second}%{TX.first},setvar:TX.first=%{TX.first}pear,logdata:'first=%{TX.first};second=%{TX.second}'\"\n").unwrap();
    assert_eq!(
        run(&swapped, b"/?fruit=pear&fruit=pear").1,
        vec![(4624, Some("first=pearpear;second=pear".to_owned()))]
    );
    assert_eq!(
        run(&rules, b"/?fruit=pear").1,
        vec![(4623, Some("first=pear;second=pear".to_owned()))]
    );
    assert_eq!(
        run(&rules, b"/?fruit=plum").1,
        Vec::<RecordedMessage>::new()
    );
}
