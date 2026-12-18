use modsec::{Engine, Request};

#[test]
fn original_ip_expirevar_regression_rules_load_and_read_back() {
    for (init, set, count, expected) in [
        ("5000", "5001", "5002", "mycount1 is 100"),
        ("5010", "5011", "5012", "mycount1 is "),
    ] {
        let expiry = if set == "5001" { "60" } else { "0" };
        let source = format!(
            "SecRuleEngine On\nSecAction \"initcol:ip='127.0.0.1',id:{init},phase:1\"\nSecRule ARGS \"@rx value\" \"id:{set},phase:2,setvar:ip.mycount1=100,expirevar:ip.mycount1={expiry},pass\"\nSecRule &IP:mycount1 \"@eq {}\" \"id:{count},phase:2,pass,log,msg:'{expected}'\"\n",
            if expiry == "0" { "0" } else { "1" }
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?key=value"));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|message| message.message.as_deref())
                .collect::<Vec<_>>(),
            [expected]
        );
    }
}
