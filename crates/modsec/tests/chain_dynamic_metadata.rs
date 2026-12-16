use modsec::{Engine, Outcome, Request, RuleLabelLookup};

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

#[test]
fn inherited_default_tags_are_retained_once_per_successful_chain_member() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:2,pass,log,tag:'cranberry',tag:'cranberry'\"\n",
            "SecRule REQUEST_URI \"@streq /quince\" \"id:8812,phase:2,pass,log,chain,msg:'mulberry',tag:'satsuma'\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"tag:'lime'\"\n",
        ))
        .unwrap();
    assert!(matches!(
        rules.rule_label(8812),
        RuleLabelLookup::Rule(label) if label.tags == ["cranberry", "cranberry", "lime", "cranberry", "cranberry", "satsuma"]
    ));
    let mut hit = rules.transaction(Request::with_uri(b"PUT", b"/quince"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.process_request_body().unwrap(), Outcome::Continue);
    let retained = hit.messages().iter().find(|m| m.rule_id == 8812).unwrap();
    assert_eq!(
        retained.tags,
        [
            "cranberry",
            "cranberry",
            "lime",
            "cranberry",
            "cranberry",
            "satsuma"
        ]
    );

    let mut fresh = rules.transaction(Request::with_uri(b"PUT", b"/quince"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        fresh
            .messages()
            .iter()
            .find(|m| m.rule_id == 8812)
            .unwrap()
            .tags,
        retained.tags
    );

    let mut miss = rules.transaction(Request::with_uri(b"PATCH", b"/quince"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.process_request_body().unwrap(), Outcome::Continue);
    assert!(miss.messages().iter().all(|m| m.rule_id != 8812));
}

#[test]
fn default_tag_occurrences_follow_each_member_for_three_link_chain() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:2,pass,log,tag:'cranberry',tag:'guava'\"\n",
            "SecRule REQUEST_URI \"@streq /quince\" \"id:8813,phase:2,pass,chain,tag:'satsuma',tag:'satsuma'\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"chain,tag:'plum'\"\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq plum\" \"tag:'fig',tag:'fig'\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"X-Fruit",
        value: b"plum",
    }];
    let mut hit = rules.transaction(Request::with_uri(b"PUT", b"/quince").with_headers(&headers));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        hit.messages()[0].tags,
        [
            "cranberry",
            "guava",
            "fig",
            "fig",
            "cranberry",
            "guava",
            "plum",
            "cranberry",
            "guava",
            "satsuma",
            "satsuma",
        ]
    );
}

#[test]
fn standalone_and_no_default_tag_controls_are_unchanged() {
    let with_default = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:2,pass,log,tag:'default'\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:8814,phase:2,pass,tag:'local'\"\n",
        ))
        .unwrap();
    let mut standalone = with_default.transaction(Request::new("PUT"));
    assert_eq!(
        standalone.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        standalone.process_request_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(standalone.messages()[0].tags, ["default", "local"]);

    let without_default = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:8815,phase:2,pass,tag:'local'\"\n",
        ))
        .unwrap();
    let mut plain = without_default.transaction(Request::new("PUT"));
    assert_eq!(plain.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(plain.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(plain.messages()[0].tags, ["local"]);
}

#[test]
fn inherited_tag_order_is_independent_of_default_declaration_placement() {
    let before = concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:2,pass,log,tag:'default'\"\n",
        "SecRule REQUEST_URI \"@streq /quince\" \"id:8816,phase:2,pass,chain,tag:'root'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"tag:'leaf'\"\n",
    );
    let after = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /quince\" \"id:8816,phase:2,pass,chain,tag:'root'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"tag:'leaf'\"\n",
        "SecDefaultAction \"phase:2,pass,log,tag:'default'\"\n",
    );
    for source in [before, after] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"PUT", b"/quince"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()[0].tags,
            ["default", "leaf", "default", "root"]
        );
    }
}
