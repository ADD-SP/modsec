use modsec::{ConfigSource, Engine, Outcome, Request};

const RULE: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD @streq POST \"id:71003,phase:1,pass,log,msg:'fruit label',logdata:'apple'\"\n";

fn assert_effect(rules: &modsec::RuleSet) {
    for (method, expected) in [("POST", 1), ("GET", 0), ("POST", 1)] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), expected);
        if expected == 1 {
            assert_eq!(tx.messages()[0].rule_id, 71003);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit label"));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("apple"));
        }
    }
}

#[test]
fn text_file_and_labeled_source_observations() {
    assert_effect(&Engine.load(RULE).unwrap());
    let path = std::env::temp_dir().join(format!("bare-streq-{}.conf", std::process::id()));
    std::fs::write(&path, RULE).unwrap();
    assert_effect(&Engine.load_file(&path).unwrap());
    std::fs::remove_file(&path).unwrap();
    assert_effect(
        &Engine
            .load_sources(&[ConfigSource::new("fruit-label.conf", RULE)])
            .unwrap(),
    );
}

#[test]
fn quoted_operator_and_incomplete_controls() {
    let quoted = RULE.replace("@streq POST", "\"@streq POST\"");
    assert_effect(&Engine.load(&quoted).unwrap());
    for bad in [
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq POST\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq \"id:71003,phase:1,pass,log\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq\n",
    ] {
        assert!(
            Engine.load(bad).is_err(),
            "accepted incomplete input: {bad}"
        );
    }
}

#[test]
fn adjacent_quoted_operator_and_actions_load_and_execute() {
    // Official variable-MULTIPART_FILENAME_CHARSET regression uses this
    // lexical boundary: two complete quoted arguments with no intervening WS.
    let adjacent = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\"\"id:71004,phase:1,pass,log,msg:'fruit adjacent'\"\n";
    let rules = Engine
        .load(adjacent)
        .expect("native accepts adjacent quoted arguments");
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 71004);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit adjacent"));

    // Adjacency must not turn malformed or incomplete envelopes into valid
    // argument boundaries.
    for bad in [
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\"junk\"id:71004,phase:1,pass,log\"\n",
    ] {
        assert!(
            Engine.load(bad).is_err(),
            "accepted malformed arguments: {bad}"
        );
    }
}
