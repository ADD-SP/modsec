use modsec::{Engine, Outcome, Request};

#[test]
fn scalar_method_returning_to_prior_value_emits_new_round() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:214650,phase:1,pass,nolog,setvar:TX.n=0\"\n",
            "SecRule REQUEST_METHOD \"@rx ^(quince|QUINCE)$\" \"id:214651,phase:1,pass,log,multiMatch,capture,t:none,t:lowercase,t:uppercase,t:lowercase,setvar:TX.n=+1,msg:fruit,logdata:'n=%{TX.n};capture=%{TX.1}'\"\n",
            "SecAction \"id:214652,phase:1,pass,log,msg:final,logdata:'n=%{TX.n};capture=%{TX.1}'\"\n",
        ))
        .unwrap();

    for (method, expected) in [(b"quince".as_slice(), b"3".as_slice()), (b"plum", b"0")] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.n").unwrap(), Some(expected));
        let fruit = tx
            .messages()
            .iter()
            .filter(|message| message.rule_id == 214651)
            .map(|message| message.logdata.as_deref())
            .collect::<Vec<_>>();
        if method == b"quince" {
            assert_eq!(
                fruit,
                vec![
                    Some("n=1;capture=quince"),
                    Some("n=2;capture=QUINCE"),
                    Some("n=3;capture=quince")
                ]
            );
        } else {
            assert!(fruit.is_empty());
        }
    }
}
