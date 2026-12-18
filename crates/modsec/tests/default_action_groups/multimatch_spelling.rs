use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn multimatch_action_spellings_execute_header_transformation_rounds() {
    for spelling in ["multiMatch", "multimatch", "MULTIMATCH", "MuLtImAtCh"] {
        let source = format!(
            "SecRuleEngine On\n\
             SecAction \"id:281301,phase:1,pass,setvar:tx.rounds=0\"\n\
             SecRule REQUEST_HEADERS:X-Fruit|REQUEST_HEADERS:X-Other \"@contains ear\" \"id:281302,phase:1,pass,t:none,t:lowercase,t:removeWhitespace,{spelling},setvar:tx.rounds=+1\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for (value, count) in [
            (b"Pear".as_slice(), b"2".as_slice()),
            (b"PEAR", b"1"),
            (b"P e a r", b"1"),
            (b"Plum", b"0"),
        ] {
            let headers = [Header {
                name: b"X-Fruit",
                value,
            }];
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("rounds").unwrap(),
                Some(count),
                "{spelling}: {value:?}"
            );
        }
        let headers = [
            Header {
                name: b"X-Fruit",
                value: b"Pear",
            },
            Header {
                name: b"X-Other",
                value: b"Pear",
            },
        ];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("rounds").unwrap(),
            Some(b"4".as_slice()),
            "{spelling}"
        );
        let mut fresh = rules.transaction(Request::new("GET"));
        assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(fresh.tx_get("rounds").unwrap(), Some(b"0".as_slice()));
    }
}

#[test]
fn multimatch_arguments_and_unsupported_conditions_still_reject() {
    for spelling in ["multiMatch", "multimatch", "MULTIMATCH", "MuLtImAtCh"] {
        let source =
            format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:281303,phase:1,{spelling}:yes\"\n");
        assert_eq!(
            Engine.load(&source).unwrap_err().kind(),
            LoadErrorKind::Syntax
        );
        let source = format!("SecRule TX \"@contains pear\" \"id:281304,phase:1,{spelling}\"\n");
        assert!(Engine.load(&source).is_err());
    }
}
