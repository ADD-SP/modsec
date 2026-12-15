use modsec::{Engine, Outcome, Request};

#[test]
fn completed_chain_retains_dynamic_child_metadata_on_starter_identity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8810,phase:1,pass,chain,msg:'start-%{TX.fruit}',logdata:'data-%{TX.fruit}',tag:'start-%{TX.fruit}'\"\n",
            "SecRule TX:fruit \"@streq apple\" \"setvar:tx.fruit=pear,msg:'child-%{TX.fruit}',logdata:'child-data-%{TX.fruit}',tag:'child-%{TX.fruit}',tag:'second-%{TX.fruit}'\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:8811,phase:1,pass,nolog\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("GET"));
    hit.tx_set("fruit", b"apple").unwrap();
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    let retained = hit.messages().iter().find(|m| m.rule_id == 8810).unwrap();
    assert_eq!(retained.message.as_deref(), Some("start-pear"));
    assert_eq!(retained.logdata.as_deref(), Some("data-pear"));
    assert_eq!(retained.tags, ["child-pear", "second-pear", "start-pear"]);

    let mut miss = rules.transaction(Request::new("GET"));
    miss.tx_set("fruit", b"plum").unwrap();
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
}
