use modsec::{Engine, Outcome, Request};

#[test]
fn global_dotted_and_colon_readers_share_engine_collection_across_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9980,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9981,phase:1,pass,nolog,setvar:GLOBAL.color=red\"\n",
            "SecRule GLOBAL.color \"@streq red\" \"id:9982,phase:1,deny,status:418\"\n",
            "SecRule GLOBAL:color \"@streq red\" \"id:9983,phase:1,deny,status:419\"\n",
        ))
        .unwrap();

    let mut write = rules.transaction(Request::new("POST"));
    assert_eq!(
        write.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9982
        }
    );

    let mut dotted = rules.transaction(Request::new("GET"));
    assert_eq!(
        dotted.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9982,
        }
    );

    let colon_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9984,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9985,phase:1,pass,nolog,setvar:GLOBAL.color=red\"\n",
            "SecRule GLOBAL:color \"@streq red\" \"id:9986,phase:1,deny,status:419\"\n",
        ))
        .unwrap();
    let mut writer = colon_rules.transaction(Request::new("POST"));
    assert_eq!(
        writer.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 9986
        }
    );
    let mut reader = colon_rules.transaction(Request::new("GET"));
    assert_eq!(
        reader.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 9986,
        }
    );
}

#[test]
fn global_colon_setvar_matches_modsecurity_colon_conf_across_transactions() {
    // Exact rule text from the independent #142 reproduction fixture.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215000,phase:1,initcol:global=demo,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:215001,phase:1,setvar:GLOBAL:name=apple,pass,nolog\"\n",
            "SecRule GLOBAL:name \"@streq apple\" \"id:215002,phase:1,deny,status:403,msg:'GLOBAL colon matched'\"\n",
        ))
        .unwrap();
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 215002
            }
        );
    }
}
