use modsec::{ConfigSource, Engine, Header, Outcome, Request};

#[test]
fn ordinary_rules_use_ordered_composed_defaults_and_fresh_transactions() {
    let units = [
        ConfigSource::new(
            "upper.conf",
            "SecDefaultAction \"phase:1,pass,log,t:uppercase\"\n",
        ),
        ConfigSource::new(
            "lower.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            concat!(
                "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:995001,msg:'header'\"\n",
                "SecAction \"id:995002,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
                "SecRule TX:fruit \"@streq apple\" \"id:995003,msg:'tx'\"\n",
            ),
        ),
    ];
    let rules = Engine.load_sources_composed(&units).unwrap();
    for _ in 0..2 {
        let headers = [Header {
            name: b"X-Fruit",
            value: b"Apple",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("header"))
        );
        assert!(
            !tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("tx"))
        );
    }
}

#[test]
fn composed_route_rejects_unsupported_default_and_keeps_origin() {
    let units = [
        ConfigSource::new(
            "ok.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new("bad.conf", "SecDefaultAction \"phase:2,pass,log\"\n"),
    ];
    let error = Engine.load_sources_composed(&units).unwrap_err();
    assert!(
        matches!(error, modsec::SourceError::RuleAt { path, .. } if path.ends_with("bad.conf"))
    );
}
