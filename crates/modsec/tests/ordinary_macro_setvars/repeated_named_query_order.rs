use modsec::{Engine, Outcome, Request};

#[test]
fn repeated_named_query_candidates_without_multimatch_match_native_effects() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecAction \"id:295210,phase:1,pass,nolog,setvar:TX.hits=0\"\n\
             SecRule ARGS_GET:cedar \"@rx ^(maple|birch)$\" \"id:295211,phase:1,pass,log,capture,t:lowercase,msg:%{TX.hits},setvar:TX.hits=+1,logdata:'%{TX.hits}|%{MATCHED_VAR}|%{TX.1}'\"\n",
        )
        .unwrap();
    for uri in [
        "/grove?cedar=maple&cedar=birch",
        "/grove?CEDAR=maple&cedar=birch",
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx
            .messages()
            .iter()
            .filter(|message| message.rule_id == 295211)
            .collect::<Vec<_>>();
        assert_eq!(messages.len(), 1, "{uri}");
        assert_eq!(messages[0].message.as_deref(), Some("2"));
        assert_eq!(messages[0].logdata.as_deref(), Some("2|maple|maple"));
        assert_eq!(tx.tx_get("hits").unwrap(), Some(b"2".as_slice()));
        assert_eq!(tx.tx_get("1").unwrap(), Some(b"maple".as_slice()));
    }
}

#[test]
fn repeated_named_query_candidates_follow_native_dictionary_order_with_effects() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecAction \"id:295200,phase:1,pass,nolog,setvar:TX.hits=0\"\n\
             SecRule ARGS_GET:cedar \"@rx ^(maple|birch)$\" \"id:295201,phase:1,pass,log,multiMatch,capture,t:lowercase,msg:%{TX.hits},setvar:TX.hits=+1,logdata:'%{TX.hits}|%{MATCHED_VAR}|%{TX.1}'\"\n",
        )
        .unwrap();
    for (uri, expected) in [
        ("/grove?cedar=maple&cedar=birch", vec!["birch", "maple"]),
        ("/grove?CEDAR=maple&cedar=birch", vec!["birch", "maple"]),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx
            .messages()
            .iter()
            .filter(|message| message.rule_id == 295201)
            .collect::<Vec<_>>();
        assert_eq!(messages.len(), expected.len(), "{uri}");
        for (index, (message, value)) in messages.iter().zip(&expected).enumerate() {
            assert_eq!(
                message.logdata.as_deref(),
                Some(format!("{}|{value}|{value}", index + 1).as_str())
            );
        }
        assert_eq!(tx.tx_get("hits").unwrap(), Some(b"2".as_slice()));
        assert_eq!(tx.tx_get("1").unwrap(), Some(b"maple".as_slice()));
    }
}
