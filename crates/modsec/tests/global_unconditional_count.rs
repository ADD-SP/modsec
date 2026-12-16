use modsec::collections::GlobalCollection;
use modsec::{Engine, Outcome, Request};

#[test]
fn unconditional_operator_on_literal_global_counts_checks_presence_and_keeps_effects() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &GLOBAL:apple \"@unconditionalMatch\" \"id:160101,phase:1,pass,log,msg:'marker'\"\nSecRule &GLOBAL:pear \"@unconditionalMatch\" \"id:160102,phase:1,pass,log,msg:'second'\"\n")
        .expect("literal GLOBAL unconditional count compiles");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let events = tx.messages();
    assert!(events.iter().any(|event| event.rule_id == 160101));
    assert!(events.iter().any(|event| event.rule_id == 160102));
}

#[test]
fn unconditional_count_distinguishes_absent_from_present_empty_and_populated() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:160110,phase:1,pass,nolog,initcol:global=fruit\"\n",
            "SecRule &GLOBAL:apple \"@unconditionalMatch\" \"id:160111,phase:1,pass,log,msg:'apple-present'\"\n",
            "SecRule &GLOBAL:pear \"@unconditionalMatch\" \"id:160112,phase:1,pass,log,msg:'pear-present'\"\n",
            "SecRule &GLOBAL:apple \"@eq 1\" \"id:160115,phase:1,pass,log,msg:'apple-count-one'\"\n",
        ))
        .expect("literal GLOBAL count rules load");

    for (uri, apple, pear, expected) in [
        ("/absent", None, None, vec![160111, 160112]),
        (
            "/empty",
            Some(b"".as_slice()),
            None,
            vec![160111, 160112, 160115],
        ),
        (
            "/filled",
            Some(b"red".as_slice()),
            Some(b"plum".as_slice()),
            vec![160111, 160112, 160115],
        ),
    ] {
        let namespace = GlobalCollection::new();
        let binding = namespace.bind();
        if let Some(value) = apple {
            binding.set_for("fruit", "apple", value).unwrap();
        }
        if let Some(value) = pear {
            binding.set_for("fruit", "pear", value).unwrap();
        }
        let configured = rules.clone().with_global_state(&namespace);
        let mut tx = configured.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let actual = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{uri}");
    }
}

#[test]
fn unconditional_operator_does_not_expand_to_other_count_families() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule &TX:flag \"@unconditionalMatch\" \"id:160104,phase:1,pass\"\n")
        .expect_err("TX count keeps its existing operator restrictions");
    assert!(error.to_string().contains("TX count requires"));
}
